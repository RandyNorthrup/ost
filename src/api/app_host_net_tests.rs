// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The app host's requests against the local test server: app
//! definitions, Share to Outlook, the tenant's SharePoint host, app
//! contexts and meeting boards.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply, TENANT};
use serde_json::json;

const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";

fn sign_in(server: &MockServer) -> TeamsClient {
    server.mint_tokens();
    server.sign_in()
}

fn bearer(req: &crate::test_support::Request) -> bool {
    req.header("authorization")
        .is_some_and(|h| h.starts_with("Bearer ") && h.len() > 7)
}

#[tokio::test]
async fn facts_are_read_once_per_app() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}/beta/users/apps/definitions/host%3Afacts-1");
    server.json(
        "GET",
        &url,
        200,
        json!({
            "id": "host:facts-1",
            "manifestVersion": "1.16",
            "validDomains": ["*.contoso.example"],
            "staticTabs": [{"entityId": "home", "name": "Home", "contentUrl": "https://app.contoso.example/home", "scopes": ["personal"]}],
            "webApplicationInfo": {"id": "aad-app", "resource": "api://contoso.example/aad-app"},
            "isFullTrust": true,
        }),
    );
    assert_eq!(cached_facts("host:facts-1"), None);
    let f = facts(&client, "host:facts-1").await.unwrap();
    assert_eq!(f.manifest_version, "1.16");
    assert_eq!(f.web_app_id, "aad-app");
    assert!(f.full_trust && !f.microsoft_owned);
    assert_eq!(
        f.valid_domains,
        ["*.contoso.example", "app.contoso.example"]
    );
    assert_eq!(f.static_tabs[0].entity_id, "home");
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    assert!(bearer(&sent[0]));
    // Kept: asked once.
    assert_eq!(cached_facts("host:facts-1"), Some(f.clone()));
    assert_eq!(facts(&client, "host:facts-1").await.unwrap(), f);
    assert_eq!(server.requests_to(&url).len(), 1);

    // An app the middle tier doesn't know is an error, and isn't kept.
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/definitions/host-missing"),
        404,
        json!({}),
    );
    assert!(facts(&client, "host-missing").await.is_err());
    assert_eq!(cached_facts("host-missing"), None);
}

#[tokio::test]
async fn share_to_outlook_makes_a_draft_and_discards_it() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}/beta/shareToOutlook/GetEmailIdForConversation");
    server.json("GET", &url, 200, json!({"id": "AAMk=draft/1"}));
    let id = share_to_outlook_email(&client, "19:abc@thread.v2", "1700000000000", "")
        .await
        .unwrap();
    assert_eq!(id, "AAMk=draft/1");
    let sent = server.requests_to(&url);
    assert_eq!(
        sent[0].query("threadId").as_deref(),
        Some("19:abc@thread.v2")
    );
    assert_eq!(sent[0].query("messageId").as_deref(), Some("1700000000000"));
    assert_eq!(sent[0].query("locale").as_deref(), Some("en-us"));
    assert_eq!(sent[0].query("bodyType"), None);
    assert!(bearer(&sent[0]));

    // The draft id under emailId, or the answer itself; a body type.
    server.json("GET", &url, 200, json!({"emailId": "e2"}));
    let id = share_to_outlook_email(&client, "19:abc@thread.v2", "1", "Html")
        .await
        .unwrap();
    assert_eq!(id, "e2");
    assert_eq!(
        server.requests_to(&url)[1].query("bodyType").as_deref(),
        Some("Html")
    );
    server.json("GET", &url, 200, json!("e3"));
    assert_eq!(
        share_to_outlook_email(&client, "19:abc@thread.v2", "1", "")
            .await
            .unwrap(),
        "e3"
    );
    // No draft, or a refusal: errors.
    server.json("GET", &url, 200, json!({}));
    let e = share_to_outlook_email(&client, "19:abc@thread.v2", "1", "")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "No email draft for the conversation");
    server.json("GET", &url, 500, json!({}));
    assert!(
        share_to_outlook_email(&client, "19:abc@thread.v2", "1", "")
            .await
            .is_err()
    );
    // Not a conversation: refused before asking.
    let before = server.requests_to(&url).len();
    for bad in ["8:orgid:x", "19:a/b@thread.v2", "19:a b"] {
        assert!(share_to_outlook_email(&client, bad, "1", "").await.is_err());
    }
    assert_eq!(server.requests_to(&url).len(), before);

    let discard = format!("{MT}/v1/shareToOutlook/email");
    server.on("DELETE", &discard, |_| Reply::status(204));
    share_to_outlook_discard(&client, "AAMk=draft/1")
        .await
        .unwrap();
    let sent = server.requests_to(&discard);
    assert_eq!(sent[0].method, "DELETE");
    assert_eq!(sent[0].query("emailId").as_deref(), Some("AAMk=draft/1"));
    assert!(sent[0].url.contains("emailId=AAMk%3Ddraft%2F1"));
    server.on("DELETE", &discard, |_| Reply::status(404));
    assert!(share_to_outlook_discard(&client, "x").await.is_err());
}

