// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The chat sync against the local test server: the clean sync, the delta
//! with its token, refusals and their waits, and the communities.
//!
//! The sync state is the process's, so these tests take turns and start
//! from an empty state.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const CLEAN: &str = "https://teams.microsoft.com/api/csa/amer/api/v3/teams/users/me?";
const DELTA: &str = "https://teams.microsoft.com/api/csa/amer/api/v3/teams/users/me/updates?";
const MARK: &str =
    "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/EngageCommunity/MarkAsRead";

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Takes this module's turn and empties the sync state. The chat list's test
/// (`chat::net_tests`) takes it too: listing chats runs the sync.
pub(in crate::api) async fn turn() -> tokio::sync::MutexGuard<'static, ()> {
    let g = SERIAL.lock().await;
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    g
}

fn start() -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-csa", "expires_in": 3600}),
    );
    (server, client)
}

/// A minted bearer token (the token cache is the process's, so which
/// test's mint it was isn't known).
fn bearer(req: &crate::test_support::Request) -> bool {
    req.header("authorization")
        .is_some_and(|a| a.starts_with("Bearer ") && a.len() > 7)
}

/// Pretends the last sync answered `ago` before now.
fn synced_ago(ago: Duration) {
    with_state(|s| s.synced_at = Instant::now().checked_sub(ago));
}

fn community(id: &str, name: &str, last: &str) -> serde_json::Value {
    json!({"id": id, "displayName": name, "communityId": "",
           "lastMessage": {"originalArrivalTime": last},
           "picture": "https://www.yammer.com/mugshot/images/48x48/x.png"})
}

/// Signing out or in forgets the sync state (its chats, members and delta
/// token are the account's).
#[tokio::test]
async fn the_sync_state_goes_with_the_sign_in() {
    let _turn = turn().await;
    with_state(|s| {
        s.token = Some("t".into());
        s.members
            .insert("19:a@thread.v2".into(), vec!["8:orgid:x".into()]);
    });
    forget();
    assert!(STATE.lock().unwrap_or_else(|e| e.into_inner()).is_none());
    assert_eq!(with_state(|s| s.token.clone()), None);
    assert!(with_state(|s| s.members.is_empty()));
}

