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

/// The new meeting's join link (its thread, the organizer and tenant).
fn join_link() -> String {
    format!(
        "https://teams.microsoft.com/l/meetup-join/19%3ameeting_OPT%40thread.v2/0?context=%7b%22Tid%22%3a%22{TENANT}%22%2c%22Oid%22%3a%22{ME_OID}%22%7d"
    )
}

fn posts(server: &MockServer) -> Vec<Value> {
    server
        .requests_to(&options_url())
        .into_iter()
        .filter(|r| r.method == "POST")
        .map(|r| r.json())
        .collect()
}

// TASK-1091: a new meeting's picked options, set on its link, each one
// checked in the answer.
#[tokio::test]
async fn a_new_meetings_picked_options_are_set_and_confirmed() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("GET", &options_url(), 200, listed());
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": true}]}),
    );
    let picked = [("AutoAdmittedUsers", json!("OrganizerOnly"))];
    let got = set_for_new_meeting(&client, &join_link(), &picked).await;
    assert_eq!(got.set, ["AutoAdmittedUsers"]);
    assert!(got.failed.is_empty() && got.error.is_empty());
    assert!(!got.gone && !got.changed);
    // (What the meeting had before: a Try again compares it.)
    assert_eq!(
        got.seen,
        json!({"AutoAdmittedUsers": "Everyone"})
            .as_object()
            .unwrap()
            .clone()
    );
    // One POST: every option, only the picked one changed.
    let sent = posts(&server);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0],
        post_body(listed()["options"].as_array().unwrap(), &picked)
    );

    // Nothing picked: nothing asked.
    let before = server.requests_to(&options_url()).len();
    assert_eq!(
        set_for_new_meeting(&client, &join_link(), &[]).await,
        NewMeetingOptions::default()
    );
    assert_eq!(server.requests_to(&options_url()).len(), before);
}

// TASK-1091: the create carried the picks, as Teams' create does: the read
// after it finds every one of them, and nothing is posted.
#[tokio::test]
async fn picks_the_create_carried_are_set_with_nothing_posted() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let mut has = listed();
    has["options"][0]["currentValue"] = json!("OrganizerOnly");
    server.json("GET", &options_url(), 200, has);
    let got = set_for_new_meeting(
        &client,
        &join_link(),
        &[("AutoAdmittedUsers", json!("OrganizerOnly"))],
    )
    .await;
    assert_eq!(got.set, ["AutoAdmittedUsers"]);
    assert!(got.failed.is_empty() && got.error.is_empty(), "{got:?}");
    assert!(posts(&server).is_empty());
    assert_eq!(got.seen["AutoAdmittedUsers"], "OrganizerOnly");
}

// Some there, some not: only those it hasn't got are sent. One the
// meeting has already counts as set, even one the organization locks there.
#[tokio::test]
async fn only_the_picks_the_create_missed_are_set_after_it() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let has = json!({"options": [
        {"name": "AutoAdmittedUsers", "type": "List", "currentValue": "OrganizerOnly", "isDisabled": true},
        {"name": "AutoRecordAndTranscribeMode", "type": "List", "currentValue": "Off"},
    ]});
    server.json("GET", &options_url(), 200, has.clone());
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoRecordAndTranscribeMode", "currentValue": "AutoRecordingAndTranscription", "success": true}]}),
    );
    let record = (
        "AutoRecordAndTranscribeMode",
        json!("AutoRecordingAndTranscription"),
    );
    let got = set_for_new_meeting(
        &client,
        &join_link(),
        &[
            ("AutoAdmittedUsers", json!("OrganizerOnly")),
            record.clone(),
        ],
    )
    .await;
    assert_eq!(
        got.set,
        ["AutoAdmittedUsers", "AutoRecordAndTranscribeMode"]
    );
    assert!(got.failed.is_empty() && got.error.is_empty(), "{got:?}");
    let sent = posts(&server);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0],
        post_body(has["options"].as_array().unwrap(), &[record])
    );
}

/// Someone as a people picker's Apply sends them.
fn person(id: &str) -> Value {
    json!({"mri": format!("8:orgid:{id}"), "upn": format!("{id}@example.test"), "objectId": id})
}

/// A meeting's options with these co-organizers.
fn with_co_organizers(people: Value) -> Value {
    json!({"success": true, "options": [
        {"name": "AutoAdmittedUsers", "type": "List", "currentValue": "Everyone"},
        {"name": "CoOrganizers", "type": "PeopleSelection", "selectedPeople": people, "success": true},
    ]})
}

// TASK-1094 (Codex on #1281): people applied on the meeting made at More
// options go along to another place's. A people picker's value is in
// `selectedPeople`; looked for in `currentValue`, they were never confirmed.
#[tokio::test]
async fn a_new_meetings_picked_people_are_set_and_confirmed() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "GET",
        &options_url(),
        200,
        with_co_organizers(json!([person("c")])),
    );
    // The answer names them in its own order, with more about each.
    let mut both = [person("b"), person("a")];
    both[0]["userType"] = json!("Member");
    server.json("POST", &options_url(), 200, with_co_organizers(json!(both)));
    let picked = [("CoOrganizers", json!([person("a"), person("b")]))];
    let got = set_for_new_meeting(&client, &join_link(), &picked).await;
    assert_eq!(got.set, ["CoOrganizers"], "{got:?}");
    assert!(got.failed.is_empty() && got.error.is_empty(), "{got:?}");
    assert_eq!(got.seen["CoOrganizers"], json!([person("c")]));
    assert_eq!(posts(&server).len(), 1);

    // There already (their create or an earlier post): nothing posted.
    server.json("GET", &options_url(), 200, with_co_organizers(json!(both)));
    let got = set_for_new_meeting(&client, &join_link(), &picked).await;
    assert_eq!(got.set, ["CoOrganizers"], "{got:?}");
    assert_eq!(posts(&server).len(), 1, "still the first");
}

// The same people kept for a later start: shown as picked until they are
// set, and found set at that start.
#[tokio::test]
async fn picked_people_are_shown_and_found_at_a_later_start() {
    let mut p = pending(&join_link(), "8:orgid:me");
    p.picks = json!({"CoOrganizers": [person("a")]})
        .as_object()
        .unwrap()
        .clone();
    let options = |people: Value| {
        let all = with_co_organizers(people);
        all["options"].as_array().unwrap().clone()
    };
    let (shown, being) = with_picks(&options(json!([])), &p);
    assert_eq!(being, ["CoOrganizers"]);
    assert_eq!(shown[1]["selectedPeople"], json!([person("a")]));
    assert!(shown[1].get("currentValue").is_none(), "{shown:?}");
    assert!(with_picks(&options(json!([person("a")])), &p).1.is_empty());

    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "GET",
        &options_url(),
        200,
        with_co_organizers(json!([person("a")])),
    );
    let v = settle_resumed(&client, &p, None).await;
    assert_eq!(v["set"], json!(["CoOrganizers"]), "{v}");
    assert!(posts(&server).is_empty());
}

// TASK-1094 (Codex on #1281): nobody is invited to a new meeting yet, so its
// people pickers had nobody to offer. They offer whom its form names.
#[tokio::test]
async fn a_new_meetings_pickers_offer_its_forms_attendees() {
    const PROFILES: &str = "https://teams.microsoft.com/api/mt/amer/beta/users/fetchShortProfile";
    const OID: &str = "0e1a0000-0000-4000-8000-0000001094a1";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let already = json!({"mri": "8:orgid:X", "upn": "x@example.test", "objectId": "x"});
    let mut o = MeetingOptions {
        invitees: vec![already.clone()],
        ..Default::default()
    };
    offer_attendees(&client, &mut o, &[]).await;
    assert!(server.requests_to(PROFILES).is_empty(), "nobody named");

    server.json(
        "POST",
        PROFILES,
        200,
        json!({"value": [
            {"mri": "8:orgid:ann", "objectId": "ann", "userPrincipalName": "ann@example.test", "email": "Ann.A@example.test", "tenantId": "t1"},
            // (No object id of its own, no sign-in name: from the others.)
            {"mri": format!("8:orgid:{OID}"), "email": "bo@other.test", "type": "Federated"},
            {"mri": "8:orgid:x", "objectId": "x", "userPrincipalName": "x@example.test"},
            {"mri": "8:orgid:unknown", "email": "unknown_email_address@invalid.teams.ms"},
            {"mri": "8:live:.cid.1", "email": "free@example.test"},
            {"mri": "8:orgid:nameless", "objectId": "nameless"},
        ]}),
    );
    let named: Vec<String> = ["ann.a@example.test", "bo@other.test"]
        .map(String::from)
        .into();
    offer_attendees(&client, &mut o, &named).await;
    assert_eq!(
        o.invitees,
        [
            already.clone(),
            json!({"mri": "8:orgid:ann", "upn": "ann@example.test", "objectId": "ann", "tenantId": "t1", "isFederated": false}),
            json!({"mri": format!("8:orgid:{OID}"), "upn": "bo@other.test", "objectId": OID, "isFederated": true}),
        ]
    );
    let asked = &server.requests_to(PROFILES)[0];
    assert_eq!(asked.json(), json!(named));
    assert_eq!(asked.query("isMailAddress").as_deref(), Some("true"));

    // A lookup that fails: the options are shown all the same.
    server.on("POST", PROFILES, |_| Reply::status(503));
    o.invitees.truncate(1);
    offer_attendees(&client, &mut o, &named).await;
    assert_eq!(o.invitees, [already]);
}