#[tokio::test]
async fn the_tenants_sharepoint_host_comes_from_the_root_site_and_is_kept() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = "https://graph.microsoft.com/v1.0/sites/root";
    // A failing answer is not kept.
    server.json("GET", url, 503, json!({}));
    assert_eq!(sharepoint_host(&client).await, "");
    server.json(
        "GET",
        url,
        200,
        json!({"siteCollection": {"hostname": "contoso.sharepoint.com"}}),
    );
    assert_eq!(sharepoint_host(&client).await, "contoso.sharepoint.com");
    assert_eq!(sharepoint_host(&client).await, "contoso.sharepoint.com");
    let sent = server.requests_to(url);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].query("$select").as_deref(), Some("siteCollection"));
    assert_eq!(sent[1].header("authorization"), Some("Bearer test-graph"));
}

#[tokio::test]
async fn my_site_is_read_from_the_drive() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = "https://graph.microsoft.com/v1.0/me/drive";
    server.json(
        "GET",
        url,
        200,
        json!({"webUrl": "https://contoso-my.sharepoint.com/personal/test_user_contoso_com/Documents"}),
    );
    assert_eq!(
        my_site(&client).await,
        Some((
            "contoso-my.sharepoint.com".into(),
            "/personal/test_user_contoso_com".into()
        ))
    );
    assert_eq!(
        server.requests_to(url)[0].query("$select").as_deref(),
        Some("webUrl")
    );
    // Too short a path, no address, or an error: none.
    server.json(
        "GET",
        url,
        200,
        json!({"webUrl": "https://contoso-my.sharepoint.com/personal"}),
    );
    assert_eq!(my_site(&client).await, None);
    server.json("GET", url, 200, json!({}));
    assert_eq!(my_site(&client).await, None);
    server.json("GET", url, 403, json!({}));
    assert_eq!(my_site(&client).await, None);
}