#[tokio::test]
async fn a_clean_sync_then_a_delta_with_its_token() {
    let _turn = turn().await;
    let (server, client) = start();
    let a = "19:meeting_a@thread.v2".to_string();
    let b = "19:meeting_b@thread.v2".to_string();
    server.json(
        "GET",
        CLEAN,
        200,
        json!({
            "chats": [
                {"id": a, "chatType": "meeting", "meetingChatType": "backroom",
                 "meetingInformation": {"subject": "Plan"},
                 "members": [{"mri": "8:orgid:ONE"}, {"id": "8:orgid:two"}]},
                {"id": "19:other@thread.v2", "chatType": "chat"}
            ],
            "engageCommunities": [community("19:c1@EngageCommunity", "Club", "2026-11-01T00:00:00Z")],
            "metadata": {"syncToken": "token-1", "hasMoreChats": true}
        }),
    );
    let got = meeting_kinds(&client, std::slice::from_ref(&a)).await;
    assert_eq!(got, HashMap::from([(a.clone(), "meeting".to_string())]));
    let sent = server.requests_to(CLEAN);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path(), "/api/csa/amer/api/v3/teams/users/me");
    assert_eq!(sent[0].query("isPrefetch").as_deref(), Some("false"));
    assert_eq!(
        sent[0].query("enableEngageCommunities").as_deref(),
        Some("true")
    );
    assert!(bearer(&sent[0]));
    assert_eq!(sent[0].header("x-ms-synctoken"), None);
    // What the sync said is kept: members and communities.
    assert_eq!(
        synced_members([a.as_str(), "19:unknown@thread.v2"]),
        HashMap::from([(
            a.clone(),
            vec!["8:orgid:one".to_string(), "8:orgid:two".to_string()]
        )])
    );
    assert_eq!(
        known_communities()
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["Club"]
    );

    // Known chats aren't asked about again, even a minute later.
    synced_ago(DELTA_EVERY);
    assert_eq!(
        meeting_kinds(&client, std::slice::from_ref(&a)).await[&a],
        "meeting"
    );
    assert_eq!(server.requests_to(CLEAN).len(), 1);
    assert!(server.requests_to(DELTA).is_empty());

    // A new chat within the minute waits; after it, a delta with the token.
    synced_ago(Duration::from_secs(1));
    assert!(
        meeting_kinds(&client, std::slice::from_ref(&b))
            .await
            .is_empty()
    );
    assert!(server.requests_to(DELTA).is_empty());
    synced_ago(DELTA_EVERY);
    server.json(
        "GET",
        DELTA,
        200,
        json!({
            "chats": [{"id": b, "chatType": "meeting", "meetingChatType": "lobby"}],
            "engageCommunities": [community("19:c2@EngageCommunity", "Newer", "2026-11-02T00:00:00Z")],
            "metadata": {"syncToken": ""}
        }),
    );
    let got = meeting_kinds(&client, &[a.clone(), b.clone()]).await;
    assert_eq!(got[&a], "meeting");
    assert_eq!(got[&b], "");
    let delta = server.requests_to(DELTA);
    assert_eq!(delta.len(), 1);
    assert_eq!(delta[0].header("x-ms-synctoken"), Some("token-1"));
    // A delta adds communities; an empty token keeps the last one.
    assert_eq!(
        known_communities()
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["Newer", "Club"]
    );
    assert_eq!(with_state(|s| s.token.clone()).as_deref(), Some("token-1"));

    // A chat the sync left out isn't asked about again.
    let c = "19:meeting_c@thread.v2".to_string();
    synced_ago(DELTA_EVERY);
    assert!(
        meeting_kinds(&client, std::slice::from_ref(&c))
            .await
            .is_empty()
    );
    synced_ago(DELTA_EVERY);
    let before = server.requests_to(DELTA).len();
    meeting_kinds(&client, std::slice::from_ref(&c)).await;
    assert_eq!(server.requests_to(DELTA).len(), before);
    assert_eq!(with_state(|s| s.requests), 3);
}

#[tokio::test]
async fn a_changed_meeting_roster_makes_a_sync_due() {
    let _turn = turn().await;
    let (server, client) = start();
    let m = "19:meeting_roster@thread.v2".to_string();
    server.json(
        "GET",
        CLEAN,
        200,
        json!({"chats": [{"id": m, "chatType": "meeting", "members": [{"mri": "8:orgid:a"}]}],
               "metadata": {"syncToken": "t"}}),
    );
    meeting_kinds(&client, std::slice::from_ref(&m)).await;
    // The chat list's roster version is noted, then it moves on.
    note_meeting_rosters("", crate::auth::session(), [(m.clone(), "1".to_string())]);
    // (A chat no sync named is ignored.)
    note_meeting_rosters(
        "",
        crate::auth::session(),
        [("19:nobody@thread.v2".to_string(), "9".to_string())],
    );
    synced_ago(DELTA_EVERY);
    meeting_kinds(&client, std::slice::from_ref(&m)).await;
    assert!(server.requests_to(DELTA).is_empty());
    note_meeting_rosters("", crate::auth::session(), [(m.clone(), "2".to_string())]);
    server.json(
        "GET",
        DELTA,
        200,
        json!({"chats": [{"id": m, "chatType": "meeting",
                          "members": [{"mri": "8:orgid:a"}, {"mri": "8:orgid:B"}]}]}),
    );
    meeting_kinds(&client, std::slice::from_ref(&m)).await;
    assert_eq!(server.requests_to(DELTA).len(), 1);
    assert_eq!(synced_members([m.as_str()])[&m], ["8:orgid:a", "8:orgid:b"]);
    // The new version is the roster's now: no more syncs for it.
    assert!(with_state(|s| s.stale_rosters.is_empty()));
    assert_eq!(
        with_state(|s| s.member_versions.get(&m).cloned()).as_deref(),
        Some("2")
    );
}