#[test]
fn a_create_carries_only_options_of_a_known_type() {
    let picks = json!({"AutoAdmittedUsers": "OrganizerOnly", "AutoRecordAndTranscribeMode": 1, "Other": "x"});
    assert_eq!(
        with_create(picks.as_object().unwrap()),
        [json!({"name": "AutoAdmittedUsers", "type": "List", "currentValue": "OrganizerOnly"})]
    );
}

#[tokio::test]
async fn a_new_meetings_option_not_set_is_named() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("GET", &options_url(), 200, listed());
    let lobby = ("AutoAdmittedUsers", json!("OrganizerOnly"));

    // Locked by the organization (isDisabled), or not the meeting's: not sent.
    let got = set_for_new_meeting(
        &client,
        &join_link(),
        &[("AllowMeetingChat", json!("Disabled")), ("Nope", json!(1))],
    )
    .await;
    assert_eq!(got.failed, ["AllowMeetingChat", "Nope"]);
    assert!(got.set.is_empty());
    assert!(got.error.contains("organization"), "{}", got.error);
    assert!(posts(&server).is_empty());

    // A 200 that refuses the option, even one that names the value asked for.
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": false}]}),
    );
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert_eq!(got.failed, ["AutoAdmittedUsers"]);
    assert!(!got.error.is_empty());

    // An answer that doesn't list it: read back, still the old value.
    server.json("POST", &options_url(), 200, json!({"success": true}));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert_eq!(got.failed, ["AutoAdmittedUsers"]);
    // (Read back with the value asked for: set.)
    let got = set_for_new_meeting(
        &client,
        &join_link(),
        &[("AutoAdmittedUsers", json!("Everyone"))],
    )
    .await;
    assert_eq!(got.set, ["AutoAdmittedUsers"]);
    assert!(got.failed.is_empty() && got.error.is_empty());

    // A refused save: each one picked named, with why.
    server.on("POST", &options_url(), |_| Reply::text(403, "policy"));
    let got = set_for_new_meeting(
        &client,
        &join_link(),
        &[lobby.clone(), ("AllowMeetingChat", json!("Disabled"))],
    )
    .await;
    assert_eq!(got.failed, ["AllowMeetingChat", "AutoAdmittedUsers"]);
    assert!(got.error.contains("403"), "{}", got.error);

    // No Teams link: nothing asked, all named.
    let n = server.requests_to(&options_url()).len();
    let got = set_for_new_meeting(&client, "https://example.test/x", &[lobby]).await;
    assert_eq!(got.failed, ["AutoAdmittedUsers"]);
    assert_eq!(server.requests_to(&options_url()).len(), n);
}

fn gets(server: &MockServer) -> usize {
    server
        .requests_to(&options_url())
        .iter()
        .filter(|r| r.method == "GET")
        .count()
}

// TASK-1091: a 404 for a meeting never read may be the options service not
// knowing the meeting just made yet: read once more, then "failed" (not
// "gone"), the picks kept and Try again offered. A Try again while it still
// doesn't know it: the same. Once it does, Try again sets them.
#[tokio::test]
async fn a_first_try_404_is_failed_with_try_again_not_gone() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let lobby = ("AutoAdmittedUsers", json!("OrganizerOnly"));
    server.on("GET", &options_url(), |_| Reply::text(404, "not yet"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert!(!got.gone, "not said as gone");
    assert!(got.not_found_yet);
    assert_eq!(got.failed, ["AutoAdmittedUsers"]);
    assert_eq!(gets(&server), 2, "read once more first");
    assert!(posts(&server).is_empty());
    // Through settle: kept for a later start.
    let file = pending_file("notyet");
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(&file, &p).unwrap());
    let v = settle(&client, &p, Some(&file)).await;
    drop(claim);
    assert_eq!(v["gone"], false);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]));
    assert!(pending_for(&file, &join_link(), NOW).is_some(), "kept");
    // Try again (with the answer's seen: none, never read), still unknown.
    let again = PendingOptions {
        seen: v["seen"].as_object().cloned().unwrap_or_default(),
        ..p.clone()
    };
    assert!(again.seen.is_empty());
    let claim = held(pending_add(&file, &again).unwrap());
    let v = settle(&client, &again, Some(&file)).await;
    drop(claim);
    assert_eq!(v["gone"], false, "never read: not gone");
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]));
    assert!(
        pending_for(&file, &join_link(), NOW).is_some(),
        "still kept"
    );
    // The meeting is known now: Try again sets the pick.
    server.json("GET", &options_url(), 200, listed());
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": true}]}),
    );
    let v = settle(&client, &again, Some(&file)).await;
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]));
    assert!(pending_for(&file, &join_link(), NOW).is_none());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: a first try's 404 that the second read finds: set, nothing said.
#[tokio::test]
async fn a_new_meeting_known_at_the_second_read_is_set() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let reads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let n = reads.clone();
    server.on("GET", &options_url(), move |_| {
        if n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            Reply::text(404, "not yet")
        } else {
            Reply::json(200, listed())
        }
    });
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": true}]}),
    );
    let lobby = ("AutoAdmittedUsers", json!("OrganizerOnly"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert_eq!(got.set, ["AutoAdmittedUsers"]);
    assert!(got.failed.is_empty() && !got.gone);
    // The 404 and the second read that finds it: the save posts over that
    // one, never reading again.
    assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 2);
}

// TASK-1091: 410 says the meeting is gone, on a first try too; a 404 does
// once the meeting's options were read before (a Try again with `seen`).
#[tokio::test]
async fn a_new_meeting_gone_is_said_as_gone() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let lobby = ("AutoAdmittedUsers", json!("OrganizerOnly"));
    server.on("GET", &options_url(), |_| Reply::text(410, "gone"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert!(got.gone);
    assert_eq!(got.failed, ["AutoAdmittedUsers"]);
    assert_eq!(gets(&server), 1, "no second read after a 410");
    assert!(posts(&server).is_empty());
    // Gone between the read and the save.
    server.json("GET", &options_url(), 200, listed());
    server.on("POST", &options_url(), |_| Reply::text(410, "gone"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert!(got.gone);
    // A Try again's 404 (its options read before), at the read or at the
    // save: gone.
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let read_once = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    let seen = read_once.seen.clone();
    assert!(!seen.is_empty(), "read: seen filled");
    server.on("POST", &options_url(), |_| Reply::text(404, "no meeting"));
    let got = set_for_new_meeting_since(
        &client,
        &join_link(),
        std::slice::from_ref(&lobby),
        Some(&seen),
    )
    .await;
    assert!(got.gone && !got.not_found_yet);
    server.on("GET", &options_url(), |_| Reply::text(404, "no meeting"));
    let got = set_for_new_meeting_since(
        &client,
        &join_link(),
        std::slice::from_ref(&lobby),
        Some(&seen),
    )
    .await;
    assert!(got.gone);
    // Any other refusal is not "gone": a Try again may still work.
    server.json("GET", &options_url(), 200, listed());
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert!(!got.gone && got.failed == ["AutoAdmittedUsers"]);
}

// TASK-1091: whoever comes in with `seen` leaves with it: a Try again whose
// read fails (500, no network) hands the first read's values back, so the
// next Try again still finds a change made since and sends nothing.
#[tokio::test]
async fn a_try_again_that_cannot_read_keeps_what_was_seen() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let lobby = ("AutoAdmittedUsers", json!("OrganizerOnly"));
    server.json("GET", &options_url(), 200, listed());
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let first = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    let seen = first.seen.clone();
    assert!(!seen.is_empty());
    // Try again: the read fails.
    server.on("GET", &options_url(), |_| Reply::text(500, "down"));
    let again = set_for_new_meeting_since(
        &client,
        &join_link(),
        std::slice::from_ref(&lobby),
        Some(&seen),
    )
    .await;
    assert_eq!(again.seen, seen, "handed back");
    assert!(!again.gone);
    // Someone sets the lobby in Teams meanwhile; the next Try again sees it.
    let mut changed = listed();
    for o in changed["options"].as_array_mut().unwrap() {
        if o["name"] == "AutoAdmittedUsers" {
            o["currentValue"] = json!("InvitedUsers");
        }
    }
    server.json("GET", &options_url(), 200, changed);
    let n = posts(&server).len();
    let last = set_for_new_meeting_since(
        &client,
        &join_link(),
        std::slice::from_ref(&lobby),
        Some(&again.seen),
    )
    .await;
    assert!(last.changed, "a change made since is found");
    assert_eq!(posts(&server).len(), n, "nothing sent");
}

// TASK-1091: a Try again whose meeting's options were changed since the
// first try read them (someone set them in Teams): nothing sent, "changed".
// Unchanged, or already the pick: sent as asked.
#[tokio::test]
async fn a_try_again_sends_nothing_over_a_change_made_since() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("GET", &options_url(), 200, listed());
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": true}]}),
    );
    let lobby = [("AutoAdmittedUsers", json!("OrganizerOnly"))];
    let was = |v: &str| json!({"AutoAdmittedUsers": v}).as_object().unwrap().clone();
    // Read first as EveryoneInCompany; it's Everyone now: changed since.
    let got = set_for_new_meeting_since(
        &client,
        &join_link(),
        &lobby,
        Some(&was("EveryoneInCompany")),
    )
    .await;
    assert!(got.changed);
    assert_eq!(got.failed, ["AutoAdmittedUsers"]);
    assert!(posts(&server).is_empty(), "nothing sent over the change");
    // As it was read: sent.
    let got =
        set_for_new_meeting_since(&client, &join_link(), &lobby, Some(&was("Everyone"))).await;
    assert!(!got.changed);
    assert_eq!(got.set, ["AutoAdmittedUsers"]);
    assert_eq!(posts(&server).len(), 1);
}