#[tokio::test]
async fn a_channel_tabs_context_carries_its_channel_and_team() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/definitions/ctx-app"),
        200,
        json!({"manifestVersion": "1.12"}),
    );
    let channel = "19:chan@thread.tacv2";
    let team = "19:team@thread.tacv2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/19%3Achan%40thread.tacv2"),
        200,
        json!({"properties": {"topic": "Design", "threadType": "space", "channelDocsFolderRelativeUrl": "/sites/T/Shared Documents/Design"}}),
    );
    let me = format!("8:orgid:{ME_OID}");
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/19%3Ateam%40thread.tacv2"),
        200,
        json!({
            "properties": {"spaceThreadTopic": "Team T", "groupId": "group-1", "sharepointSiteUrl": "https://contoso.sharepoint.com/sites/T/"},
            "members": [{"id": "8:orgid:someone", "role": "User"}, {"id": me, "role": "Admin"}],
        }),
    );
    let c = context(&client, "ctx-app", channel, team).await.unwrap();
    assert_eq!(c["appId"], "ctx-app");
    assert_eq!(c["manifestVersion"], "1.12");
    assert_eq!(c["tid"], TENANT);
    assert_eq!(c["userObjectId"], ME_OID);
    assert_eq!(c["upn"], "test.user@example.test");
    assert_eq!(c["channelId"], channel);
    assert_eq!(c["channelName"], "Design");
    assert_eq!(c["channelType"], "Regular");
    assert_eq!(c["teamId"], team);
    assert_eq!(c["teamName"], "Team T");
    assert_eq!(c["groupId"], "group-1");
    assert_eq!(c["userTeamRole"], 0);
    assert_eq!(c["teamSiteDomain"], "contoso.sharepoint.com");
    assert_eq!(c["teamSitePath"], "/sites/T");
    assert_eq!(c["chatId"], "");
    assert_eq!(c["sessionId"], session_id());
    // A channel doesn't ask for the tenant's site.
    assert!(
        server
            .requests_to("https://graph.microsoft.com/v1.0/sites/root")
            .is_empty()
    );
    let props = server.requests_to(&format!("{CHAT}/v1/threads/19%3Achan%40thread.tacv2"));
    assert_eq!(props[0].query("view").as_deref(), Some("msnp24Equivalent"));
    assert_eq!(
        props[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
}

#[tokio::test]
async fn a_channel_whose_threads_fail_still_has_a_context() {
    let server = MockServer::start();
    let client = sign_in(&server);
    // The app's definition fails too: Teams' devPreview manifest version.
    server.on("GET", CHAT, |_| Reply::status(500));
    let channel = "19:solo@thread.skype";
    let c = context(&client, "ctx-broken", channel, "").await.unwrap();
    assert_eq!(c["manifestVersion"], "devPreview");
    assert_eq!(c["channelId"], channel);
    // No team thread given: the channel's own is the team's.
    assert_eq!(c["teamId"], channel);
    assert_eq!(c["channelName"], "General");
    assert_eq!(c["userTeamRole"], 1);
    assert_eq!(c["teamSiteUrl"], "");
}

#[tokio::test]
async fn chats_and_personal_apps_carry_the_tenants_sharepoint_host() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/sites/root",
        200,
        json!({"siteCollection": {"hostname": "fabrikam.sharepoint.com"}}),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/definitions/"),
        200,
        json!({"manifestVersion": "1.5"}),
    );
    let chat = context(&client, "ctx-chat", "19:meeting_x@thread.v2", "")
        .await
        .unwrap();
    assert_eq!(chat["chatId"], "19:meeting_x@thread.v2");
    assert_eq!(chat["teamSiteDomain"], "fabrikam.sharepoint.com");
    assert_eq!(chat["channelId"], "");
    use base64::Engine as _;
    assert_eq!(
        chat["meetingId"],
        base64::engine::general_purpose::STANDARD.encode("0#19:meeting_x@thread.v2#0")
    );
    let personal = context(&client, "ctx-personal", "", "").await.unwrap();
    assert_eq!(personal["teamSiteDomain"], "fabrikam.sharepoint.com");
    assert_eq!(personal["chatId"], "");
    assert!(personal.get("defaultOneNoteSectionId").is_none());
    assert!(personal.get("teamId").is_none());
    // No thread properties were asked for.
    assert!(server.requests_to(CHAT).is_empty());
}

