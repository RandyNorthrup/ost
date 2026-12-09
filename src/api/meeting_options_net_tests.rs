// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Meeting options' requests against the local test server.

use super::*;
use crate::test_support::{ME_OID, MINTED_TOKEN, MockServer, Reply, TENANT, signed_in_config};

const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const THREAD: &str = "19:meeting_OPT@thread.v2";

fn options_url() -> String {
    format!("{MT}/beta/meetings/v1/options/{TENANT}/{ME_OID}/19_meeting_OPT@thread.v2/0/0")
}

fn bearer() -> String {
    format!("Bearer {MINTED_TOKEN}")
}

fn listed() -> Value {
    json!({
        "options": [
            {"name": "AutoAdmittedUsers", "type": "List", "currentValue": "Everyone", "values": ["Everyone", "OrganizerOnly"]},
            {"name": "AllowMeetingChat", "type": "List", "currentValue": "Enabled", "isDisabled": true},
        ],
        "invitees": [{"mri": "8:orgid:x", "upn": "x@example.test"}],
        "translations": {"meetingsOptions_AutoAdmittedUsers_Info": "Who can bypass"},
    })
}

#[tokio::test]
async fn options_are_read_with_the_app_language() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("GET", &options_url(), 200, listed());
    let got = get(&client, TENANT, ME_OID, THREAD, "0").await.unwrap();
    assert_eq!(got.options.len(), 2);
    assert_eq!(got.invitees[0]["upn"], "x@example.test");
    assert_eq!(
        got.translations["meetingsOptions_AutoAdmittedUsers_Info"],
        "Who can bypass"
    );
    let sent = &server.requests_to(&options_url())[0];
    assert_eq!(sent.query("monarch").as_deref(), Some("true"));
    assert_eq!(sent.header("authorization"), Some(bearer().as_str()));
    // The app language, when one is set (other tests may set it).
    assert_ne!(sent.header("accept-language"), Some(""));

    // Not a meeting: nothing sent. A refused read.
    assert!(
        get(&client, TENANT, ME_OID, "19:x/../y@thread.v2", "0")
            .await
            .is_err()
    );
    assert_eq!(server.requests_to(&options_url()).len(), 1);
    server.on("GET", &options_url(), |_| Reply::status(403));
    let e = get(&client, TENANT, ME_OID, THREAD, "0").await.unwrap_err();
    assert!(format!("{e:#}").contains("Meeting options"));
}

#[tokio::test]
async fn apply_posts_every_option_with_the_changes() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("GET", &options_url(), 200, listed());
    // The reply lists the options only: the invitees and strings are kept.
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": true}]}),
    );
    let saved = set(
        &client,
        TENANT,
        ME_OID,
        THREAD,
        "0",
        &[("AutoAdmittedUsers", json!("OrganizerOnly"))],
    )
    .await
    .unwrap();
    assert_eq!(saved.options[0]["currentValue"], "OrganizerOnly");
    assert_eq!(
        saved.invitees,
        listed()["invitees"].as_array().unwrap().clone()
    );
    assert_eq!(saved.translations, listed()["translations"]);
    let posted = server
        .requests_to(&options_url())
        .into_iter()
        .find(|r| r.method == "POST")
        .unwrap();
    assert_eq!(
        posted.json(),
        post_body(
            listed()["options"].as_array().unwrap(),
            &[("AutoAdmittedUsers", json!("OrganizerOnly"))]
        )
    );
    assert_eq!(posted.header("authorization"), Some(bearer().as_str()));

    // A reply with its own invitees and strings replaces them.
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [], "invitees": [], "translations": {"k": "v"}}),
    );
    let saved = set(&client, TENANT, ME_OID, THREAD, "0", &[])
        .await
        .unwrap();
    assert!(saved.invitees.is_empty());
    assert_eq!(saved.translations, json!({"k": "v"}));
}

#[tokio::test]
async fn apply_failures() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("GET", &options_url(), 200, listed());
    // An option the meeting doesn't have: nothing posted.
    let e = set(&client, TENANT, ME_OID, THREAD, "0", &[("Nope", json!(1))])
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("no option Nope"));
    // (The middle-tier token is this test's own, minted with a POST to
    // the sign-in service: only the options are looked at.)
    assert!(
        server
            .requests_to(&options_url())
            .iter()
            .all(|r| r.method != "POST")
    );

    server.on("POST", &options_url(), |_| Reply::text(400, "bad option"));
    let e = set(&client, TENANT, ME_OID, THREAD, "0", &[])
        .await
        .unwrap_err();
    assert!(
        format!("{e:#}").contains("400 Bad Request bad option"),
        "{e:#}"
    );
    server.json("POST", &options_url(), 200, json!({"success": false}));
    let e = set(&client, TENANT, ME_OID, THREAD, "0", &[])
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("weren't saved"));
    server.on("POST", &options_url(), |_| Reply::text(200, "?"));
    assert!(
        set(&client, TENANT, ME_OID, THREAD, "0", &[])
            .await
            .is_err()
    );
}

