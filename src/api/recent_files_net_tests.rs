// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Network tests for the recent files service (OneDrive's Home).

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply, TENANT};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const HOST: &str = "https://ostcovb-my.sharepoint.com";
const SITE_ID: &str = "86beb970-8c88-4ae2-acce-d51c851ec061";
const WEB_ID: &str = "a3305c60-5edd-4721-8f56-1352f4b64bcf";
const LIST_ID: &str = "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d";

/// A work account whose sign-in name is its own (Quick access keeps your
/// OneDrive's address by it), with SharePoint tokens from the mock.
fn sign_in(server: &MockServer, who: &str) -> (TeamsClient, String) {
    let mut c = crate::test_support::signed_in_config();
    c.set_identity(crate::identity::AccountIdentity::work(
        ME_OID,
        Some(TENANT.into()),
        Some("Test User".into()),
        Some(format!("{who}@example.test")),
    ));
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600 }),
    );
    let personal = format!("{HOST}/personal/{who}_example_test");
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?$select=webUrl"),
        200,
        json!({ "webUrl": format!("{personal}/Documents") }),
    );
    (server.sign_in_with(c), personal)
}

fn sp(site: &str, unique: &str, item: &str) -> Value {
    json!({ "SiteId": SITE_ID, "WebId": WEB_ID, "ListId": LIST_ID, "UniqueId": unique, "ListItemId": item,
            "SitePath": site, "FileUrl": format!("{site}/Documents/f{item}"), "ModifiedByDisplayName": "OST Test 3",
            "ContentClass": "STS_ListItem_MySiteDocumentLibrary" })
}

/// A DeltaSync entry for a file you opened at `opened`.
fn entry(id: &str, name: &str, site: &str, item: &str, opened: &str) -> Value {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    json!({ "file": { "Id": id, "FileName": name, "FileExtension": ext, "SharePointOnlineFacetStatus": "Present",
                      "FileSize": 10, "FileModifiedTime": "2026-11-20T10:00:00Z",
                      "SharePointItem": sp(site, &format!("{id}-0000-4000-8000-000000000000"), item),
                      "UserRelationship": { "LastAccessDateTime": opened },
                      "Visualization": { "Title": stem, "Type": "Word", "ContainerTitle": "OST Test 3" },
                      "Document": { "Author": "OST Test 3" } } })
}

fn delta(files: &[Value]) -> Value {
    json!({ "value": json!({ "files": files }).to_string() })
}

#[tokio::test]
async fn recent_files_come_from_your_onedrives_recent_service() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "recent-fetch");
    let theirs = format!("{HOST}/personal/other_example_test");
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        200,
        delta(&[
            entry(
                "aaaaaaa1",
                "old.docx",
                &personal,
                "1",
                "2026-11-20T10:00:00Z",
            ),
            entry("aaaaaaa2", "new.docx", &theirs, "2", "2026-11-25T10:00:00Z"),
        ]),
    );
    let rows = fetch(&client).await.unwrap();
    assert_eq!(
        rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
        ["new", "old"]
    );
    assert_eq!(rows[0].location, "OST Test 3's Files");
    assert_eq!(rows[1].location, "My Files");
    let drive = server.requests_to(&format!("{GRAPH}/me/drive"));
    assert_eq!(drive[0].query("$select").as_deref(), Some("webUrl"));
    let asked = server.requests_to(&format!("{personal}/_api/"));
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].query("top").as_deref(), Some("500"));
    assert_eq!(asked[0].header("accept"), Some("application/json"));
    assert_eq!(asked[0].header("authorization"), Some("Bearer test-sp"));

    // Your OneDrive's address is kept for the session: asked once.
    fetch(&client).await.unwrap();
    assert_eq!(server.requests_to(&format!("{GRAPH}/me/drive")).len(), 1);

    // The service failing is an error.
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        503,
        json!({}),
    );
    let e = fetch(&client).await.unwrap_err();
    let msg = format!("{e:#}");
    assert!(msg.starts_with("Recent files"), "{msg}");
    assert!(msg.contains("SharePoint 503"), "{msg}");
}