// TASK-1091: a Try again posts over exactly the values it checked for
// changes: the one read, never a later one that could hold a change made
// meanwhile and overwrite it unchecked. Work and personal meetings alike.
#[tokio::test]
async fn a_try_again_posts_over_the_values_it_checked() {
    posts_over_the_values_checked(false).await;
}

#[tokio::test]
async fn a_personal_meetings_try_again_posts_over_the_values_it_checked() {
    posts_over_the_values_checked(true).await;
}

async fn posts_over_the_values_checked(personal_account: bool) {
    let server = MockServer::start();
    let (client, url, link) = if personal_account {
        (
            personal(&server),
            format!("{MT}/beta/meetings/v2/options/9345427998231"),
            "https://teams.live.com/meet/9345427998231?p=x".to_string(),
        )
    } else {
        let client = server.sign_in();
        server.mint_tokens();
        (client, options_url(), join_link())
    };
    // The first read as it was seen; any read after it a change made
    // in Teams meanwhile (the lobby, and the chat).
    let reads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let n = reads.clone();
    server.on("GET", &url, move |_| {
        let mut v = listed();
        if n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) > 0 {
            v["options"][0]["currentValue"] = json!("EveryoneInCompany");
            v["options"][1]["currentValue"] = json!("Disabled");
        }
        Reply::json(200, v)
    });
    server.json(
        "POST",
        &url,
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": true}]}),
    );
    let lobby = [("AutoAdmittedUsers", json!("OrganizerOnly"))];
    let seen = json!({"AutoAdmittedUsers": "Everyone"});
    let got = set_for_new_meeting_since(&client, &link, &lobby, seen.as_object()).await;
    assert_eq!(
        got.set,
        ["AutoAdmittedUsers"],
        "personal: {personal_account}"
    );
    assert_eq!(
        reads.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "only the read checked, personal: {personal_account}"
    );
    let posted: Vec<Value> = server
        .requests_to(&url)
        .into_iter()
        .filter(|r| r.method == "POST")
        .map(|r| r.json())
        .collect();
    assert_eq!(posted.len(), 1);
    let chat = posted[0]["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"] == "AllowMeetingChat")
        .map(|o| o["currentValue"].clone());
    assert_eq!(
        chat,
        Some(json!("Enabled")),
        "the checked read's values posted"
    );
}

fn pending_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ost-pending-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("pending.json")
}

fn pending(join_url: &str, account: &str) -> PendingOptions {
    PendingOptions {
        join_url: join_url.into(),
        subject: "Plan".into(),
        picks: json!({"AutoAdmittedUsers": "OrganizerOnly"})
            .as_object()
            .unwrap()
            .clone(),
        account: account.into(),
        seen: Default::default(),
        expires: NOW + KEEP_PICKS_MS,
        answered: false,
    }
}

/// The run's hold from `pending_add` (never another run's here).
fn held(c: Claimed) -> MeetingClaim {
    match c {
        Claimed::Mine(c) => c,
        Claimed::Busy => panic!("held by another run"),
    }
}

const NOW: i64 = 1_798_000_000_000;