#[tokio::test]
async fn a_refused_sync_waits_as_told_or_backs_off() {
    let _turn = turn().await;
    let (server, client) = start();
    let a = "19:meeting_refused@thread.v2".to_string();
    server.on("GET", CLEAN, |_| {
        Reply::text(429, "slow down").header("retry-after", "120")
    });
    let started = Instant::now();
    assert!(
        meeting_kinds(&client, std::slice::from_ref(&a))
            .await
            .is_empty()
    );
    let (failures, retry_at) = with_state(|s| (s.failures, s.retry_at));
    assert_eq!(failures, 1);
    let wait = retry_at.unwrap() - started;
    assert!(
        wait >= Duration::from_secs(119) && wait <= Duration::from_secs(125),
        "{wait:?}"
    );
    // Nothing is asked during the wait.
    meeting_kinds(&client, std::slice::from_ref(&a)).await;
    assert_eq!(server.requests_to(CLEAN).len(), 1);

    // Without a Retry-After: 5 s, then 10 s.
    server.on("GET", CLEAN, |_| Reply::status(500));
    with_state(|s| s.retry_at = None);
    meeting_kinds(&client, std::slice::from_ref(&a)).await;
    let wait = with_state(|s| s.retry_at).unwrap() - Instant::now();
    assert!(
        wait > Duration::from_secs(8) && wait <= Duration::from_secs(10),
        "{wait:?}"
    );
    assert_eq!(with_state(|s| s.failures), 2);

    // An answer clears the failures.
    server.json(
        "GET",
        CLEAN,
        200,
        json!({"chats": [{"id": a, "chatType": "meeting"}]}),
    );
    with_state(|s| s.retry_at = None);
    assert_eq!(
        meeting_kinds(&client, std::slice::from_ref(&a)).await[&a],
        ""
    );
    assert_eq!(
        with_state(|s| (s.failures, s.retry_at.is_none())),
        (0, true)
    );
    // No token was handed out: the next sync is a clean one again.
    assert_eq!(with_state(|s| s.token.clone()), None);
}

#[tokio::test]
async fn communities_come_with_the_sync_and_are_kept_between() {
    let _turn = turn().await;
    let (server, client) = start();
    // A refused first sync has nothing to fall back on.
    server.on("GET", CLEAN, |_| Reply::text(503, "down"));
    let e = engage_communities(&client).await.unwrap_err();
    let http = e
        .chain()
        .find_map(|c| c.downcast_ref::<crate::api::client::HttpError>())
        .unwrap();
    assert_eq!(http.status, 503);
    assert_eq!(http.body, "down");
    // The error names the address without its query.
    assert!(!http.url.contains('?'));
    // Not asked again during the backoff: the (empty) list as known.
    assert!(engage_communities(&client).await.unwrap().is_empty());
    assert_eq!(server.requests_to(CLEAN).len(), 1);

    with_state(|s| s.retry_at = None);
    server.json(
        "GET",
        CLEAN,
        200,
        json!({
            "engageCommunities": [
                {"id": "19:old@EngageCommunity", "displayName": "Old",
                 "lastMessage": {"originalArrivalTime": "2026-10-01T00:00:00Z"},
                 "consumptionHorizon": {"originalArrivalTime": 9_999_999_999_999_i64}},
                {"id": "19:new@EngageCommunity", "displayName": "New",
                 "lastMessage": {"originalArrivalTime": "2026-11-01T00:00:00Z"}}
            ],
            "metadata": {"syncToken": "ct"}
        }),
    );
    let list = engage_communities(&client).await.unwrap();
    assert_eq!(
        list.iter()
            .map(|c| (c.name.as_str(), c.unread))
            .collect::<Vec<_>>(),
        [("New", true), ("Old", false)]
    );
    assert_eq!(list[0].community_id, "new");
    // Within ten minutes: as kept, no request.
    assert_eq!(engage_communities(&client).await.unwrap(), list);
    assert_eq!(server.requests_to(CLEAN).len(), 2);

    // Later: a delta with the token; a refused delta keeps what's known.
    with_state(|s| s.communities_at = Instant::now().checked_sub(COMMUNITIES_EVERY));
    server.on("GET", DELTA, |_| Reply::status(500));
    assert_eq!(engage_communities(&client).await.unwrap(), list);
    assert_eq!(
        server.requests_to(DELTA)[0].header("x-ms-synctoken"),
        Some("ct")
    );

    // Picking one marks it read at once, then tells the service.
    server.on("POST", MARK, |_| Reply::status(200));
    let after = mark_community_read(&client, "19:new@EngageCommunity")
        .await
        .unwrap();
    assert!(after.iter().all(|c| !c.unread));
    let sent = server.requests_to(MARK);
    assert_eq!(
        sent[0].query("communityId").as_deref(),
        Some("19:new@EngageCommunity")
    );
    assert!(bearer(&sent[0]));
    assert_eq!(sent[0].header("content-type"), Some("application/json"));
    assert!(sent[0].body.is_empty());

    server.on("POST", MARK, |_| Reply::status(500));
    let e = mark_community_read(&client, "19:old@EngageCommunity")
        .await
        .unwrap_err();
    assert!(e.to_string().contains("HTTP 500"), "{e}");
}

