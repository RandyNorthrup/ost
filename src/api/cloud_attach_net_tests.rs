// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Attach cloud files against the local test server
//! (docs/testing/coverage.md).

use super::*;
use crate::config::Config;
use crate::identity::AccountIdentity;
use crate::test_support::{ME_OID, MockServer, Reply, signed_in_config};

const OTHER: &str = "22222222-3333-4444-5555-666666666666";
const GRAPH: &str = "https://graph.microsoft.com/v1.0";

fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600}),
    );
}

/// A signed-in work account with its own sign-in name (Graph's answer
/// for its OneDrive is kept per name for the session).
fn named(upn: &str) -> Config {
    let mut c = signed_in_config();
    c.set_identity(AccountIdentity::work(
        ME_OID,
        Some(crate::test_support::TENANT.into()),
        Some("Test User".into()),
        Some(upn.into()),
    ));
    c
}

/// A personal Microsoft account (Teams free).
fn personal() -> Config {
    use base64::Engine;
    let claims = json!({"oid": "00000000-0000-0000-0ca2-738c364862c6", "name": "P", "preferred_username": "p@outlook.com"});
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(claims.to_string());
    let mut c = signed_in_config();
    c.set_identity(AccountIdentity::from_personal_id_token(&format!("h.{payload}.s")).unwrap());
    c
}

fn one_to_one() -> String {
    format!("19:{ME_OID}_{OTHER}@unq.gbl.spaces")
}