#[tokio::test]
async fn home_adds_the_services_top_files_with_onedrives_headers() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "recent-home");
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        200,
        delta(&[entry(
            "bbbbbbb1",
            "a.docx",
            &personal,
            "1",
            "2026-11-20T10:00:00Z",
        )]),
    );
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.GetRecentFiles"),
        200,
        json!({ "value": json!([entry("bbbbbbb2", "top.docx", &personal, "2", "2026-11-21T10:00:00Z"),
                                entry("bbbbbbb1", "a.docx", &personal, "1", "2026-11-20T10:00:00Z")]).to_string() }),
    );
    let (reply, site) = fetch_home_reply(&client).await.unwrap();
    assert_eq!(site, personal);
    let rows = listed(&reply, &site);
    assert_eq!(
        rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
        ["top.docx", "a.docx"]
    );
    let top = server.requests_to(&format!(
        "{personal}/_api/sp.RecentFileCollection.GetRecentFiles"
    ));
    assert_eq!(top[0].query("top").as_deref(), Some("40"));
    assert_eq!(
        top[0].header("prefer"),
        Some(format!("useSmartCache, filetypes=\"{HOME_APPS}\"").as_str())
    );
    assert_eq!(top[0].header("accept"), Some("application/json"));

    // The top files failing leaves DeltaSync's.
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.GetRecentFiles"),
        500,
        json!({}),
    );
    let (reply, _) = fetch_home_reply(&client).await.unwrap();
    assert_eq!(listed(&reply, &personal).len(), 1);
    // DeltaSync failing fails Home.
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        500,
        json!({}),
    );
    assert!(fetch_home_reply(&client).await.is_err());
}

#[tokio::test]
async fn an_unknown_onedrive_address_is_an_error() {
    let server = MockServer::start();
    let (client, _) = sign_in(&server, "recent-noaddress");
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?$select=webUrl"),
        200,
        json!({ "webUrl": "https://ostcovb.sharepoint.com/sites/team/Documents" }),
    );
    let e = fetch(&client).await.unwrap_err();
    assert_eq!(e.to_string(), "Your OneDrive's address is unknown");
    assert!(server.requests_to(HOST).is_empty());
}