// TASK-1091: picks kept until answered, one entry per meeting (its link
// in either spelling), each account's own.
#[test]
fn pending_picks_are_kept_per_meeting_and_account() {
    let file = pending_file("keep");
    drop(held(
        pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap(),
    ));
    // The same meeting's link spelled another way: still one entry.
    let other_spelling = join_link().replace("%3a", "%3A");
    drop(held(
        pending_add(&file, &pending(&other_spelling, "8:orgid:me")).unwrap(),
    ));
    drop(held(
        pending_add(&file, &pending(TWO, "8:orgid:other")).unwrap(),
    ));
    assert!(pending_for(&file, &join_link(), NOW).is_some());
    let Leftovers {
        to_set: mine,
        held_elsewhere: busy,
    } = pending_claim(&file, "8:orgid:me", NOW);
    assert_eq!((mine.len(), busy.len()), (1, 0));
    drop(mine);
    assert_eq!(pending_claim(&file, "8:orgid:other", NOW).to_set.len(), 1);
    pending_remove(&file, &other_spelling).unwrap();
    assert!(pending_for(&file, &join_link(), NOW).is_none());
    pending_remove(&file, TWO).unwrap();
    assert!(!file.exists(), "no file once nothing waits");
    // The meetings' locks never name their link.
    for e in std::fs::read_dir(file.parent().unwrap()).unwrap().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        assert!(!n.contains("meeting_") && !n.contains("19%3"), "{n}");
    }
    // A file that isn't ours to read: nothing waits.
    std::fs::write(&file, b"not json").unwrap();
    assert!(pending_claim(&file, "8:orgid:me", NOW).to_set.is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

const TWO: &str =
    "https://teams.microsoft.com/l/meetup-join/19%3ameeting_TWO%40thread.v2/0?context=%7b%7d";

// TASK-1091: OST closed right after Send and started again 5 s later: the
// run that made the meeting is gone, so its picks are set at once.
#[test]
fn a_quick_restart_sets_the_picks_at_once() {
    let file = pending_file("quick");
    let first_run = held(pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap());
    // (Closed: the system lets its hold go.)
    drop(first_run);
    let Leftovers {
        to_set: mine,
        held_elsewhere: busy,
    } = pending_claim(&file, "8:orgid:me", NOW + 5_000);
    assert_eq!(mine.len(), 1, "set at once");
    assert!(busy.is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: two runs of the same account: picks the live one is setting
// are left to it, and taken once it goes without an answer; answered,
// there's nothing left to take.
#[test]
fn picks_a_live_run_holds_are_left_until_it_goes() {
    let file = pending_file("live");
    let first_run = held(pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap());
    let Leftovers {
        to_set: mine,
        held_elsewhere: busy,
    } = pending_claim(&file, "8:orgid:me", NOW + 5_000);
    assert!(mine.is_empty(), "not taken from a live run");
    assert_eq!(busy.len(), 1);
    // Looked at again once it lets go (it dies here, without answering).
    let (f, url) = (file.clone(), join_link());
    let waiter = std::thread::spawn(move || {
        let claim = wait_for_meeting(&f, &url);
        (pending_for(&f, &url, NOW + 6_000), claim)
    });
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(!waiter.is_finished(), "waits while the live run holds them");
    drop(first_run);
    let (left, _claim) = waiter.join().unwrap();
    assert_eq!(
        left.map(|p| p.join_url),
        Some(join_link()),
        "taken: never answered"
    );
    drop(_claim);
    // A live run that answers: the waiter finds nothing to set.
    let first_run = held(pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap());
    let (f, url) = (file.clone(), join_link());
    let waiter = std::thread::spawn(move || {
        let _claim = wait_for_meeting(&f, &url);
        pending_for(&f, &url, NOW + 6_000)
    });
    pending_remove(&file, &join_link()).unwrap();
    drop(first_run);
    assert!(waiter.join().unwrap().is_none());
    // A Try again while another run holds the meeting keeps nothing.
    let other = held(pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap());
    assert!(matches!(
        pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap(),
        Claimed::Busy
    ));
    drop(other);
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: a start reads the list, then claims each entry: a live run
// that answers and lets go in between leaves nothing to set (never set a
// second time, over what was changed since); one kept again meanwhile (a
// Try again with other picks) is set as it is now.
#[test]
fn picks_answered_between_the_read_and_the_claim_are_not_set_again() {
    let file = pending_file("between");
    let owner = held(pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap());
    let got = pending_claim_apart(&file, "8:orgid:me", NOW, || {
        // (The live run answers, then lets go.)
        pending_remove(&file, &join_link()).unwrap();
        drop(owner);
    });
    assert!(got.to_set.is_empty(), "answered: nothing to set again");
    assert!(got.held_elsewhere.is_empty());
    // Kept again with other picks in between: those are set.
    drop(held(
        pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap(),
    ));
    let got = pending_claim_apart(&file, "8:orgid:me", NOW, || {
        let mut again = pending(&join_link(), "8:orgid:me");
        again.picks = json!({"AutoRecordAndTranscribeMode": "AutoRecordingAndTranscription"})
            .as_object()
            .unwrap()
            .clone();
        drop(held(pending_add(&file, &again).unwrap()));
    });
    assert_eq!(got.to_set.len(), 1);
    assert_eq!(
        Value::Object(got.to_set[0].0.picks.clone()),
        json!({"AutoRecordAndTranscribeMode": "AutoRecordingAndTranscription"})
    );
    drop(got);
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: two meetings made at the same time in one run each have their
// own hold.
#[test]
fn two_meetings_at_once_dont_block_each_other() {
    let file = pending_file("two");
    let a = held(pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap());
    let b = pending_add(&file, &pending(TWO, "8:orgid:me")).unwrap();
    assert!(
        matches!(b, Claimed::Mine(_)),
        "the second isn't held by the first"
    );
    drop((a, b));
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: picks left by a closed run are looked at once per account and
// run: a second account signed in later in the same run gets its own look.
#[test]
fn each_account_in_a_run_looks_once() {
    let asked = std::sync::Mutex::new(std::collections::HashSet::new());
    assert!(first_ask(&asked, "8:orgid:a"));
    assert!(!first_ask(&asked, "8:orgid:a"));
    assert!(first_ask(&asked, "8:orgid:b"), "the second account's own");
    // No account known yet (asked before the sign-in named it): no look,
    // and nothing marked, so the account's own ask still looks.
    assert!(!first_ask(&asked, ""));
    assert!(!first_ask(&asked, ""));
    assert!(first_ask(&asked, "8:orgid:c"));
}

// TASK-1091: picks are kept until their meeting's end, at most a day: a
// start after that sets nothing and lets them go.
#[test]
fn picks_past_their_time_are_never_set() {
    let file = pending_file("expiry");
    let mut p = pending(&join_link(), "8:orgid:me");
    p.expires = NOW + 3600 * 1000;
    drop(held(pending_add(&file, &p).unwrap()));
    let after = NOW + 3600 * 1000 + 1;
    assert!(pending_for(&file, &join_link(), after).is_none());
    assert!(pending_claim(&file, "8:orgid:me", after).to_set.is_empty());
    assert!(!file.exists(), "dropped, not kept");
    // An entry with no time at all is past.
    let mut old = pending(&join_link(), "8:orgid:me");
    old.expires = 0;
    drop(held(pending_add(&file, &old).unwrap()));
    assert!(pending_claim(&file, "8:orgid:me", NOW).to_set.is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[test]
fn options_read_while_being_set_show_the_picks() {
    let p = pending(&join_link(), "8:orgid:me");
    let listed = listed()["options"].as_array().unwrap().clone();
    let (shown, being) = with_picks(&listed, &p);
    assert_eq!(being, ["AutoAdmittedUsers"]);
    let lobby = shown
        .iter()
        .find(|o| o["name"] == "AutoAdmittedUsers")
        .unwrap();
    assert_eq!(lobby["currentValue"], "OrganizerOnly");
    // Everything else as read.
    assert_eq!(shown.len(), listed.len());
    assert_eq!(
        shown.iter().find(|o| o["name"] == "AllowMeetingChat"),
        listed.iter().find(|o| o["name"] == "AllowMeetingChat")
    );
    // Already the pick: nothing to say.
    let (_, being) = with_picks(&shown, &p);
    assert!(being.is_empty());
}

// TASK-1091: OST closed between the meeting's create and its options' set:
// the picks stay kept, and the next start's settle sets them and lets
// them go. Nothing is lost silently.
#[tokio::test]
async fn picks_left_by_a_closed_run_are_answered_at_the_next_start() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("GET", &options_url(), 200, listed());
    server.json(
        "POST",
        &options_url(),
        200,
        json!({"success": true, "options": [{"name": "AutoAdmittedUsers", "currentValue": "OrganizerOnly", "success": true}]}),
    );
    let file = pending_file("resume");
    // The meeting was made and its picks kept; then OST was closed before
    // the set (no settle, nothing sent).
    drop(held(
        pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap(),
    ));
    assert!(posts(&server).is_empty());
    // The next start. (Never checked: nothing posted, said as not set
    // with Try again, kept with the values read now.)
    let left = pending_claim(&file, "8:orgid:me", NOW).to_set;
    assert_eq!(left.len(), 1);
    let v = settle_resumed(&client, &left[0].0, Some(&file)).await;
    drop(left);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    assert_eq!(v["joinUrl"], join_link());
    assert_eq!(v["subject"], "Plan");
    assert!(posts(&server).is_empty(), "posted with nothing checked");
    let kept = pending_for(&file, &join_link(), NOW).expect("kept for Try again");
    assert!(kept.answered);
    assert_eq!(kept.seen["AutoAdmittedUsers"], "Everyone");
    // Try again (the person's confirmation): set, over the values read.
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]), "{v}");
    assert_eq!(posts(&server).len(), 1);
    assert!(
        pending_for(&file, &join_link(), NOW).is_none(),
        "answered: not kept"
    );

    // A set that fails is answered too (the notice says it, with Try
    // again): kept for that Try again only, never set at a later start.
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let claim = held(pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap());
    let v = settle(&client, &pending(&join_link(), "8:orgid:me"), Some(&file)).await;
    drop(claim);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]));
    assert_eq!(v["picks"], json!({"AutoAdmittedUsers": "OrganizerOnly"}));
    let kept = pending_for(&file, &join_link(), NOW).expect("kept for Try again");
    assert!(kept.answered);
    assert_eq!(
        kept.seen["AutoAdmittedUsers"], "Everyone",
        "with what was read"
    );
    // A later start says it again, posting nothing.
    let left = pending_claim(&file, "8:orgid:me", NOW).to_set;
    assert_eq!(left.len(), 1);
    let v = settle_resumed(&client, &left[0].0, Some(&file)).await;
    drop(left);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    assert!(v["changed"] != true, "{v}");
    assert_eq!(posts(&server).len(), 2, "posted at a start");
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

/// A meeting's options as the service keeps them: a read gives what's
/// there (the first `slow` reads answered 600 ms late, as a read the
/// background save made and posts after), a post sets what it carries.
fn kept_options(server: &MockServer, slow: usize) -> std::sync::Arc<std::sync::Mutex<Value>> {
    let state = std::sync::Arc::new(std::sync::Mutex::new(json!({
        "AutoAdmittedUsers": "Everyone",
        "AllowMeetingChat": "Enabled",
    })));
    let reads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let s = state.clone();
    server.on("GET", &options_url(), move |_| {
        let now = s.lock().unwrap().clone();
        if reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) < slow {
            std::thread::sleep(std::time::Duration::from_millis(600));
        }
        Reply::json(
            200,
            json!({"options": [
                {"name": "AutoAdmittedUsers", "type": "List", "currentValue": now["AutoAdmittedUsers"]},
                {"name": "AllowMeetingChat", "type": "List", "currentValue": now["AllowMeetingChat"]},
            ]}),
        )
    });
    let s = state.clone();
    server.on("POST", &options_url(), move |r| {
        let body = r.json();
        let mut now = s.lock().unwrap();
        for o in body["options"].as_array().into_iter().flatten() {
            now[o["name"].as_str().unwrap_or_default()] = o["currentValue"].clone();
        }
        // (The reply lists the options as saved, as the service's does.)
        Reply::json(200, json!({"success": true, "options": body["options"]}))
    });
    state
}

async fn apply(
    client: &TeamsClient,
    file: &std::path::Path,
    name: &'static str,
    value: &'static str,
) -> Result<MeetingOptions> {
    let key = link_key(&join_link());
    saving(Some(file), &key, SAVE_WAIT, async {
        set(client, TENANT, ME_OID, THREAD, "0", &[(name, json!(value))]).await
    })
    .await
}

// TASK-1091 (review of #954): Apply next to the background save of a new
// meeting's picks. The save reads, then posts every option; an Apply of
// another option in between, unheld, read the old lobby and wrote it back
// over the pick, both saying they saved. Held, the Apply waits for the
// save, then reads what it set: the lobby as picked AND the other option.
#[tokio::test]
async fn an_apply_waits_for_the_background_save_of_its_meeting() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let state = kept_options(&server, 1);
    let file = pending_file("apply-waits");
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(&file, &p).unwrap());
    let save = async {
        let v = settle(&client, &p, Some(&file)).await;
        drop(claim);
        v
    };
    let chat = async {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        apply(&client, &file, "AllowMeetingChat", "Disabled").await
    };
    let (v, a) = tokio::join!(save, chat);
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]), "{v}");
    assert!(a.is_ok(), "{a:?}");
    let now = state.lock().unwrap().clone();
    assert_eq!(now["AutoAdmittedUsers"], "OrganizerOnly", "the pick stays");
    assert_eq!(
        now["AllowMeetingChat"], "Disabled",
        "and the Apply's option is set"
    );
    // (The call's own link names the same meeting, so its Apply holds it too.)
    let l = crate::calling::outgoing::MeetingLink::parse(&join_link()).unwrap();
    assert_eq!(meeting_key(&l), link_key(&join_link()));
}

// Two Applies of one meeting at once (the event's dialog and the call's):
// neither writes the other's option back.
#[tokio::test]
async fn two_applies_of_one_meeting_keep_both() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let state = kept_options(&server, 1);
    let file = pending_file("two-applies");
    let lobby = apply(&client, &file, "AutoAdmittedUsers", "OrganizerOnly");
    let chat = async {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        apply(&client, &file, "AllowMeetingChat", "Disabled").await
    };
    let (a, b) = tokio::join!(lobby, chat);
    assert!(a.is_ok() && b.is_ok(), "{a:?} {b:?}");
    let now = state.lock().unwrap().clone();
    assert_eq!(now["AutoAdmittedUsers"], "OrganizerOnly");
    assert_eq!(now["AllowMeetingChat"], "Disabled");
}