/// TASK-0707: what the syncs said is kept with the profile, as Teams keeps
/// it. A new start knows the kept chats without asking and goes on with a
/// delta from the kept token (the delta is how a chat made while it was
/// closed reaches it); a token the service refuses makes the next sync a
/// clean one.
#[tokio::test]
async fn a_new_start_goes_on_from_the_kept_token() {
    let _turn = turn().await;
    let dir = std::env::temp_dir().join(format!("ost-chat-sync-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    KEPT_DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
    let (server, client) = start();
    let a = "19:meeting_a@thread.v2".to_string();
    server.json(
        "GET",
        CLEAN,
        200,
        json!({
            "chats": [{"id": a, "chatType": "meeting", "meetingChatType": "backroom",
                       "meetingInformation": {"subject": "Plan"}}],
            "engageCommunities": [community("19:c1@EngageCommunity", "Club", "2026-11-01T00:00:00Z")],
            "metadata": {"syncToken": "token-1"}
        }),
    );
    assert_eq!(
        meeting_kinds(&client, std::slice::from_ref(&a)).await[&a],
        "meeting"
    );
    assert_eq!(server.requests_to(CLEAN).len(), 1);

    // The next start: a delta from the kept token, as Teams' start-up delta
    // (the listed meeting chats' RSVPs may have changed: Codex on #767); the
    // chat's kind is the kept one.
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    server.json(
        "GET",
        DELTA,
        200,
        json!({ "chats": [], "metadata": {"syncToken": "token-2"} }),
    );
    assert_eq!(
        meeting_kinds(&client, std::slice::from_ref(&a)).await[&a],
        "meeting"
    );
    assert_eq!(server.requests_to(CLEAN).len(), 1);
    let d = server.requests_to(DELTA);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].header("x-ms-synctoken"), Some("token-1"));
    // The communities came with it: the kept ones, not asked again.
    let names: Vec<String> = engage_communities(&client)
        .await
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["Club"]);
    assert_eq!(server.requests_to(DELTA).len(), 1);
    // Within the start, the chat isn't asked about again.
    meeting_kinds(&client, std::slice::from_ref(&a)).await;
    assert_eq!(server.requests_to(DELTA).len(), 1);

    // A start whose kept token the service refuses: the sync after it is
    // clean.
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    server.json("GET", DELTA, 400, json!({}));
    assert_eq!(
        engage_communities(&client)
            .await
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect::<Vec<_>>(),
        ["Club"]
    );
    assert_eq!(with_state(|s| s.token.clone()), None);
    with_state(|s| s.retry_at = None);
    engage_communities(&client).await.unwrap();
    assert_eq!(server.requests_to(CLEAN).len(), 2);

    // Another account's start keeps nothing of this one's.
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    with_state(|s| load_kept(s, "8:orgid:someone-else"));
    assert!(with_state(|s| s.kinds.is_empty() && s.token.is_none()));

    forget();
    assert!(!dir.join("chat-sync.json").exists());
    KEPT_DIR.with(|d| *d.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(dir);
}