#[tokio::test]
async fn facilitator_is_turned_on_and_off() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{MT}/beta/meetings/v1/facilitator/options/{ME_OID}/{THREAD}/0");
    server.json(
        "POST",
        &url,
        200,
        json!({"success": true, "options": [{"name": "IsGroupCopilotEnabled", "currentValue": false}]}),
    );
    // The saved value wins over the asked one.
    assert!(
        !set_facilitator(&client, TENANT, ME_OID, THREAD, "0", true)
            .await
            .unwrap()
    );
    let sent = &server.requests_to(&url)[0];
    assert_eq!(sent.query("monarch").as_deref(), Some("true"));
    assert_eq!(
        sent.json(),
        json!({"options": [{"name": "IsGroupCopilotEnabled", "type": "Boolean", "currentValue": true}]})
    );
    // Without the option in the reply, the asked value.
    server.json("POST", &url, 200, json!({"success": true}));
    assert!(
        set_facilitator(&client, TENANT, ME_OID, THREAD, "0", true)
            .await
            .unwrap()
    );
    server.json("POST", &url, 200, json!({"success": false}));
    let e = set_facilitator(&client, TENANT, ME_OID, THREAD, "0", true)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("wasn't changed"));
    server.on("POST", &url, |_| Reply::status(500));
    assert!(
        set_facilitator(&client, TENANT, ME_OID, THREAD, "0", false)
            .await
            .is_err()
    );
    assert!(
        set_facilitator(&client, "t", ME_OID, THREAD, "0", false)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn the_lobby_chat_thread() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{MT}/beta/meetings/lobby/getOrCreateLobbyChatThreadId");
    server.json(
        "POST",
        &url,
        200,
        json!({"lobbyThreadId": "19:lobby_x@thread.v2"}),
    );
    let got = lobby_chat_thread(&client, TENANT, ME_OID, THREAD, "0")
        .await
        .unwrap();
    assert_eq!(got, "19:lobby_x@thread.v2");
    assert_eq!(
        server.requests_to(&url)[0].json(),
        json!({"messageId": "0", "organizerId": ME_OID, "tenantId": TENANT, "threadId": THREAD})
    );
    server.json("POST", &url, 200, json!({"lobbyThreadId": "https://x"}));
    let e = lobby_chat_thread(&client, TENANT, ME_OID, THREAD, "0")
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("No lobby chat"));
    server.on("POST", &url, |_| Reply::status(404));
    assert!(
        lobby_chat_thread(&client, TENANT, ME_OID, THREAD, "0")
            .await
            .is_err()
    );
}

/// A personal account (Teams free): its middle tier takes the access
/// token as the bearer, with the Skype token.
fn personal(server: &MockServer) -> TeamsClient {
    let mut cfg = signed_in_config();
    cfg.set_identity(crate::identity::AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: "8:live:.cid.abc".into(),
        object_id: "00000000-0000-0000-0000-000000000abc".into(),
        tenant_id: None,
        display_name: Some("Free User".into()),
        upn: Some("free@example.test".into()),
    });
    server.sign_in_with(cfg)
}

#[tokio::test]
async fn personal_meeting_options_get_and_apply() {
    let server = MockServer::start();
    let client = personal(&server);
    let url = format!("{MT}/beta/meetings/v2/options/9345427998231");
    server.json("GET", &url, 200, listed());
    let got = personal_get(&client, "9345427998231").await.unwrap();
    assert_eq!(got.options.len(), 2);
    let sent = &server.requests_to(&url)[0];
    assert_eq!(sent.header("authorization"), Some("Bearer test-access"));
    assert_eq!(sent.header("x-skypetoken"), Some("test-skype"));

    server.json(
        "POST",
        &url,
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly"}]}),
    );
    let saved = personal_set(
        &client,
        "9345427998231",
        &[("AutoAdmittedUsers", json!("OrganizerOnly"))],
    )
    .await
    .unwrap();
    assert_eq!(saved.translations, listed()["translations"]);
    let posted = server
        .requests_to(&url)
        .into_iter()
        .find(|r| r.method == "POST")
        .unwrap();
    assert_eq!(posted.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(
        posted.json()["options"][0],
        json!({"name": "AutoAdmittedUsers", "type": "List", "currentValue": "OrganizerOnly", "isRecommended": null})
    );

    // A premium option, an unknown one, a refusal, a failed save.
    let e = personal_set(
        &client,
        "9345427998231",
        &[("AllowMeetingChat", json!("Disabled"))],
    )
    .await
    .unwrap_err();
    assert!(format!("{e:#}").contains("AllowMeetingChat needs Microsoft 365"));
    let e = personal_set(&client, "9345427998231", &[("X", json!(1))])
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("no option X"));
    server.on("POST", &url, |_| Reply::text(403, "premium"));
    let e = personal_set(&client, "9345427998231", &[])
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("403 Forbidden premium"), "{e:#}");
    server.json("POST", &url, 200, json!({"success": false}));
    assert!(personal_set(&client, "9345427998231", &[]).await.is_err());
    server.on("POST", &url, |_| Reply::text(200, "?"));
    assert!(personal_set(&client, "9345427998231", &[]).await.is_err());
    server.on("GET", &url, |_| Reply::status(500));
    assert!(personal_get(&client, "9345427998231").await.is_err());
    assert!(personal_get(&client, "12a").await.is_err());
}