// A save that waits longer than its limit posts nothing and says so.
#[tokio::test]
async fn a_save_that_waits_too_long_posts_nothing() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let state = kept_options(&server, 0);
    let file = pending_file("waits-too-long");
    let p = pending(&join_link(), "8:orgid:me");
    let _claim = held(pending_add(&file, &p).unwrap());
    let key = link_key(&join_link());
    let e = saving(
        Some(&file),
        &key,
        std::time::Duration::from_millis(300),
        async {
            set(
                &client,
                TENANT,
                ME_OID,
                THREAD,
                "0",
                &[("AllowMeetingChat", json!("Disabled"))],
            )
            .await
        },
    )
    .await
    .unwrap_err();
    assert!(format!("{e:#}").contains("still being saved"), "{e:#}");
    assert!(
        server.requests_to(&options_url()).is_empty(),
        "nothing read or posted"
    );
    assert_eq!(state.lock().unwrap()["AllowMeetingChat"], "Enabled");
}

// TASK-1091: a run that ends between its read and its post's answer. The
// values it read are kept with the picks before it posts, so the next start
// checks them: a change made in Teams meanwhile isn't posted over, and a post
// that went through isn't sent again.

/// Holds a post's answer back until the test is done with it. The post's
/// handler says when it has the post (and has applied it, if it lands);
/// dropping the gate lets the answer go, so a failed test doesn't leave the
/// mock's thread waiting.
#[derive(Default)]
struct Gate {
    state: std::sync::Mutex<(bool, bool)>, // (post arrived, answer may go)
    moved: std::sync::Condvar,
}

impl Gate {
    fn arrived(&self) -> bool {
        self.state.lock().unwrap().0
    }

    fn hold(&self) {
        let mut st = self.state.lock().unwrap();
        st.0 = true;
        self.moved.notify_all();
        while !st.1 {
            st = self.moved.wait(st).unwrap();
        }
    }
}

struct GateOpener(std::sync::Arc<Gate>);

impl Drop for GateOpener {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().1 = true;
        self.0.moved.notify_all();
    }
}

/// A meeting's options whose post answers only once the returned opener is
/// dropped; `lands`: whether the post took effect.
fn post_hangs(
    server: &MockServer,
    lands: bool,
) -> (std::sync::Arc<std::sync::Mutex<Value>>, GateOpener) {
    let state = std::sync::Arc::new(std::sync::Mutex::new(json!({
        "AutoAdmittedUsers": "Everyone",
        "AllowMeetingChat": "Enabled",
    })));
    let gate = std::sync::Arc::new(Gate::default());
    let s = state.clone();
    server.on("GET", &options_url(), move |_| {
        let now = s.lock().unwrap().clone();
        Reply::json(
            200,
            json!({"options": [
                {"name": "AutoAdmittedUsers", "type": "List", "currentValue": now["AutoAdmittedUsers"]},
                {"name": "AllowMeetingChat", "type": "List", "currentValue": now["AllowMeetingChat"]},
            ]}),
        )
    });
    let s = state.clone();
    let g = gate.clone();
    server.on("POST", &options_url(), move |r| {
        let body = r.json();
        if lands {
            let mut now = s.lock().unwrap();
            for o in body["options"].as_array().into_iter().flatten() {
                now[o["name"].as_str().unwrap_or_default()] = o["currentValue"].clone();
            }
        }
        g.hold();
        Reply::json(200, json!({"success": true, "options": body["options"]}))
    });
    (state, GateOpener(gate))
}

/// The run's settle, cut off once its post is with the service and before
/// that answers (OST closed then).
async fn ended_mid_post(
    server: &MockServer,
    client: &TeamsClient,
    file: &std::path::Path,
    gate: &GateOpener,
) -> PendingOptions {
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(file, &p).unwrap());
    let posted = async {
        while !gate.0.arrived() {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    };
    tokio::select! {
        v = settle(client, &p, Some(file)) => panic!("the post answered while held: {v}"),
        () = posted => {}
        () = tokio::time::sleep(std::time::Duration::from_secs(30)) => {
            panic!("the post never reached the service within 30 s")
        }
    }
    assert_eq!(posts(server).len(), 1);
    drop(claim);
    let kept = pending_for(file, &join_link(), NOW).expect("the picks are still kept");
    assert_eq!(kept.seen["AutoAdmittedUsers"], "Everyone", "{kept:?}");
    kept
}

#[tokio::test]
async fn a_start_after_a_run_ended_mid_post_leaves_a_change_made_in_teams() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let (state, gate) = post_hangs(&server, false);
    let file = pending_file("ended-mid-post");
    let kept = ended_mid_post(&server, &client, &file, &gate).await;
    // Meanwhile someone sets the lobby in Teams.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("EveryoneInCompany");
    let before = posts(&server).len();
    let v = settle(&client, &kept, Some(&file)).await;
    assert_eq!(v["changed"], true, "{v}");
    assert_eq!(posts(&server).len(), before, "posted over the change");
    assert_eq!(
        state.lock().unwrap()["AutoAdmittedUsers"],
        "EveryoneInCompany"
    );
    assert!(pending_for(&file, &join_link(), NOW).is_none());
    drop(gate); // the first run's post answers now, to nobody
}

#[tokio::test]
async fn a_start_after_a_post_that_went_through_posts_nothing_again() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let (state, gate) = post_hangs(&server, true);
    let file = pending_file("post-went-through");
    let kept = ended_mid_post(&server, &client, &file, &gate).await;
    assert_eq!(state.lock().unwrap()["AutoAdmittedUsers"], "OrganizerOnly");
    let before = posts(&server).len();
    let v = settle(&client, &kept, Some(&file)).await;
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]), "{v}");
    assert_eq!(v["changed"], false, "{v}");
    assert_eq!(posts(&server).len(), before, "posted a second time");
    assert!(
        pending_for(&file, &join_link(), NOW).is_none(),
        "the picks are done"
    );
    drop(gate); // the first run's post answers now, to nobody
}

// An Apply the service answers with success but refuses one option of: the
// answer names that one as not confirmed, the other as set.
#[tokio::test]
async fn an_apply_names_the_option_the_service_refused() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.on("GET", &options_url(), |_| {
        Reply::json(
            200,
            json!({"options": [
                {"name": "AutoAdmittedUsers", "type": "List", "currentValue": "Everyone"},
                {"name": "AllowMeetingChat", "type": "List", "currentValue": "Enabled"},
            ]}),
        )
    });
    server.on("POST", &options_url(), |_| {
        Reply::json(
            200,
            json!({"success": true, "options": [
                {"name": "AutoAdmittedUsers", "type": "List", "currentValue": "OrganizerOnly"},
                {"name": "AllowMeetingChat", "type": "List", "currentValue": "Enabled", "success": false},
            ]}),
        )
    });
    let changes = [
        ("AutoAdmittedUsers", json!("OrganizerOnly")),
        ("AllowMeetingChat", json!("Disabled")),
    ];
    let (saved, not) = set_confirmed(&client, TENANT, ME_OID, THREAD, "0", &changes)
        .await
        .unwrap();
    assert_eq!(not, ["AllowMeetingChat"]);
    assert_eq!(saved.options.len(), 2);
}

// TASK-1132: the values an answer confirms, written another way than they
// were sent: people by who they are, a slider's number, flags in any order.
#[test]
fn an_answer_confirms_a_value_however_it_is_written() {
    let person = |id: &str| json!({"mri": format!("8:orgid:{id}"), "upn": "p@example.com", "objectId": id, "displayName": "P"});
    let options = [
        json!({"name": "CoOrganizers", "type": "PeopleSelection", "selectedPeople": [person("B"), person("a")]}),
        json!({"name": "WatermarkForScreenSharingOpacity", "type": "Range", "currentValue": "30"}),
        json!({"name": "AttendeeRestrictions", "type": "List", "currentValue": "DisableVideo, DisableAudio"}),
    ];
    let sent = |id: &str| json!({"mri": format!("8:orgid:{id}")});
    let changes = [
        ("CoOrganizers", json!([sent("a"), sent("b")])),
        ("WatermarkForScreenSharingOpacity", json!(30)),
        ("AttendeeRestrictions", json!("DisableAudio,DisableVideo")),
    ];
    assert!(unconfirmed(&changes, &options).is_empty());
    let changes = [
        ("CoOrganizers", json!([sent("a")])),
        ("WatermarkForScreenSharingOpacity", json!(40)),
        ("AttendeeRestrictions", json!("DisableAudio")),
    ];
    assert_eq!(unconfirmed(&changes, &options).len(), 3);
}

// TASK-1091 (third review of #954): an Apply next to a new meeting's picks
// kept for a later start. The first reads gave 404, so the picks were kept
// with nothing seen; then the person applied another value in the
// meeting's dialog. Unchanged, the next start posted the old pick over it
// without a look.

/// The run's settle while the service doesn't know the meeting yet (both
/// reads 404): the picks kept, nothing seen. Then the meeting is known, as
/// [`kept_options`] keeps it.
async fn kept_after_404(
    server: &MockServer,
    client: &TeamsClient,
    file: &std::path::Path,
) -> std::sync::Arc<std::sync::Mutex<Value>> {
    server.on("GET", &options_url(), |_| Reply::text(404, "not yet"));
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(file, &p).unwrap());
    let v = settle(client, &p, Some(file)).await;
    drop(claim);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    let kept = pending_for(file, &join_link(), NOW).expect("kept for a later start");
    assert!(kept.seen.is_empty(), "{kept:?}");
    kept_options(server, 0)
}

/// An Apply in the meeting's dialog (or the call's), as the backend runs it.
async fn apply_kept(
    client: &TeamsClient,
    file: &std::path::Path,
    name: &'static str,
    value: &'static str,
) -> Result<(MeetingOptions, Vec<String>)> {
    let changes = [(name, json!(value))];
    applying(
        Some(file),
        &link_key(&join_link()),
        &changes,
        set_confirmed(client, TENANT, ME_OID, THREAD, "0", &changes),
    )
    .await
}