/// TASK-0707 (Codex on #486): a meeting's roster that changed while OST
/// was closed is noticed by the first chat list after the start: the kept
/// syncs are read in before its roster versions, so the version it lists
/// makes the next sync (a delta from the kept token) due.
#[tokio::test]
async fn a_roster_changed_while_closed_is_synced_at_the_next_start() {
    let _turn = turn().await;
    let dir = std::env::temp_dir().join(format!("ost-chat-sync-roster-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    KEPT_DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
    let (server, client) = start();
    let me = client.self_mri().unwrap();
    let m = "19:meeting_r@thread.v2".to_string();
    server.json(
        "GET",
        CLEAN,
        200,
        json!({"chats": [{"id": m, "chatType": "meeting", "members": [{"mri": "8:orgid:a"}]}],
               "metadata": {"syncToken": "kept"}}),
    );
    meeting_kinds(&client, std::slice::from_ref(&m)).await;
    // (Its version, noted from the list, is kept at once.)
    note_meeting_rosters(&me, crate::auth::session(), [(m.clone(), "1".to_string())]);

    // The next start lists the meeting at roster version 2.
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    note_meeting_rosters(&me, crate::auth::session(), [(m.clone(), "2".to_string())]);
    server.json(
        "GET",
        DELTA,
        200,
        json!({"chats": [{"id": m, "chatType": "meeting",
                          "members": [{"mri": "8:orgid:a"}, {"mri": "8:orgid:b"}]}]}),
    );
    meeting_kinds(&client, std::slice::from_ref(&m)).await;
    let d = server.requests_to(DELTA);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].header("x-ms-synctoken"), Some("kept"));
    assert_eq!(synced_members([m.as_str()])[&m], ["8:orgid:a", "8:orgid:b"]);
    forget();
    KEPT_DIR.with(|d| *d.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(dir);
}

/// After a Trouter message loss (TASK-0707): a delta from the kept token,
/// whatever the timers, naming only the chats that weren't known and have
/// no message yet (an empty chat made while OST was away); none without a
/// kept token.
#[tokio::test]
async fn a_message_loss_reads_the_delta_for_chats_made_while_away() {
    let _turn = turn().await;
    let dir = std::env::temp_dir().join(format!("ost-chat-sync-loss-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    KEPT_DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let (server, client) = start();
    // No kept token yet: nothing to read a delta from.
    assert!(new_chats_after_loss(&client).await.is_empty());
    assert!(server.requests_to(DELTA).is_empty());

    let known = "19:00000000000000000000000000000001@thread.v2";
    server.json(
        "GET",
        CLEAN,
        200,
        json!({
            "chats": [{"id": known, "chatType": "chat", "isEmptyConversation": true,
                       "lastMessage": {"id": null, "messageType": null}}],
            "metadata": {"syncToken": "token-1"}
        }),
    );
    engage_communities(&client).await.unwrap();

    let made = "19:00000000000000000000000000000002@thread.v2";
    let said = "19:00000000000000000000000000000003@thread.v2";
    server.json(
        "GET",
        DELTA,
        200,
        json!({
            "chats": [
                // Known before: not new, even with its placeholder.
                {"id": known, "chatType": "chat", "isEmptyConversation": true,
                 "lastMessage": {"id": null, "messageType": null}},
                // Made while away, nothing said: read it.
                {"id": made, "chatType": "chat", "isEmptyConversation": true,
                 "lastMessage": {"id": null, "messageType": null, "content": null}},
                // New but with a message the delta names: its push data is there.
                {"id": said, "chatType": "chat",
                 "lastMessage": {"id": "1797000000000", "messageType": "RichText/Html"}}
            ],
            "metadata": {"syncToken": "token-2"}
        }),
    );
    // (The communities' own timer isn't due: the loss reads anyway.)
    assert_eq!(new_chats_after_loss(&client).await, [made]);
    let d = server.requests_to(DELTA);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].header("x-ms-synctoken"), Some("token-1"));
    assert_eq!(with_state(|s| s.token.clone()).as_deref(), Some("token-2"));
    // Its first page read: the next loss finds those known.
    chat_recovered(&client, made, crate::auth::session());
    server.json(
        "GET",
        DELTA,
        200,
        json!({ "chats": [{"id": made, "chatType": "chat", "isEmptyConversation": true,
                           "lastMessage": {"id": null}}],
                "metadata": {"syncToken": "token-3"} }),
    );
    assert!(new_chats_after_loss(&client).await.is_empty());
    KEPT_DIR.with(|d| *d.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The start-up's own delta (here the communities') can read a chat made
/// while away before Trouter's loss report comes: the loss still reads it,
/// until its page is read, though the chat is known by then (a CI run of the cold-start
/// flow, 2026-12-17, where the start-up delta came first).
#[tokio::test]
async fn a_chat_the_start_up_delta_found_is_read_at_the_loss() {
    let _turn = turn().await;
    let dir = std::env::temp_dir().join(format!("ost-chat-sync-early-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    KEPT_DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let (server, client) = start();
    let known = "19:00000000000000000000000000000011@thread.v2";
    server.json(
        "GET",
        CLEAN,
        200,
        json!({
            "chats": [{"id": known, "chatType": "chat", "isEmptyConversation": true,
                       "lastMessage": {"id": null, "messageType": null}}],
            "metadata": {"syncToken": "token-1"}
        }),
    );
    engage_communities(&client).await.unwrap();

    // The next start: its communities read the delta first, which names the
    // chat made while away.
    let made = "19:00000000000000000000000000000012@thread.v2";
    server.json(
        "GET",
        DELTA,
        200,
        json!({
            "chats": [{"id": made, "chatType": "chat", "isEmptyConversation": true,
                       "lastMessage": {"id": null, "messageType": null}}],
            "metadata": {"syncToken": "token-2"}
        }),
    );
    with_state(|s| s.communities_at = None);
    engage_communities(&client).await.unwrap();
    assert_eq!(server.requests_to(DELTA).len(), 1);
    // Then the loss: its own delta names nothing new, the early one's chat
    // is read all the same.
    server.json(
        "GET",
        DELTA,
        200,
        json!({ "chats": [], "metadata": {"syncToken": "token-3"} }),
    );
    assert_eq!(new_chats_after_loss(&client).await, [made]);
    // Its page read failed: the next loss (here after a restart, from the
    // profile's file) gives it again (Codex on #486).
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    assert_eq!(new_chats_after_loss(&client).await, [made]);
    // Read for a sign-in that has ended since: nothing changes (its file
    // went with the sign-out; Codex on #486).
    chat_recovered(&client, made, crate::auth::session().wrapping_sub(1));
    assert_eq!(new_chats_after_loss(&client).await, [made]);
    // Read: not again.
    chat_recovered(&client, made, crate::auth::session());
    assert!(new_chats_after_loss(&client).await.is_empty());
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    assert!(new_chats_after_loss(&client).await.is_empty());
    KEPT_DIR.with(|d| *d.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
}

// Codex on #486: a sync's answer that comes after a sign-out changes
// nothing (apply_in_session: an ended sign-in is an earlier session, which
// never comes back), and the next account starts from none of another
// account's state (load_kept).
#[tokio::test]
async fn an_answer_after_a_sign_out_and_another_accounts_state_are_not_kept() {
    let _turn = turn().await;
    let ended = crate::auth::session().wrapping_sub(1);
    let applied = apply_in_session(ended, |s| {
        s.token = Some("late".into());
        s.kinds.insert("19:late@thread.v2".into(), String::new());
    });
    assert_eq!(applied, None);
    with_state(|s| {
        assert_eq!(s.token, None);
        assert!(s.kinds.is_empty());
    });
    // Account A's synced state, then account B: none of A's is B's.
    with_state(|s| {
        s.loaded_for = Some("8:orgid:a".into());
        s.synced_at = Some(Instant::now());
        s.token = Some("token-a".into());
        s.kinds.insert("19:a@thread.v2".into(), String::new());
        s.pending_new.insert("19:a-new@thread.v2".into());
    });
    with_state(|s| load_kept(s, "8:orgid:B"));
    with_state(|s| {
        assert_eq!(s.loaded_for.as_deref(), Some("8:orgid:b"));
        assert_eq!(s.token, None);
        assert_eq!(s.synced_at, None);
        assert!(s.kinds.is_empty());
        assert!(s.pending_new.is_empty());
    });
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Signs out on this test's thread as `auth::sign_out` does (the session
/// moves on; the syncs' and the quiet chats' state and files go).
fn sign_out_here() {
    crate::auth::oauth::sign_out_on_this_thread();
    forget();
    crate::api::quiet_chats::forget();
}

/// `path` run with a client of the sign-in that is current, while a
/// sign-out comes once it is under way (its answers wait 400 ms).
async fn signed_out_during<T>(path: impl std::future::Future<Output = T>) -> T {
    let (out, ()) = tokio::join!(path, async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        sign_out_here();
    });
    out
}

/// The sign-out sweep (#486): each of TASK-0707's paths that can finish
/// after a sign-out keeps nothing of it, and the next account signed in
/// starts from none of it: the three syncs (communities, meeting kinds, the
/// loss's delta), the chat list's roster versions, the unread read, a
/// message loss's read-back (its kept AddMember and the chat's pending
/// mark) and a push published before the sign-out and taken after it.
#[tokio::test]
async fn a_sign_out_midway_through_each_path_carries_nothing_to_the_next_account() {
    let _turn = turn().await;
    let dir = std::env::temp_dir().join(format!("ost-chat-sync-signout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    KEPT_DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
    crate::api::quiet_chats::DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
    let kept = dir.join("chat-sync.json");
    let quiet = dir.join("quiet-chats.json");
    let (server, a) = start();
    let me_a = a.self_mri().unwrap_or_default();
    let chat = "19:00000000000000000000000000000031@thread.v2";
    let meeting = "19:meeting_signout@thread.v2".to_string();
    let added = json!({ "id": "1797309257720", "messagetype": "ThreadActivity/AddMember",
                        "content": "<addmember><initiator>8:orgid:someone</initiator></addmember>",
                        "from": format!("x/contacts/{chat}"),
                        "originalarrivaltime": "2026-12-15T04:34:17.720Z" });
    let answer = json!({
        "chats": [
            {"id": chat, "chatType": "chat", "isEmptyConversation": true,
             "lastMessage": {"id": null, "messageType": null}},
            {"id": meeting, "chatType": "meeting", "meetingChatType": "backroom",
             "members": [{"mri": "8:orgid:someone"}]},
        ],
        "metadata": {"syncToken": "token-a2"}
    });
    for route in [CLEAN, DELTA] {
        let answer = answer.clone();
        server.on("GET", route, move |_| {
            std::thread::sleep(Duration::from_millis(400));
            Reply::json(200, answer.clone())
        });
    }
    let list = format!("{}/v1/users/ME/conversations", a.chat_service_url());
    server.on("GET", &list, move |_| {
        std::thread::sleep(Duration::from_millis(400));
        Reply::json(
            200,
            json!({ "conversations": [
                { "id": chat, "lastMessage": {}, "properties": { "isemptyconversation": "True" } },
            ], "_metadata": {} }),
        )
    });
    // Account A's state before each path: its kept token, a pending chat
    // and the chat's AddMember.
    let signed_in_a = || {
        let a = server.sign_in();
        with_state(|s| {
            s.loaded_for = Some(me_a.to_ascii_lowercase());
            s.token = Some("token-a".into());
            s.pending_new.insert(chat.into());
        });
        crate::api::quiet_chats::note_pushed(chat, &added, &me_a);
        a
    };
    let nothing_kept = |path: &str| {
        let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = state.as_ref() {
            assert!(
                s.token.is_none() && s.kinds.is_empty() && s.members.is_empty(),
                "{path}"
            );
            assert!(
                s.pending_new.is_empty() && s.communities.is_none(),
                "{path}"
            );
        }
        drop(state);
        assert!(
            !kept.exists() && !quiet.exists(),
            "{path}: a file was written"
        );
    };

    let a = signed_in_a();
    let got = signed_out_during(engage_communities(&a)).await;
    assert!(got.unwrap().is_empty());
    nothing_kept("communities");

    let a = signed_in_a();
    let got = signed_out_during(meeting_kinds(&a, std::slice::from_ref(&meeting))).await;
    assert!(got.is_empty());
    nothing_kept("meeting kinds");

    let a = signed_in_a();
    let got = signed_out_during(new_chats_after_loss(&a)).await;
    assert!(got.is_empty());
    nothing_kept("the loss's delta");

    let a = signed_in_a();
    let got = signed_out_during(crate::api::messages::unread_chat_ids(&a)).await;
    // (The read's rows came back, unfilled; the desktop drops them.)
    assert!(got.unwrap().is_empty());
    nothing_kept("the unread read");

    // The chat list read, its roster versions noted as it ends.
    let a = signed_in_a();
    sign_out_here();
    note_meeting_rosters(&me_a, a.session(), [(meeting.clone(), "2".to_string())]);
    nothing_kept("the chat list's rosters");

    // A message loss's read-back: the chat's page came after the sign-out.
    let a = signed_in_a();
    sign_out_here();
    let pushes = crate::api::messages::recovered_pushes(
        chat,
        std::slice::from_ref(&added),
        &me_a,
        a.session(),
    );
    assert_eq!(pushes.len(), 1);
    chat_recovered(&a, chat, a.session());
    nothing_kept("the read-back");

    // A push published before the sign-out, taken after it.
    let _a = signed_in_a();
    let mut events = crate::event_hub::subscribe();
    let body = crate::api::messages::as_new_message_push(chat, &added, 0);
    crate::event_hub::publish(crate::event_hub::EventKind::Chat, body.clone());
    sign_out_here();
    let ev = loop {
        let ev = events.recv().await.unwrap();
        if ev.json == body {
            break ev;
        }
    };
    crate::api::quiet_chats::note_pushed_in(chat, &added, &me_a, ev.session);
    nothing_kept("a push taken after the sign-out");

    // Account B signs in: none of A's chats, token or AddMember.
    let mut config_b = crate::test_support::signed_in_config();
    config_b.set_identity(crate::identity::AccountIdentity::work(
        "55555555-0000-4000-8000-0000000000bb",
        Some(crate::test_support::TENANT.into()),
        Some("Other Test User".into()),
        Some("other.user@example.test".into()),
    ));
    let b = server.sign_in_with(config_b);
    assert!(new_chats_after_loss(&b).await.is_empty());
    assert!(
        crate::api::messages::unread_chat_ids(&b)
            .await
            .unwrap()
            .is_empty()
    );
    with_state(|s| {
        assert_ne!(
            s.loaded_for.as_deref(),
            Some(me_a.to_ascii_lowercase().as_str())
        );
        assert!(s.token.is_none() && s.pending_new.is_empty() && s.kinds.is_empty());
    });
    assert!(!kept.exists() && !quiet.exists());
    KEPT_DIR.with(|d| *d.borrow_mut() = None);
    crate::api::quiet_chats::DIR.with(|d| *d.borrow_mut() = None);
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let _ = std::fs::remove_dir_all(&dir);
}