#[tokio::test]
async fn link_settings_name_the_chats_people() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{GRAPH}/users/{ME_OID}"),
        200,
        json!({"mail": null, "userPrincipalName": "test.user@example.test", "displayName": "Test User"}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{OTHER}"),
        404,
        json!({"error": {"code": "Request_ResourceNotFound"}}),
    );
    let people = chat_people(&client, &one_to_one()).await;
    assert_eq!(
        people,
        [(
            "test.user@example.test".to_string(),
            "Test User".to_string(),
            ME_OID.to_string()
        )]
    );
    let asked = server.requests_to(&format!("{GRAPH}/users/"));
    assert_eq!(asked.len(), 2);
    assert_eq!(
        asked[0].query("$select").as_deref(),
        Some("mail,userPrincipalName,displayName")
    );
    assert_eq!(asked[0].header("authorization"), Some("Bearer test-graph"));

    // A group chat's members come from its thread; one without an address
    // is left out.
    server.json(
        "GET",
        "https://amer.ng.msg.teams.microsoft.com/v1/threads/19%3Agroup%40thread.v2",
        200,
        json!({"members": [{"id": format!("8:orgid:{OTHER}")}, {"id": "28:bot"}]}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{OTHER}"),
        200,
        json!({"mail": ""}),
    );
    let people = chat_people(&client, "19:group@thread.v2").await;
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].2, ME_OID);
    let thread = server.requests_to("https://amer.ng.msg.teams.microsoft.com/v1/threads/");
    assert_eq!(
        thread[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
}

fn picked(host: &str) -> super::super::drive::DriveItem {
    super::super::drive::DriveItem {
        id: "01ITEM".into(),
        drive_id: "b!drive".into(),
        name: "Plan.DOCX".into(),
        kind: "docx".into(),
        web_url: format!("https://{host}/personal/a/Documents/Plan.DOCX"),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_picked_file_is_read_through_sharepoint() {
    let host = "ostd-cloud-prepare-my.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let site = format!("https://{host}/personal/a");
    server.json(
        "GET",
        &format!("https://{host}/_api/v2.0/shares/"),
        200,
        json!({"driveItem": {"id": "01SP",
            "sharepointIds": {"listId": "L", "listItemUniqueId": "1DD3508E", "siteId": "S", "siteUrl": format!("{site}/"), "webId": "W"},
            "viewpoint": {"sharing": {"defaultSharingLink": {"scope": "Organization"}}}}}),
    );
    let commands = format!("{site}/_api/v2.0/sites/root/items/1dd3508e/driveItem/commands");
    server.json(
        "GET",
        &commands,
        200,
        json!({"invite": {"defaultLinkDescription": "People in your organization can edit", "defaultType": "edit"}}),
    );
    let f = prepare(&client, &picked(host)).await.unwrap();
    assert_eq!(
        f,
        CloudFile {
            name: "Plan.DOCX".into(),
            kind: "docx".into(),
            object_url: format!("https://{host}/personal/a/Documents/Plan.DOCX"),
            site_url: site.clone(),
            item_id: "01SP".into(),
            drive_id: "b!drive".into(),
            unique_id: "1dd3508e".into(),
            list_id: "L".into(),
            site_id: "S".into(),
            web_id: "W".into(),
            link_description: "People in your organization can edit".into(),
            scope: "Organization".into(),
            // No role on the link: the invite's default type.
            role: "write".into(),
            ..Default::default()
        }
    );
    let shares = &server.requests_to(&format!("https://{host}/_api/v2.0/shares/"))[0];
    assert_eq!(shares.url, shares_url(&picked(host).web_url));
    assert_eq!(shares.header("accept"), Some("application/json"));
    assert_eq!(shares.header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        server.requests_to(&commands)[0].header("accept"),
        Some("application/json")
    );

    // SharePoint can't read it.
    server.json(
        "GET",
        &format!("https://{host}/_api/v2.0/shares/"),
        403,
        json!({}),
    );
    let e = prepare(&client, &picked(host)).await.unwrap_err();
    assert_eq!(e.to_string(), "Reading the file");
    assert!(format!("{e:#}").contains("SharePoint 403"));
}

#[tokio::test]
async fn a_home_pick_finds_its_drive_through_graph() {
    let host = "ostd-cloud-home.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let address = format!("https://{host}/sites/T/Shared Documents/Plan.docx");
    server.json(
        "GET",
        &format!("{GRAPH}/shares/"),
        200,
        json!({"id": "01G", "name": "Plan.docx", "file": {},
            "webUrl": format!("https://{host}/sites/T/_layouts/15/Doc.aspx?sourcedoc=x"),
            "parentReference": {"driveId": "b!found"}}),
    );
    // A reply without SharePoint's ids: no commands to read.
    server.json(
        "GET",
        &format!("https://{host}/_api/v2.0/shares/"),
        200,
        json!({"driveItem": {"viewpoint": {"sharing": {"defaultSharingLink": {"role": "view", "scope": "Anyone"}}}}}),
    );
    let item = super::super::drive::DriveItem {
        name: "Plan.docx".into(),
        web_url: address.clone(),
        ..Default::default()
    };
    let f = prepare(&client, &item).await.unwrap();
    assert_eq!(
        (
            f.drive_id.as_str(),
            f.item_id.as_str(),
            f.object_url.as_str(),
            f.role.as_str(),
            f.link_description.as_str()
        ),
        ("b!found", "01G", address.as_str(), "read", "")
    );
    let g = &server.requests_to(&format!("{GRAPH}/shares/"))[0];
    assert_eq!(
        g.path(),
        format!(
            "/v1.0/shares/{}/driveItem",
            super::super::drive::share_id(&address)
        )
    );
    assert_eq!(server.requests_to(&format!("https://{host}/")).len(), 1);
}

#[tokio::test]
async fn teams_free_picks_need_no_reading() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    assert!(client.is_personal());
    let f = prepare(&client, &picked("ostd-cloud-free.sharepoint.com"))
        .await
        .unwrap();
    assert_eq!(
        (
            f.scope.as_str(),
            f.role.as_str(),
            f.link_description.as_str(),
            f.kind.as_str()
        ),
        ("Anyone", "write", "Anyone with the link can edit", "docx")
    );
    assert!(server.requests().is_empty());

    // On send: Graph makes its link.
    server.json(
        "GET",
        &format!("{GRAPH}/drives/b!drive/items/01ITEM"),
        200,
        json!({"id": "01ITEM", "name": "Plan.docx", "parentReference": {"driveId": "b!drive"}}),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/drives/b!drive/items/01ITEM/createLink"),
        200,
        json!({"link": {"webUrl": "https://1drv.ms/w/x"}, "shareId": "s-1"}),
    );
    let r = send_record(&client, &one_to_one(), &f).await.unwrap();
    assert_eq!(r["fileInfo"]["shareUrl"], "https://1drv.ms/w/x");
    assert_eq!(r["fileInfo"]["shareId"], "s-1");
    let link = &server.requests_to(&format!("{GRAPH}/drives/b!drive/items/01ITEM/createLink"))[0];
    assert_eq!(link.json(), json!({"type": "edit"}));
}

fn cloud(host: &str) -> CloudFile {
    CloudFile {
        name: "Plan.docx".into(),
        kind: "docx".into(),
        object_url: format!("https://{host}/sites/T/Shared Documents/Plan.docx"),
        site_url: format!("https://{host}/sites/T"),
        item_id: "01SP".into(),
        unique_id: "1dd3508e".into(),
        scope: "Organization".into(),
        role: "read".into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn sending_in_a_chat_invites_its_members() {
    let host = "ostd-cloud-invite.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        &format!("{GRAPH}/$batch"),
        200,
        json!({"responses": [{"id": "0", "status": 200, "body": {"mail": null, "userPrincipalName": "amy@x.com"}}]}),
    );
    let invite =
        format!("https://{host}/sites/T/_api/v2.0/sites/root/items/1dd3508e/driveItem/invite");
    server.json(
        "POST",
        &invite,
        200,
        json!({"value": [{"id": "perm-1", "link": {"webUrl": "https://l/IQ"}}]}),
    );
    let r = send_record(&client, &one_to_one(), &cloud(host))
        .await
        .unwrap();
    assert_eq!(
        (
            r["fileInfo"]["shareUrl"].as_str(),
            r["fileInfo"]["shareId"].as_str(),
            r["fileChicletState"]["serviceName"].as_str()
        ),
        (Some("https://l/IQ"), Some("perm-1"), Some("p2p"))
    );
    // Without a drive id the record leaves it out.
    assert!(r["sharepointIds"].get("driveId").is_none());
    let batch = &server.requests_to(&format!("{GRAPH}/$batch"))[0];
    assert_eq!(
        batch.json()["requests"][0]["url"],
        format!("/users/{OTHER}?$select=mail,userPrincipalName")
    );
    let sent = &server.requests_to(&invite)[0];
    assert_eq!(
        sent.json(),
        json!({"recipients": [{"email": "amy@x.com"}], "roles": ["read"]})
    );
    assert_eq!(
        sent.header("prefer"),
        Some("ReturnSpecificErrorCode,getDefaultLink")
    );
    assert_eq!(sent.header("scenario"), Some("TeamsFiles"));
    assert_eq!(sent.header("application"), Some("Teams_Maglev"));
    assert_eq!(sent.header("accept"), Some("application/json"));
    assert_eq!(sent.header("content-type"), Some("application/json"));

    // The invite is refused.
    server.json(
        "POST",
        &invite,
        403,
        json!({"error": {"message": {"value": "No"}}}),
    );
    let e = send_record(&client, &one_to_one(), &cloud(host))
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Sharing the file with the chat");
    assert!(e.is::<super::super::files::NotShared>());
    // Who it's for can't be read: it mustn't go (TASK-1373).
    server.json("POST", &format!("{GRAPH}/$batch"), 500, json!({}));
    let e = send_record(&client, &one_to_one(), &cloud(host))
        .await
        .unwrap_err();
    assert!(e.is::<super::super::files::NotShared>(), "{e:#}");
    // Graph has no record of the other person: nobody could open it.
    server.json(
        "POST",
        &format!("{GRAPH}/$batch"),
        200,
        json!({"responses": [{"id": "0", "status": 404, "body": {}}]}),
    );
    let e = send_record(&client, &one_to_one(), &cloud(host))
        .await
        .unwrap_err();
    assert!(e.is::<super::super::files::NotShared>(), "{e:#}");
    // No one else in the chat: the record alone.
    server.json(
        "GET",
        "https://amer.ng.msg.teams.microsoft.com/v1/threads/",
        200,
        json!({"members": [{"id": format!("8:orgid:{ME_OID}")}, {"id": "28:bot-id"}]}),
    );
    let r = send_record(&client, "19:alone@thread.v2", &cloud(host))
        .await
        .unwrap();
    assert_eq!(r["fileInfo"]["shareUrl"], "");
    assert_eq!(server.requests_to(&invite).len(), 2);
}

#[tokio::test]
async fn channels_and_chosen_links_invite_no_one() {
    let server = MockServer::start();
    let client = server.sign_in();
    let f = cloud("ostd-cloud-channel.sharepoint.com");
    let r = send_record(&client, "19:abc@thread.tacv2", &f)
        .await
        .unwrap();
    assert_eq!(r, record(&f, ("", ""), true));
    // A legacy channel the caller knows to be one (the teams list names it):
    // the record alone too, no invitation to its members.
    let r = send_record_in(&client, "19:legacy@thread.skype", &f, true)
        .await
        .unwrap();
    assert_eq!(r, record(&f, ("", ""), true));
    let chosen = CloudFile {
        share_url: "https://l/chosen".into(),
        share_id: "c-1".into(),
        ..f.clone()
    };
    let r = send_record(&client, &one_to_one(), &chosen).await.unwrap();
    assert_eq!(r["fileInfo"]["shareUrl"], "https://l/chosen");
    assert_eq!(r["fileChicletState"]["serviceName"], "p2p");
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn folders_are_created_with_their_color() {
    let host = "ostd-cloud-folder.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let parent = format!("https://{host}/sites/T/Shared%20Documents");
    let (url, body) = create_folder_request(&parent, " New ", 99);
    assert_eq!(body["coloringInformation"]["ColorHex"], "15");
    let prefix = format!("https://{host}/sites/T/_api/foldercoloring/createfolder");
    server.json("POST", &prefix, 200, json!({"d": {}}));
    create_folder(&parent, " New ", 99).await.unwrap();
    let sent = &server.requests_to(&prefix)[0];
    assert_eq!(sent.url, url.replace('\'', "%27"));
    assert_eq!(
        sent.query("@a1").as_deref(),
        Some("'/sites/T/Shared Documents/New'")
    );
    assert_eq!(sent.json(), body);
    assert_eq!(
        sent.header("content-type"),
        Some("application/json;odata=verbose")
    );
    server.json(
        "POST",
        &prefix,
        409,
        json!({"error": {"message": {"value": "exists"}}}),
    );
    let e = create_folder(&parent, "New", 0).await.unwrap_err();
    assert_eq!(e.to_string(), "Creating the folder");
    assert!(format!("{e:#}").ends_with("exists"));
}

#[tokio::test]
async fn home_lists_your_onedrives_recent_files() {
    let host = "ostd-cloud-recent-my.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in_with(named("ostd-cloud-recent@example.test"));
    mint(&server);
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive"),
        200,
        json!({"webUrl": format!("https://{host}/personal/me/Documents")}),
    );
    let delta = format!("https://{host}/personal/me/_api/sp.RecentFileCollection.DeltaSync");
    let files = json!({"files": [{"file": {"FileName": "Plan.docx", "FileExtension": "docx",
        "SharePointItem": {"FileUrl": format!("https://{host}/personal/me/Documents/Plan.docx"),
            "SiteId": "86beb970-8c88-4ae2-acce-d51c851ec061", "WebId": "a3305c60-5edd-4721-8f56-1352f4b64bcf",
            "ListId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "UniqueId": "e9840407-cd62-416f-b275-829111b2ccd7"},
        "UserRelationship": {"LastAccessDateTime": "2026-11-06T18:06:35Z"},
        "Visualization": {"Title": "Plan", "Type": "Word", "ContainerTitle": "OST Test 1"}, "Document": {"Author": "OST Test 1"}},
        "activity": {"message_format": "You edited this", "users": [], "timestamp": "2026-11-06T18:00:00Z"}}]});
    server.json("GET", &delta, 200, json!({"value": files.to_string()}));
    let rows = recent(&client).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (
            rows[0].name.as_str(),
            rows[0].location.as_str(),
            rows[0].title.as_str()
        ),
        ("Plan.docx", "OST Test 1", "Plan")
    );
    assert!(!rows[0].activity_time.is_empty());
    let d = &server.requests_to(&delta)[0];
    assert_eq!(d.query("top").as_deref(), Some("500"));
    assert_eq!(d.header("accept"), Some("application/json"));
    assert_eq!(
        server.requests_to(&format!("{GRAPH}/me/drive"))[0]
            .query("$select")
            .as_deref(),
        Some("webUrl")
    );
}

#[tokio::test]
async fn meetings_files_come_from_onedrives_cache() {
    let host = "ostd-cloud-meetings-my.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in_with(named("ostd-cloud-meetings@example.test"));
    mint(&server);
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive"),
        200,
        json!({"webUrl": format!("https://{host}/personal/me/Documents")}),
    );
    let cache =
        format!("https://{host}/personal/me/_api/sp.OneDriveItemCollection.GetSmartCacheData");
    server.json(
        "POST",
        &cache,
        200,
        json!({"value": ["", "{\"files\": [{\"FileName\": \"Deck.pptx\", \"FileUrl\": \"https://x/Deck.pptx\", \"ContainerTitle\": \"Weekly\"}]}"]}),
    );
    let files = meeting_files(&client).await.unwrap();
    assert_eq!(
        files
            .iter()
            .map(|f| (f.name.as_str(), f.kind.as_str(), f.location.as_str()))
            .collect::<Vec<_>>(),
        [("Deck.pptx", "pptx", "Weekly")]
    );
    let sent = &server.requests_to(&cache)[0];
    assert_eq!(
        sent.json(),
        json!({"names": ["calendarevents", "sharedmeetingfiles"]})
    );
    assert_eq!(sent.header("content-type"), Some("application/json"));
    assert_eq!(
        parse_meeting_files(&json!({"value": ["", "{\"value\": [{\"Name\": \"a.txt\", \"Path\": \"https://x/a.txt\"}]}"]}))[0]
            .name,
        "a.txt"
    );

    // Graph doesn't know your OneDrive.
    drop(server);
    let server = MockServer::start();
    let client = server.sign_in_with(named("ostd-cloud-nodrive@example.test"));
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive"),
        200,
        json!({"webUrl": "https://x/y"}),
    );
    assert_eq!(
        meeting_files(&client).await.unwrap_err().to_string(),
        "Your OneDrive's address is unknown"
    );
}

#[tokio::test]
async fn the_attach_popover_asks_substrate() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let rec = "https://substrate.office.com/search/api/v1/recommendations";
    let sug = "https://substrate.office.com/search/api/v1/suggestions";
    server.json(
        "POST",
        rec,
        200,
        json!({"EntitySets": [{"ResultSets": [{"Results": [{"Resource": {"Name": "Notes.txt", "DocumentLink": "https://x/Notes.txt", "FileOwner": "Amy"}}]}]}]}),
    );
    server.json(
        "POST",
        sug,
        200,
        json!({"Groups": [{"Suggestions": [{"FileName": "Plan.docx", "FileUrl": "https://x/Plan.docx", "FileExtension": ".DOCX"},
            {"FileName": "no address"}]}]}),
    );
    let ctx = json!([context_message(
        "m1",
        "hello",
        "oid-1",
        "2026-11-16T15:00:00Z",
        &["oid-2".into()]
    )]);
    let got = suggest("  ", &ctx).await.unwrap();
    assert_eq!(
        (
            got[0].name.as_str(),
            got[0].owner.as_str(),
            got[0].kind.as_str()
        ),
        ("Notes.txt", "Amy", "txt")
    );
    let r = &server.requests_to(rec)[0];
    assert!(r.header("authorization").unwrap().starts_with("Bearer "));
    let body = r.json();
    assert_eq!(body["Scenario"]["Name"], "teamsDesktop.AttachFile");
    assert_eq!(body["EntityRequests"][0]["Context"]["EntityContext"], ctx);
    assert_eq!(
        body["EntityRequests"][0]["Context"]["EntityContext"][0]["ToRecipients"],
        json!([{"EmailAddress": {"ExternalId": "oid-2"}}])
    );
    assert!(
        r.query("setflight")
            .unwrap()
            .contains("recEnableIsTeamsMessage")
    );

    let got = suggest(" Plan ", &Value::Null).await.unwrap();
    assert_eq!(
        got.iter()
            .map(|f| (f.name.as_str(), f.kind.as_str()))
            .collect::<Vec<_>>(),
        [("Plan.docx", "docx")]
    );
    let s = &server.requests_to(sug)[0];
    assert_eq!(s.query("scenario").as_deref(), Some("slimpicker.compose"));
    let q = &s.json()["EntityRequests"][0]["Query"];
    assert_eq!(q["QueryString"], " Plan ");
    assert_eq!(q["NormalizedQueryString"], "plan");

    server.on("POST", sug, |_| Reply::text(500, "down"));
    assert_eq!(
        suggest("x", &Value::Null).await.unwrap_err().to_string(),
        "File suggestions: 500 Internal Server Error"
    );
}