#[tokio::test]
async fn meeting_boards_are_asked_for_and_kept_as_teams_does() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let organizer = "aaaaaaaa-0000-0000-0000-000000000001";
    let board = format!("{MT}/beta/meetings/fluidboard");
    server.json(
        "GET",
        &board,
        200,
        json!({"url": "https://whiteboard.cloud.microsoft/me/whiteboards/b1", "shareUrl": "x"}),
    );
    let url = meeting_board(
        &client,
        "19:meeting_m@thread.v2",
        "",
        organizer,
        "Plan & review",
    )
    .await
    .unwrap();
    assert_eq!(url, "https://whiteboard.cloud.microsoft/me/whiteboards/b1");
    let q = &server.requests_to(&board)[0];
    assert_eq!(
        q.query("threadId").as_deref(),
        Some("19:meeting_m@thread.v2")
    );
    assert_eq!(q.query("messageId").as_deref(), Some("0"));
    assert_eq!(q.query("organizerId"), Some(format!("8:orgid:{organizer}")));
    assert_eq!(q.query("tenantId").as_deref(), Some(TENANT));
    assert_eq!(q.query("meetingTitle").as_deref(), Some("Plan & review"));
    assert!(bearer(q));
    // A channel meeting's post id is kept; anything else reads as "0".
    meeting_board(&client, "19:c@thread.tacv2", "1700", organizer, "t")
        .await
        .unwrap();
    meeting_board(&client, "19:c@thread.tacv2", "17a", organizer, "t")
        .await
        .unwrap();
    let sent = server.requests_to(&board);
    assert_eq!(sent[1].query("messageId").as_deref(), Some("1700"));
    assert_eq!(sent[2].query("messageId").as_deref(), Some("0"));
    // No https board: an error.
    server.json("GET", &board, 200, json!({"url": "file:///x"}));
    assert!(
        meeting_board(&client, "19:c@thread.v2", "", organizer, "t")
            .await
            .is_err()
    );
    server.json("GET", &board, 429, json!({}));
    assert!(
        meeting_board(&client, "19:c@thread.v2", "", organizer, "t")
            .await
            .is_err()
    );

    // Keeping the board: the address without its proof token, as JSON.
    let save = format!("{MT}/beta/meetings/v2/whiteboard");
    server.json("POST", &save, 200, json!({"success": true}));
    save_meeting_board(
        &client,
        "19:meeting_m@thread.v2",
        "",
        organizer,
        "https://whiteboard.cloud.microsoft/me/whiteboards/b1?proofToken=secret&x=1",
    )
    .await
    .unwrap();
    let sent = server.requests_to(&save);
    assert_eq!(
        sent[0].json(),
        json!("https://whiteboard.cloud.microsoft/me/whiteboards/b1?x=1")
    );
    assert_eq!(sent[0].query("messageId").as_deref(), Some("0"));
    // Somewhere else is refused before asking.
    assert!(
        save_meeting_board(
            &client,
            "19:m@thread.v2",
            "",
            organizer,
            "https://evil.example/b"
        )
        .await
        .is_err()
    );
    assert_eq!(server.requests_to(&save).len(), 1);
    server.json("POST", &save, 500, json!({}));
    assert!(
        save_meeting_board(
            &client,
            "19:m@thread.v2",
            "",
            organizer,
            "https://app.whiteboard.microsoft.com/b"
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn annotation_boards_are_asked_for_and_kept() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let organizer = "aaaaaaaa-0000-0000-0000-000000000002";
    let url = format!("{MT}/beta/meetings/annotation");
    server.json(
        "GET",
        &url,
        200,
        json!({"url": "https://eu.whiteboard.microsoft.com/annotate/1"}),
    );
    let got = meeting_annotation_board(&client, "19:meeting_a@thread.v2", organizer, "Sync")
        .await
        .unwrap();
    assert_eq!(got, "https://eu.whiteboard.microsoft.com/annotate/1");
    let q = &server.requests_to(&url)[0];
    assert_eq!(q.query("messageId"), None);
    assert_eq!(q.query("meetingTitle").as_deref(), Some("Sync"));
    assert_eq!(q.query("organizerId"), Some(format!("8:orgid:{organizer}")));
    server.json("GET", &url, 200, json!({}));
    let e = meeting_annotation_board(&client, "19:meeting_a@thread.v2", organizer, "Sync")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "No annotation board for this meeting");
    server.json("GET", &url, 403, json!({}));
    assert!(
        meeting_annotation_board(&client, "19:meeting_a@thread.v2", organizer, "Sync")
            .await
            .is_err()
    );

    server.on("POST", &url, |_| Reply::status(200));
    save_meeting_annotation_board(
        &client,
        "19:meeting_a@thread.v2",
        organizer,
        "https://eu.whiteboard.microsoft.com/annotate/1?proofToken",
    )
    .await
    .unwrap();
    let posts: Vec<_> = server
        .requests_to(&url)
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].json(),
        json!("https://eu.whiteboard.microsoft.com/annotate/1")
    );
    assert_eq!(posts[0].query("messageId").as_deref(), Some("0"));
    assert!(
        save_meeting_annotation_board(&client, "19:m@thread.v2", organizer, "not a url")
            .await
            .is_err()
    );
    server.on("POST", &url, |_| Reply::status(500));
    assert!(
        save_meeting_annotation_board(
            &client,
            "19:m@thread.v2",
            organizer,
            "https://eu.whiteboard.microsoft.com/annotate/1"
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn without_a_middle_tier_the_host_asks_nothing() {
    let server = MockServer::start();
    let mut c = crate::test_support::signed_in_config();
    c.set_region_gtms(json!({"chatService": CHAT}));
    let client = server.sign_in_with(c);
    assert!(facts(&client, "host-no-mt").await.is_err());
    assert!(
        share_to_outlook_email(&client, "19:a@thread.v2", "1", "")
            .await
            .is_err()
    );
    assert!(share_to_outlook_discard(&client, "e").await.is_err());
    assert!(
        meeting_board(&client, "19:a@thread.v2", "", "o", "t")
            .await
            .is_err()
    );
    assert!(
        meeting_annotation_board(&client, "19:a@thread.v2", "o", "t")
            .await
            .is_err()
    );
    assert!(server.requests().is_empty());
}