/// The next start, as the backend's: whatever is still kept for the
/// account, through [`settle_resumed`].
async fn next_start(client: &TeamsClient, file: &std::path::Path) -> Vec<Value> {
    let left = pending_claim(file, "8:orgid:me", NOW).to_set;
    let mut answers = Vec::new();
    for (p, claim) in left {
        answers.push(settle_resumed(client, &p, Some(file)).await);
        drop(claim);
    }
    answers
}

#[tokio::test]
async fn an_apply_after_the_first_reads_failed_ends_the_pick_it_wrote() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("apply-ends-pick");
    let state = kept_after_404(&server, &client, &file).await;
    let (_, refused) = apply_kept(&client, &file, "AutoAdmittedUsers", "EveryoneInCompany")
        .await
        .unwrap();
    assert!(refused.is_empty(), "{refused:?}");
    assert!(
        pending_for(&file, &join_link(), NOW).is_none(),
        "the Apply wrote the only pick: nothing left to set"
    );
    let posted = posts(&server).len();
    let answers = next_start(&client, &file).await;
    assert!(answers.is_empty(), "{answers:?}");
    assert_eq!(posts(&server).len(), posted, "the start posted again");
    assert_eq!(
        state.lock().unwrap()["AutoAdmittedUsers"],
        "EveryoneInCompany",
        "the Apply's value stays"
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[tokio::test]
async fn an_apply_of_another_option_leaves_the_pick_asked_for_at_the_next_start() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("apply-other-set");
    let state = kept_after_404(&server, &client, &file).await;
    apply_kept(&client, &file, "AllowMeetingChat", "Disabled")
        .await
        .unwrap();
    let kept = pending_for(&file, &join_link(), NOW).expect("the lobby's pick stays");
    assert_eq!(kept.picks["AutoAdmittedUsers"], "OrganizerOnly");
    assert_eq!(
        kept.seen,
        *json!({"AutoAdmittedUsers": "Everyone"})
            .as_object()
            .unwrap()
    );
    // The start says it again (answered: nothing posted), with Try again.
    let posted = posts(&server).len();
    let answers = next_start(&client, &file).await;
    assert_eq!(answers.len(), 1);
    assert_eq!(
        answers[0]["failed"],
        json!(["AutoAdmittedUsers"]),
        "{}",
        answers[0]
    );
    assert_eq!(posts(&server).len(), posted, "posted at a start");
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]), "{v}");
    let now = state.lock().unwrap().clone();
    assert_eq!(now["AutoAdmittedUsers"], "OrganizerOnly", "the pick is set");
    assert_eq!(
        now["AllowMeetingChat"], "Disabled",
        "over the Apply's option, kept"
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[tokio::test]
async fn an_apply_of_another_option_leaves_the_pick_compared_with_the_meeting_now() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("apply-other-changed");
    let state = kept_after_404(&server, &client, &file).await;
    apply_kept(&client, &file, "AllowMeetingChat", "Disabled")
        .await
        .unwrap();
    // Then someone sets the lobby in Teams.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("EveryoneInCompany");
    let posted = posts(&server).len();
    let answers = next_start(&client, &file).await;
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0]["changed"], true, "{}", answers[0]);
    assert_eq!(posts(&server).len(), posted, "posted over the change");
    assert_eq!(
        state.lock().unwrap()["AutoAdmittedUsers"],
        "EveryoneInCompany"
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[tokio::test]
async fn an_apply_the_service_refused_keeps_the_pick() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("apply-refused");
    kept_after_404(&server, &client, &file).await;
    // (The service says success and refuses the lobby: it stays as it was.)
    server.on("POST", &options_url(), |r| {
        let options: Vec<Value> = r.json()["options"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|o| match o["name"].as_str() {
                Some("AutoAdmittedUsers") => json!({"name": "AutoAdmittedUsers", "currentValue": "Everyone", "success": false}),
                _ => o.clone(),
            })
            .collect();
        Reply::json(200, json!({"success": true, "options": options}))
    });
    let (_, refused) = apply_kept(&client, &file, "AutoAdmittedUsers", "EveryoneInCompany")
        .await
        .unwrap();
    assert_eq!(refused, ["AutoAdmittedUsers"]);
    let kept = pending_for(&file, &join_link(), NOW).expect("refused: the pick stays");
    assert_eq!(kept.picks["AutoAdmittedUsers"], "OrganizerOnly");
    assert_eq!(
        kept.seen["AutoAdmittedUsers"], "Everyone",
        "compared with the meeting now"
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// A change made in Teams itself, no Apply in OST: OST can't know it, the
// picks stay kept as they were (nothing seen, as before this review).
#[tokio::test]
async fn a_change_made_in_teams_alone_leaves_the_pick_kept() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("teams-alone");
    let state = kept_after_404(&server, &client, &file).await;
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("EveryoneInCompany");
    let kept = pending_for(&file, &join_link(), NOW).expect("kept");
    assert_eq!(kept.picks["AutoAdmittedUsers"], "OrganizerOnly");
    assert!(kept.seen.is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// A seen that doesn't name a pick (none read for it) never counts as
// unchanged: nothing is posted over the meeting's value then.
#[tokio::test]
async fn a_pick_with_no_value_seen_is_not_posted_over() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let state = kept_options(&server, 0);
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("EveryoneInCompany");
    let p = PendingOptions {
        seen: json!({"AllowMeetingChat": "Enabled"})
            .as_object()
            .unwrap()
            .clone(),
        ..pending(&join_link(), "8:orgid:me")
    };
    let v = settle(&client, &p, None).await;
    assert_eq!(v["changed"], true, "{v}");
    assert!(
        posts(&server).is_empty(),
        "posted over a value nobody checked"
    );
    assert_eq!(
        state.lock().unwrap()["AutoAdmittedUsers"],
        "EveryoneInCompany"
    );
}

// TASK-1091 (fourth review of #954): the notice's Try again holds no
// picks; it sets what is still kept for its meeting at that moment. An
// Apply that set the picks since leaves nothing for it to post.

/// Picks for the lobby and the chat, kept after a first try whose reads
/// gave 404, then the meeting known (as [`kept_options`] keeps it).
async fn two_picks_kept_after_404(
    server: &MockServer,
    client: &TeamsClient,
    file: &std::path::Path,
) -> std::sync::Arc<std::sync::Mutex<Value>> {
    server.on("GET", &options_url(), |_| Reply::text(404, "not yet"));
    let p = PendingOptions {
        picks: json!({"AutoAdmittedUsers": "OrganizerOnly", "AllowMeetingChat": "Disabled"})
            .as_object()
            .unwrap()
            .clone(),
        ..pending(&join_link(), "8:orgid:me")
    };
    let claim = held(pending_add(file, &p).unwrap());
    let v = settle(client, &p, Some(file)).await;
    drop(claim);
    // (Not known yet: failed, kept with nothing seen; the answer doesn't
    // carry not_found_yet.)
    assert!(v["gone"] != true && v["changed"] != true, "{v}");
    assert!(
        pending_for(file, &join_link(), NOW).is_some_and(|k| k.seen.is_empty()),
        "{v}"
    );
    kept_options(server, 0)
}

#[tokio::test]
async fn a_try_again_after_an_apply_of_the_pick_posts_nothing() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("retry-after-apply");
    let state = kept_after_404(&server, &client, &file).await;
    apply_kept(&client, &file, "AutoAdmittedUsers", "EveryoneInCompany")
        .await
        .unwrap();
    let posted = posts(&server).len();
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["nothingLeft"], true, "{v}");
    assert_eq!(v["retry"], true);
    assert_eq!(posts(&server).len(), posted, "posted over the Apply");
    assert_eq!(
        state.lock().unwrap()["AutoAdmittedUsers"],
        "EveryoneInCompany"
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[tokio::test]
async fn a_try_again_after_an_apply_of_another_option_sets_only_the_rest() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("retry-rest");
    let state = two_picks_kept_after_404(&server, &client, &file).await;
    // The person turns the chat on again in the dialog.
    apply_kept(&client, &file, "AllowMeetingChat", "Enabled")
        .await
        .unwrap();
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]), "{v}");
    assert_eq!(v["picks"], json!({"AutoAdmittedUsers": "OrganizerOnly"}));
    let now = state.lock().unwrap().clone();
    assert_eq!(
        now["AutoAdmittedUsers"], "OrganizerOnly",
        "the pick left is set"
    );
    assert_eq!(
        now["AllowMeetingChat"], "Enabled",
        "the Apply's value stays"
    );
    assert!(pending_for(&file, &join_link(), NOW).is_none());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// A set that failed is kept for its Try again: an Apply of that option