#[test]
fn records_and_breadcrumbs_of_odd_sites() {
    assert_eq!(permission_scope(0), "Anyone");
    assert_eq!(permission_scope(1), "Organization");
    assert_eq!(permission_scope(3), "existingAccess");
    assert_eq!(permission_scope(2), "specificPeople");
    assert_eq!(
        breadcrumbs("https://x.sharepoint.com/Team"),
        json!({"sourceChannelName": "", "sourceTeamName": "Team"})
    );
    assert_eq!(
        breadcrumbs("https://x.sharepoint.com"),
        json!({"sourceChannelName": "", "sourceTeamName": ""})
    );
    assert_eq!(
        site_and_path("https://x.sharepoint.com/Shared%20Documents/A"),
        (
            "https://x.sharepoint.com".to_string(),
            "/Shared Documents/A".to_string()
        )
    );
    // A drive item id that isn't a string: the picked item's own.
    let item = super::super::drive::DriveItem {
        id: "own".into(),
        name: "README".into(),
        ..Default::default()
    };
    let f = parse(&item, &json!({"driveItem": {"id": 5}}), &Value::Null);
    assert_eq!(
        (f.item_id.as_str(), f.kind.as_str(), f.role.as_str()),
        ("own", "", "read")
    );
    assert_eq!(
        distance_strict(jiff::Timestamp::UNIX_EPOCH, jiff::Timestamp::UNIX_EPOCH),
        "0 seconds"
    );
    let year = jiff::Timestamp::from_second(400 * 86_400).unwrap();
    assert_eq!(distance_strict(year, jiff::Timestamp::UNIX_EPOCH), "1 year");
}
