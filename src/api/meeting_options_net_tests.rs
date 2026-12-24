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

// TASK-1091: the meeting deleted, or its Teams meeting removed, before its
// options are set (or tried again): "gone", nothing can be set.
#[tokio::test]
async fn a_new_meeting_gone_is_said_as_gone() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let lobby = ("AutoAdmittedUsers", json!("OrganizerOnly"));
    server.on("GET", &options_url(), |_| Reply::text(404, "no meeting"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert!(got.gone);
    assert_eq!(got.failed, ["AutoAdmittedUsers"]);
    assert!(posts(&server).is_empty());
    // Gone between the read and the save.
    server.json("GET", &options_url(), 200, listed());
    server.on("POST", &options_url(), |_| Reply::text(410, "gone"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert!(got.gone);
    // Any other refusal is not "gone": a Try again may still work.
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    let got = set_for_new_meeting(&client, &join_link(), std::slice::from_ref(&lobby)).await;
    assert!(!got.gone && got.failed == ["AutoAdmittedUsers"]);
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
        claimed: 0,
    }
}

const NOW: i64 = 1_798_000_000_000;

// TASK-1091: picks kept until answered, one entry per meeting (its link
// in either spelling), each account's own.
#[test]
fn pending_picks_are_kept_per_meeting_and_account() {
    let file = pending_file("keep");
    let a = pending(&join_link(), "8:orgid:me");
    pending_add(&file, &a, NOW).unwrap();
    // The same meeting's link spelled another way: still one entry.
    let other_spelling = join_link().replace("%3a", "%3A");
    pending_add(&file, &pending(&other_spelling, "8:orgid:me"), NOW).unwrap();
    let two =
        "https://teams.microsoft.com/l/meetup-join/19%3ameeting_TWO%40thread.v2/0?context=%7b%7d";
    pending_add(&file, &pending(two, "8:orgid:other"), NOW).unwrap();
    assert!(pending_for(&file, &join_link(), NOW).is_some());
    // (Claimed by the run that added them: not another's yet.)
    assert!(pending_claim(&file, "8:orgid:me", NOW + 1000).is_empty());
    let later = NOW + CLAIM_STALE_MS + 1;
    assert_eq!(pending_claim(&file, "8:orgid:me", later).len(), 1);
    assert_eq!(pending_claim(&file, "8:orgid:other", later).len(), 1);
    pending_remove(&file, &other_spelling).unwrap();
    assert!(pending_for(&file, &join_link(), NOW).is_none());
    pending_remove(&file, two).unwrap();
    assert!(!file.exists(), "no file once nothing waits");
    assert!(!file.with_extension("lock").exists(), "no lock left");
    // A file that isn't ours to read: nothing waits.
    std::fs::write(&file, b"not json").unwrap();
    assert!(pending_claim(&file, "8:orgid:me", later).is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: two runs of the same account at the next start: the first to
// claim the picks sets them, the other leaves them, unless the first died
// (its claim goes stale).
#[test]
fn only_one_run_takes_the_picks_left_over() {
    let file = pending_file("claim");
    pending_add(&file, &pending(&join_link(), "8:orgid:me"), NOW).unwrap();
    let t = NOW + CLAIM_STALE_MS + 1;
    let first = pending_claim(&file, "8:orgid:me", t);
    let second = pending_claim(&file, "8:orgid:me", t + 5);
    assert_eq!(first.len(), 1);
    assert!(second.is_empty(), "the second run leaves them to the first");
    // The first died before answering: taken again once its claim is stale.
    assert_eq!(
        pending_claim(&file, "8:orgid:me", t + CLAIM_STALE_MS + 1).len(),
        1
    );
    // A lock a dead run left behind doesn't block for good.
    std::fs::write(file.with_extension("lock"), b"").unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(file.with_extension("lock"))
        .unwrap()
        .set_modified(old)
        .unwrap();
    pending_remove(&file, &join_link()).unwrap();
    assert!(!file.exists());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: picks are kept until their meeting's end, at most a day: a
// start after that sets nothing and lets them go.
#[test]
fn picks_past_their_time_are_never_set() {
    let file = pending_file("expiry");
    let mut p = pending(&join_link(), "8:orgid:me");
    p.expires = NOW + 3600 * 1000;
    pending_add(&file, &p, NOW).unwrap();
    let after = NOW + 3600 * 1000 + CLAIM_STALE_MS;
    assert!(pending_for(&file, &join_link(), after).is_none());
    assert!(pending_claim(&file, "8:orgid:me", after).is_empty());
    assert!(!file.exists(), "dropped, not kept");
    // An entry with no time at all is past.
    let mut old = pending(&join_link(), "8:orgid:me");
    old.expires = 0;
    pending_add(&file, &old, NOW).unwrap();
    assert!(pending_claim(&file, "8:orgid:me", NOW + CLAIM_STALE_MS + 1).is_empty());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

// TASK-1091: the options read while a new meeting's picks are being set
// show the picks, and name them.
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
async fn picks_left_by_a_closed_run_are_set_at_the_next_start() {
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
    pending_add(&file, &pending(&join_link(), "8:orgid:me"), NOW).unwrap();
    assert!(posts(&server).is_empty());
    // The next start (minutes later: the closed run's claim is stale).
    let start = NOW + CLAIM_STALE_MS + 1;
    let left = pending_claim(&file, "8:orgid:me", start);
    assert_eq!(left.len(), 1);
    let v = settle(&client, &left[0], Some(&file)).await;
    assert_eq!(v["set"], json!(["AutoAdmittedUsers"]));
    assert_eq!(v["joinUrl"], join_link());
    assert_eq!(v["subject"], "Plan");
    assert_eq!(posts(&server).len(), 1);
    assert!(
        pending_for(&file, &join_link(), start).is_none(),
        "answered: not kept"
    );

    // A set that fails is answered too (the notice says it), not kept.
    server.on("POST", &options_url(), |_| Reply::text(500, "down"));
    pending_add(&file, &pending(&join_link(), "8:orgid:me"), start).unwrap();
    let v = settle(&client, &left[0], Some(&file)).await;
    assert_eq!(v["failed"], json!(["AutoAdmittedUsers"]));
    assert_eq!(v["picks"], json!({"AutoAdmittedUsers": "OrganizerOnly"}));
    assert!(pending_for(&file, &join_link(), start).is_none());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}