// ends it, and the Try again then finds nothing left; another account's Try
// again (a second account in the same run) finds nothing of its own.
#[tokio::test]
async fn a_failed_pick_set_since_by_an_apply_leaves_nothing_for_try_again() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    kept_options(&server, 0);
    let file = pending_file("retry-failed-applied");
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(&file, &p).unwrap());
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let v = settle(&client, &p, Some(&file)).await;
    drop(claim);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    let other = try_again(&client, &file, &join_link(), "8:orgid:someone-else", NOW)
        .await
        .unwrap();
    assert_eq!(other["nothingLeft"], true, "another account's: {other}");
    assert!(
        pending_for(&file, &join_link(), NOW).is_some(),
        "still kept for its own"
    );
    // The service is back; the person applies the lobby in the dialog.
    let s2 = kept_options(&server, 0);
    apply_kept(&client, &file, "AutoAdmittedUsers", "EveryoneInCompany")
        .await
        .unwrap();
    let posted = posts(&server).len();
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["nothingLeft"], true, "{v}");
    assert_eq!(posts(&server).len(), posted);
    assert_eq!(s2.lock().unwrap()["AutoAdmittedUsers"], "EveryoneInCompany");
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091 (Codex security review of #954, 05:18): picks never checked
// (both first reads 404) left for a later start. Meanwhile the organizer
// tightened the lobby in Teams. Posted blindly at the start, the old pick
// opened the lobby again; now nothing is posted without a check: the
// meeting is read, the pick is said as not set with Try again.
#[tokio::test]
async fn a_never_checked_pick_is_not_posted_over_a_change_at_a_later_start() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("never-checked");
    server.on("GET", &options_url(), |_| Reply::text(404, "not yet"));
    let p = PendingOptions {
        picks: json!({"AutoAdmittedUsers": "EveryoneInCompany"})
            .as_object()
            .unwrap()
            .clone(),
        ..pending(&join_link(), "8:orgid:me")
    };
    let claim = held(pending_add(&file, &p).unwrap());
    let v = settle(&client, &p, Some(&file)).await;
    drop(claim);
    assert!(v["gone"] != true && v["changed"] != true, "{v}");
    assert!(
        pending_for(&file, &join_link(), NOW).is_some_and(|k| k.seen.is_empty()),
        "{v}"
    );
    let state = kept_options(&server, 0);
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("OrganizerOnly");
    let left = pending_claim(&file, "8:orgid:me", NOW).to_set;
    assert_eq!(left.len(), 1);
    let v = settle_resumed(&client, &left[0].0, Some(&file)).await;
    drop(left);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    assert!(
        posts(&server).is_empty(),
        "posted over the organizer's change"
    );
    assert_eq!(state.lock().unwrap()["AutoAdmittedUsers"], "OrganizerOnly");
    let kept = pending_for(&file, &join_link(), NOW).expect("kept for Try again");
    assert!(kept.answered);
    assert_eq!(
        kept.seen["AutoAdmittedUsers"], "OrganizerOnly",
        "checked against now"
    );
    // The next start says it again, still posting nothing.
    assert_eq!(
        next_start(&client, &file).await[0]["failed"],
        json!(["AutoAdmittedUsers"])
    );
    assert!(posts(&server).is_empty());
    // Changed once more before the Try again: changed since, nothing posted.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("InvitedUsers");
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["changed"], true, "{v}");
    assert!(posts(&server).is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[tokio::test]
async fn a_never_checked_pick_the_meeting_has_is_set_at_a_later_start() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let state = kept_options(&server, 0);
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("OrganizerOnly");
    let file = pending_file("never-checked-has");
    drop(held(
        pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap(),
    ));
    let left = pending_claim(&file, "8:orgid:me", NOW).to_set;
    let v = settle_resumed(&client, &left[0].0, Some(&file)).await;
    drop(left);
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]), "{v}");
    assert!(posts(&server).is_empty());
    assert!(pending_for(&file, &join_link(), NOW).is_none());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// A pick kept by an older OST (its file has no "answered" and no "seen"):
// read as never checked, asked for, never posted at the start.
#[tokio::test]
async fn a_pick_kept_by_an_older_version_is_asked_for_not_posted() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    kept_options(&server, 0);
    let file = pending_file("older-file");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        json!([{"joinUrl": join_link(), "subject": "Plan", "picks": {"AutoAdmittedUsers": "OrganizerOnly"},
                "account": "8:orgid:me", "expires": NOW + KEEP_PICKS_MS}])
        .to_string(),
    )
    .unwrap();
    let left = pending_claim(&file, "8:orgid:me", NOW).to_set;
    assert_eq!(left.len(), 1);
    assert!(!left[0].0.answered && left[0].0.seen.is_empty());
    let v = settle_resumed(&client, &left[0].0, Some(&file)).await;
    drop(left);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    assert!(posts(&server).is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091 (fourth review of #954, the rule for a start): an entry
// answered with a snapshot, its value changed in Teams since. Taken as the
// new baseline, a Try again would post over the change unheard of: it's
// said as changed and let go.
#[tokio::test]
async fn a_pick_changed_since_its_snapshot_is_said_changed_at_a_start() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let state = kept_options(&server, 0);
    let file = pending_file("start-changed");
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(&file, &p).unwrap());
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let v = settle(&client, &p, Some(&file)).await;
    drop(claim);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    assert_eq!(
        pending_for(&file, &join_link(), NOW).unwrap().seen["AutoAdmittedUsers"],
        "Everyone"
    );
    let posted = posts(&server).len();
    // Someone sets the lobby in Teams; then OST starts again.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("InvitedUsers");
    let answers = next_start(&client, &file).await;
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0]["changed"], true, "{}", answers[0]);
    assert_eq!(posts(&server).len(), posted, "posted over the change");
    assert!(pending_for(&file, &join_link(), NOW).is_none(), "let go");
    assert_eq!(state.lock().unwrap()["AutoAdmittedUsers"], "InvitedUsers");
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// After a 404 answer no run sets the pick any more: the dialog shows the
// meeting's own value, not the pick as being set.
#[tokio::test]
async fn after_a_404_the_dialog_shows_the_meetings_own_values() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("dialog-after-404");
    server.on("GET", &options_url(), |_| Reply::text(404, "not yet"));
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(&file, &p).unwrap());
    assert!(being_set(&file, &join_link(), NOW).is_some(), "being set");
    let v = settle(&client, &p, Some(&file)).await;
    drop(claim);
    assert!(v["gone"] != true && v["changed"] != true, "{v}");
    assert!(
        pending_for(&file, &join_link(), NOW).is_some_and(|k| k.seen.is_empty()),
        "{v}"
    );
    assert!(
        being_set(&file, &join_link(), NOW).is_none(),
        "laid over the meeting's values"
    );
    assert!(
        pending_for(&file, &join_link(), NOW).is_some(),
        "still kept"
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// A start whose read fails (not a 404): nothing posted, the entry kept as
// it was, and the next start says it again.
#[tokio::test]
async fn a_start_whose_read_fails_says_the_picks_again_at_the_next() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("start-read-fails");
    drop(held(
        pending_add(&file, &pending(&join_link(), "8:orgid:me")).unwrap(),
    ));
    server.on("GET", &options_url(), |_| Reply::text(500, "down"));
    let answers = next_start(&client, &file).await;
    assert_eq!(
        answers[0]["failed"],
        json!(["AutoAdmittedUsers"]),
        "{}",
        answers[0]
    );
    assert!(posts(&server).is_empty());
    let kept = pending_for(&file, &join_link(), NOW).expect("kept");
    assert!(kept.seen.is_empty() && kept.answered, "{kept:?}");
    // The next start: read, said again.
    kept_options(&server, 0);
    let answers = next_start(&client, &file).await;
    assert_eq!(answers.len(), 1, "said again");
    assert_eq!(
        answers[0]["failed"],
        json!(["AutoAdmittedUsers"]),
        "{}",
        answers[0]
    );
    assert!(posts(&server).is_empty());
    assert_eq!(
        pending_for(&file, &join_link(), NOW).unwrap().seen["AutoAdmittedUsers"],
        "Everyone"
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// The picks couldn't be kept at all (the file can't be written) and their
// set failed: the Try again finds nothing, and says only that.
#[tokio::test]
async fn a_try_again_with_nothing_kept_says_nothing_left() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    kept_options(&server, 0);
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let dir = pending_file("unwritable").parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("not-a-folder"), "").unwrap();
    let file = dir.join("not-a-folder").join("pending.json");
    let p = pending(&join_link(), "8:orgid:me");
    assert!(pending_add(&file, &p).is_err(), "written");
    let v = settle(&client, &p, Some(&file)).await;
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["nothingLeft"], true, "{v}");
    assert!(v.get("set").is_none() && v["changed"] != true, "{v}");
    assert_eq!(posts(&server).len(), 1, "only the first set");
    let _ = std::fs::remove_dir_all(&dir);
}

// TASK-1091 (fourth review of #954): a start whose read fails keeps the
// entry's snapshot. Wiped, a change made in Teams afterwards would be taken
// as the baseline (the next start) or posted over (Try again) unheard of.
async fn answered_with_snapshot(
    server: &MockServer,
    client: &TeamsClient,
    file: &std::path::Path,
) -> std::sync::Arc<std::sync::Mutex<Value>> {
    let state = kept_options(server, 0);
    let p = pending(&join_link(), "8:orgid:me");
    let claim = held(pending_add(file, &p).unwrap());
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let v = settle(client, &p, Some(file)).await;
    drop(claim);
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    let kept = pending_for(file, &join_link(), NOW).unwrap();
    assert!(kept.answered);
    assert_eq!(kept.seen["AutoAdmittedUsers"], "Everyone");
    state
}