#[tokio::test]
async fn graph_items_are_read_twenty_to_a_batch_in_the_files_order() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "recent-items");
    server.on("POST", &format!("{GRAPH}/$batch"), |req| {
        let answers: Vec<Value> = req.json()["requests"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let id = r["id"].as_str().unwrap();
                // The second file has no item in Graph.
                if id == "1" {
                    json!({ "id": id, "status": 404, "body": {} })
                } else {
                    json!({ "id": id, "status": 200, "body": {
                        "id": format!("G{id}"), "name": "graph name", "file": {}, "size": 5,
                        "parentReference": { "driveId": "DRV" }, "webUrl": format!("https://graph-web/{id}") } })
                }
            })
            .collect();
        Reply::json(200, json!({ "responses": answers }))
    });
    let entries: Vec<Value> = (0..22)
        .map(|i| {
            entry(
                &format!("cccccc{i:02}"),
                &format!("f{i}.docx"),
                &personal,
                &(i + 1).to_string(),
                "2026-11-20T10:00:00Z",
            )
        })
        .collect();
    let mut files: Vec<Recent> = entries.iter().map(|e| parse(e, &personal)).collect();
    // A file without SharePoint's ids is not asked about.
    files[2].list_item_id = String::new();
    let items = graph_items(&client, &files).await;
    assert_eq!(items.len(), 22);
    assert!(items[1].is_none());
    assert!(items[2].is_none());
    assert_eq!(items[0].as_ref().unwrap().id, "G0");
    // Ids are the batch's: file 3 is its third request.
    assert_eq!(items[3].as_ref().unwrap().id, "G2");
    let batches = server.requests_to(&format!("{GRAPH}/$batch"));
    assert_eq!(batches.len(), 2);
    let mut urls: Vec<String> = batches
        .iter()
        .flat_map(|b| {
            b.json()["requests"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["url"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(urls.len(), 21);
    urls.sort();
    assert!(urls.contains(&format!(
        "/sites/ostcovb-my.sharepoint.com,{SITE_ID},{WEB_ID}/lists/{LIST_ID}/items/1/driveItem?{}",
        super::super::drive::SELECT
    )));

    // A row keeps Graph's ids with the service's name and kind.
    let it = drive_item(&files[0], items[0].clone());
    assert_eq!(
        (it.id.as_str(), it.drive_id.as_str(), it.name.as_str()),
        ("G0", "DRV", "f0.docx")
    );
    assert_eq!(it.kind, "docx");
    assert_eq!(it.web_url, "https://graph-web/0");
    assert_eq!(it.sp_site, personal);
    assert_eq!(it.sp_item, files[0].unique_id);
    // No files: no request.
    assert!(graph_items(&client, &[]).await.is_empty());
    assert_eq!(server.requests_to(&format!("{GRAPH}/$batch")).len(), 2);
}

#[test]
fn home_rows_word_opened_and_activity_as_teams() {
    let at = |s: &str| crate::clock::local(crate::clock::parse_instant(s).unwrap());
    let now = at("2026-11-25T18:30:00Z");
    let mut e = entry(
        "dddddd01",
        "plan.docx",
        "https://ostcovb-my.sharepoint.com/personal/x",
        "3",
        "2026-11-25T17:30:00Z",
    );
    e["activity"] = json!({ "message_format": "{0} and {1} edited this", "type": 4,
        "users": [{ "display_name": "OST Test 3" }, { "display_name": "OST Test 2" }],
        "timestamp": "2026-11-25T18:30:00Z" });
    let r = parse(&e, "");
    let a = r.activity.as_ref().unwrap();
    assert_eq!(a.text, "OST Test 3 and OST Test 2 edited this");
    assert_eq!(a.kind, "edit");
    assert_eq!(
        a.lead_rest(),
        (
            "OST Test 3".to_string(),
            "and OST Test 2 edited this".to_string()
        )
    );
    let v = home_row(&r, &drive_item(&r, None), &now);
    assert_eq!(v["title"], "plan");
    assert_eq!(v["owner"], "OST Test 3");
    assert_eq!(v["vis_type"], "Word");
    assert_eq!(v["modified_text"], "1h ago");
    assert_eq!(
        v["modified_title"],
        crate::clock::format(&at("2026-11-25T17:30:00Z"), "%-m/%-d/%Y %-I:%M %p")
    );
    assert_eq!(v["activity"]["kind"], "edit");
    assert_eq!(v["activity"]["type"], 4);
    assert_eq!(v["activity"]["lead"], "OST Test 3");
    assert_eq!(
        v["activity"]["time"],
        crate::api::list_rows::activity_time(&now, &now)
    );
    // Without an open time or activity those columns are left as they are.
    let mut bare = r.clone();
    bare.opened = String::new();
    bare.activity = None;
    let v = home_row(&bare, &drive_item(&bare, None), &now);
    assert!(v.get("activity").is_none());
    // "You edited this" has no name to set apart.
    let you = Activity {
        format: "You edited this".into(),
        text: "You edited this".into(),
        ..Default::default()
    };
    assert_eq!(you.lead_rest(), (String::new(), "You edited this".into()));
    // Days long ago carry their year.
    let old = at("2025-06-15T12:00:00Z");
    assert_eq!(
        activity_day(&old, &now),
        crate::clock::format(&old, "%b %-d, %Y")
    );
    assert_eq!(
        activity_day(&now, &now),
        crate::api::list_rows::activity_time(&now, &now)
    );
}

#[test]
fn onedrive_leaves_out_what_its_home_does() {
    let ok = entry(
        "eeeeee01",
        "a.docx",
        "https://ostcovb-my.sharepoint.com/personal/x",
        "1",
        "2026-11-20T10:00:00Z",
    );
    assert_eq!(left_out(&ok), None);
    let with = |path: &str, v: Value| {
        let mut e = ok.clone();
        let mut at = &mut e["file"];
        let parts: Vec<&str> = path.split('/').collect();
        for p in &parts[..parts.len() - 1] {
            at = &mut at[*p];
        }
        at[*parts.last().unwrap()] = v;
        e
    };
    assert_eq!(left_out(&with("IsHidden", json!(true))), Some("hidden"));
    assert_eq!(left_out(&with("IsDeleted", json!(true))), Some("deleted"));
    // An empty copy is deleted, unless it's a link whose file is gone.
    assert_eq!(left_out(&with("IsEmptyCopy", json!(true))), Some("deleted"));
    let mut link = with("IsEmptyCopy", json!(true));
    link["file"]["StorageProviderContext"] = json!(5);
    link["file"]["SharePointOnlineFacetStatus"] = json!("NotPresent");
    assert_eq!(left_out(&link), Some("NotPresent"));
    assert_eq!(left_out(&with("Source", json!("Exchange"))), Some("Source"));
    assert_eq!(
        left_out(&with("Visualization/Title", json!(""))),
        Some("Missing Title property")
    );
    assert_eq!(
        left_out(&with(
            "Visualization/ContainerUrl",
            json!("https://x.sharepoint.com/contentstorage/CSP_1")
        )),
        Some("RaasFile")
    );
    assert_eq!(
        left_out(&with("FileExtension", json!("EML"))),
        Some("UnsupportedFileType")
    );
    // A notebook is a folder that is listed; a list's folder isn't.
    let mut nb = with("Visualization/Type", json!("Folder"));
    nb["file"]["ItemProperties"]["Default"] =
        json!({ "ProgID": "OneNote.Notebook", "BaseType": "GenericList" });
    assert_eq!(left_out(&nb), Some("BadListType"));
    // Substrate items: only complete Power BI ones.
    let mut scd = with("SubstrateContentDomainId", json!("scd-1"));
    scd["file"]["IsSCDItem"] = json!(true);
    assert_eq!(left_out(&scd), Some("UnsupportedFileType"));
    scd["file"]["ItemProperties"]["SemanticProperties"] =
        json!({ "Title": "t", "Url": "https://u", "IconUrl": "https://i" });
    assert_eq!(left_out(&scd), None);
    scd["file"]["ContentSourceApplication"] = json!("App.SCD.Other");
    assert_eq!(left_out(&scd), Some("UnsupportedFileType"));
    // Without IsSCDItem, an item with a substrate id and no SharePoint ids.
    let mut bare = with("SubstrateContentDomainId", json!("scd-2"));
    bare["file"]["SharePointItem"] = json!({});
    assert_eq!(left_out(&bare), Some("UnsupportedFileType"));
}

#[test]
fn rows_read_folders_titles_and_place_lines_as_onedrive() {
    let site = "https://ostcovb.sharepoint.com/sites/T";
    // A folder content type is a folder; its name is its title.
    let mut e = entry("ffffff01", "Plans.v2", site, "1", "2026-11-20T10:00:00Z");
    e["file"]["Visualization"]["Type"] = json!("Other");
    e["file"]["SharePointItem"]["ContentTypeId"] = json!("0x0120001");
    let r = parse(&e, "");
    assert!(r.folder);
    assert_eq!(r.title, "Plans.v2");
    // A name whose extension isn't the file's takes the title.
    let mut e = entry("ffffff02", "notes.final", site, "2", "2026-11-20T10:00:00Z");
    e["file"]["FileExtension"] = json!("docx");
    e["file"]["Visualization"]["Title"] = json!("Notes");
    assert_eq!(parse(&e, "").title, "Notes");
    // The address falls back to the document link, then the semantic URL.
    e["file"]["SharePointItem"]["FileUrl"] = json!("");
    e["file"]["ItemProperties"]["Default"]["DocumentLink"] = json!("https://doc/link");
    let r = parse(&e, "");
    assert_eq!(r.web_url, "https://doc/link");
    assert_eq!(r.open_url, "");
    e["file"]["ItemProperties"]["SemanticProperties"]["Url"] = json!("https://semantic/url");
    assert_eq!(parse(&e, "").open_url, "https://semantic/url");
    // Place lines: a list on someone's OneDrive by its access address; a
    // container without a title; Source naming OneDrive.
    let loc = |x: Value| location(&x, "https://ostcovb-my.sharepoint.com/personal/me");
    assert_eq!(
        loc(
            json!({ "Visualization": { "Type": "Lists", "ContainerTitle": "OST Test 2",
                                        "AccessUrl": "https://ostcovb-my.sharepoint.com/personal/t2/Lists/x" },
                    "SharePointItem": { "ContentClass": "STS_List_GenericList" } })
        ),
        "OST Test 2's Lists"
    );
    assert_eq!(
        loc(
            json!({ "Visualization": { "Type": "Word" }, "ItemProperties": { "SemanticProperties": { "ContainerName": "" } } })
        ),
        ""
    );
    assert_eq!(
        loc(
            json!({ "Visualization": { "Type": "Word" }, "Source": "OneDriveForBusiness",
                    "ItemProperties": { "SemanticProperties": { "ContainerName": "OST Test 2" } } })
        ),
        "OST Test 2's Files"
    );
    assert_eq!(
        loc(json!({ "Visualization": { "Type": "Playlist" },
                    "SharePointItem": { "SitePath": "https://ostcovb-my.sharepoint.com/personal/me/" } })),
        "My Lists"
    );
    // The top files' reply as DeltaSync's shape.
    let files = top_entries(&json!({ "value": { "files": [{ "file": { "Id": "x" } }] } }));
    assert_eq!(files.len(), 1);
    assert!(top_entries(&Value::Null).is_empty());
    // Activity kinds.
    assert_eq!(
        [2, 6, 8, 9, 10, 11, 22, 23, 30, 1].map(activity_kind),
        [
            "view",
            "comment",
            "commentResponse",
            "share",
            "attach",
            "mention",
            "trending",
            "calendar",
            "createTask",
            ""
        ]
    );
}