#[tokio::test]
async fn a_start_whose_read_fails_keeps_the_snapshot() {
    for try_again_after in [false, true] {
        let server = MockServer::start();
        let client = server.sign_in();
        server.mint_tokens();
        let file = pending_file(&format!("start-keeps-snapshot-{try_again_after}"));
        let state = answered_with_snapshot(&server, &client, &file).await;
        let posted = posts(&server).len();
        // A start without the service.
        server.on("GET", &options_url(), |_| Reply::text(500, "down"));
        let answers = next_start(&client, &file).await;
        assert_eq!(
            answers[0]["failed"],
            json!(["AutoAdmittedUsers"]),
            "{}",
            answers[0]
        );
        assert_eq!(
            pending_for(&file, &join_link(), NOW).unwrap().seen["AutoAdmittedUsers"],
            "Everyone",
            "the snapshot kept"
        );
        // The service back; someone sets the lobby in Teams.
        let s2 = kept_options(&server, 0);
        s2.lock().unwrap()["AutoAdmittedUsers"] = json!("InvitedUsers");
        let v = if try_again_after {
            try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
                .await
                .unwrap()
        } else {
            next_start(&client, &file).await.remove(0)
        };
        assert_eq!(v["changed"], true, "try again: {try_again_after}: {v}");
        assert_eq!(posts(&server).len(), posted, "posted over the change");
        assert_eq!(s2.lock().unwrap()["AutoAdmittedUsers"], "InvitedUsers");
        drop(state);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }
}

// Read before (a snapshot), a 404 at a start means the meeting is gone:
// said so and let go, not "not set" at every start for a day.
#[tokio::test]
async fn a_404_at_a_start_after_a_read_is_gone() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("start-404-gone");
    answered_with_snapshot(&server, &client, &file).await;
    server.on("GET", &options_url(), |_| Reply::text(404, "gone"));
    let answers = next_start(&client, &file).await;
    assert_eq!(answers[0]["gone"], true, "{}", answers[0]);
    assert!(pending_for(&file, &join_link(), NOW).is_none(), "let go");
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

/// The meeting's options as `state` has them, read and posted as the
/// service does; each request first calls `seen` (the test's look at the
/// kept file at that moment).
fn options_seen_by(
    server: &MockServer,
    state: std::sync::Arc<std::sync::Mutex<Value>>,
    seen: std::sync::Arc<dyn Fn(&str) + Send + Sync>,
) {
    let (s, look) = (state.clone(), seen.clone());
    server.on("GET", &options_url(), move |_| {
        look("GET");
        let now = s.lock().unwrap().clone();
        Reply::json(
            200,
            json!({"options": [
                {"name": "AutoAdmittedUsers", "type": "List", "currentValue": now["AutoAdmittedUsers"]},
                {"name": "AllowMeetingChat", "type": "List", "currentValue": now["AllowMeetingChat"]},
            ]}),
        )
    });
    server.on("POST", &options_url(), move |r| {
        seen("POST");
        let body = r.json();
        let mut now = state.lock().unwrap();
        for o in body["options"].as_array().into_iter().flatten() {
            now[o["name"].as_str().unwrap_or_default()] = o["currentValue"].clone();
        }
        Reply::json(200, json!({"success": true, "options": body["options"]}))
    });
}

// Codex on #954: a Try again's picks are being set again while it runs:
// a dialog opened meanwhile lays them over as being set, and a start after
// OST ended mid-retry takes the entry as a run that died setting it. With
// the snapshot the retry took (its read, kept before its post) that start
// finishes it, compared with it; without one (OST ended before the read)
// it posts nothing and says the pick again, as the click that confirmed it
// is gone.
#[tokio::test]
async fn a_try_again_is_being_set_while_it_runs_and_a_start_after_it_died_finishes_it_only_from_a_snapshot()
 {
    use std::sync::{Arc, Mutex};
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("retry-being-set");
    let state = kept_after_404(&server, &client, &file).await;
    assert!(being_set(&file, &join_link(), NOW).is_none(), "answered");
    // What the kept file says at the retry's read and at its post, and a
    // copy of it then: OST ending there.
    let dir = file.parent().unwrap().to_path_buf();
    let looks: Arc<Mutex<Vec<(String, bool)>>> = Default::default();
    let watching = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let (f, l, w, d) = (file.clone(), looks.clone(), watching.clone(), dir.clone());
    options_seen_by(
        &server,
        state.clone(),
        Arc::new(move |what: &str| {
            if w.load(std::sync::atomic::Ordering::SeqCst) {
                let set = being_set(&f, &join_link(), NOW).is_some();
                l.lock().unwrap().push((what.to_string(), set));
                // (Once each: the first read, then the post; the read that
                // confirms the post comes after.)
                let to = d.join(format!("died-at-{what}.json"));
                if !to.exists() {
                    std::fs::copy(&f, to).unwrap();
                }
            }
        }),
    );
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    watching.store(false, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]), "{v}");
    assert_eq!(
        looks.lock().unwrap()[..2],
        [("GET".to_string(), true), ("POST".to_string(), true)],
        "the retry's picks weren't being set while it ran"
    );
    assert!(being_set(&file, &join_link(), NOW).is_none(), "set: let go");

    // OST ended at the retry's post (its snapshot kept): the next start
    // finishes it, compared with the snapshot.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("Everyone");
    let posted = posts(&server).len();
    let died = dir.join("died-at-POST.json");
    let answers = next_start(&client, &died).await;
    assert_eq!(answers.len(), 1);
    assert_eq!(
        answers[0]["set"],
        json!(["AutoAdmittedUsers"]),
        "{}",
        answers[0]
    );
    assert_eq!(
        posts(&server).len(),
        posted + 1,
        "a retry that died with its snapshot"
    );
    assert_eq!(state.lock().unwrap()["AutoAdmittedUsers"], "OrganizerOnly");

    // OST ended before the retry's read (no snapshot): said again, nothing
    // posted.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("Everyone");
    let posted = posts(&server).len();
    let died = dir.join("died-at-GET.json");
    let answers = next_start(&client, &died).await;
    assert_eq!(answers.len(), 1);
    assert_eq!(
        answers[0]["failed"],
        json!(["AutoAdmittedUsers"]),
        "{}",
        answers[0]
    );
    assert_eq!(posts(&server).len(), posted, "posted without a snapshot");
    assert!(
        pending_for(&died, &join_link(), NOW).is_some_and(|k| k.answered),
        "said again: kept, answered"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// A Try again that fails is answered again: kept with its failure, not
// laid over the dialog as being set.
#[tokio::test]
async fn a_try_again_that_fails_is_answered_again() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("retry-fails");
    let _state = kept_after_404(&server, &client, &file).await;
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let v = try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]), "{v}");
    let kept = pending_for(&file, &join_link(), NOW).expect("kept for another try");
    assert!(kept.answered, "{kept:?}");
    assert!(being_set(&file, &join_link(), NOW).is_none());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// A kept entry that still has its first attempt's snapshot, and OST ends in
// a Try again before its read: the next start compares with that snapshot.
// The options unchanged since: the picks are set (the person clicked Try
// again); changed since (someone set them in Teams): not written over.
#[tokio::test]
async fn a_try_again_that_died_before_its_read_is_compared_with_the_first_snapshot() {
    use std::sync::{Arc, Mutex};
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let file = pending_file("retry-first-snapshot");
    let dir = file.parent().unwrap().to_path_buf();
    let mut p = pending(&join_link(), "8:orgid:me");
    p.seen = json!({"AutoAdmittedUsers": "Everyone"})
        .as_object()
        .unwrap()
        .clone();
    p.answered = true;
    drop(held(pending_add(&file, &p).unwrap()));
    let state = Arc::new(Mutex::new(json!({
        "AutoAdmittedUsers": "Everyone",
        "AllowMeetingChat": "Enabled",
    })));
    let (f, d) = (file.clone(), dir.clone());
    let copied = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let c = copied.clone();
    options_seen_by(
        &server,
        state.clone(),
        Arc::new(move |what: &str| {
            if what == "GET" && !c.swap(true, std::sync::atomic::Ordering::SeqCst) {
                std::fs::copy(&f, d.join("died-at-GET-1.json")).unwrap();
                std::fs::copy(&f, d.join("died-at-GET-2.json")).unwrap();
            }
        }),
    );
    try_again(&client, &file, &join_link(), "8:orgid:me", NOW)
        .await
        .unwrap();
    let died = |n: u8| dir.join(format!("died-at-GET-{n}.json"));
    let kept = pending_for(&died(1), &join_link(), NOW).expect("kept");
    assert!(!kept.answered, "being set again at its read: {kept:?}");
    assert_eq!(kept.seen, p.seen, "the first attempt's snapshot");

    // Unchanged since that snapshot: set.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("Everyone");
    let posted = posts(&server).len();
    let answers = next_start(&client, &died(1)).await;
    assert_eq!(answers.len(), 1);
    assert_eq!(
        answers[0]["set"],
        json!(["AutoAdmittedUsers"]),
        "{}",
        answers[0]
    );
    assert_eq!(posts(&server).len(), posted + 1);
    assert_eq!(state.lock().unwrap()["AutoAdmittedUsers"], "OrganizerOnly");

    // Changed since (set in Teams meanwhile): not written over.
    state.lock().unwrap()["AutoAdmittedUsers"] = json!("EveryoneInCompany");
    let posted = posts(&server).len();
    let answers = next_start(&client, &died(2)).await;
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0]["changed"], true, "{}", answers[0]);
    assert_eq!(
        posts(&server).len(),
        posted,
        "posted over a change made since"
    );
    assert_eq!(
        state.lock().unwrap()["AutoAdmittedUsers"],
        "EveryoneInCompany"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
