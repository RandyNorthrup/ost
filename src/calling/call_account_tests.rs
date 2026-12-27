// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call's requests go with its own account's tokens (TASK-1172).

use super::*;
use crate::config::test_config;
use crate::test_support::{MockServer, Reply, signed_in_config};
use std::cell::RefCell;

thread_local! {
    /// What runs between a gate's read of the store and its use of it.
    static AFTER_READ: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
}

/// The seam in [`CallKey::store`]: runs (once) what a test set.
pub(super) fn after_read() {
    if let Some(f) = AFTER_READ.with(|a| a.borrow_mut().take()) {
        f();
    }
}

fn between_read_and_use(f: impl FnOnce() + 'static) {
    AFTER_READ.with(|a| *a.borrow_mut() = Some(Box::new(f)));
}

const B_OID: &str = "0000000b-0000-0000-0000-00000000000b";

/// Account A: the test sign-in ("test-skype", "test-ic3").
fn a() -> Config {
    signed_in_config()
}

/// Account B, in the same tenant: its own tokens.
fn b() -> Config {
    let mut c = signed_in_config();
    let tenant = c.tenant_id();
    c.set_identity(AccountIdentity::work(B_OID, tenant, None, None));
    c.set_skype_token("b-skype".into(), Some(3600));
    c.set_ic3_token("b-ic3".into(), Some(3600));
    c
}

fn own(token: &str, secs: u64) -> StoredToken {
    StoredToken::new(token.into(), Some(secs))
}

/// A's call, noted while A is stored, with its own token `own`.
fn a_call(own: StoredToken) -> CallKey {
    test_config::set(Some(a()));
    CallKey::of_store().with_own(own)
}

/// While the store is the call's account, the call's requests go with the
/// stored tokens; with another account stored, or none (signed out), with
/// the call's own Skype token while it is valid, never the other's, and no
/// IC3 token; with its own expired, nothing goes.
#[tokio::test]
async fn a_calls_requests_go_with_its_own_accounts_token_or_none() {
    let key = a_call(own("a-own", 3600));
    assert_eq!(key.skype_token_now().as_deref(), Some("test-skype"));
    assert_eq!(key.ic3_token().await.as_deref(), Some("test-ic3"));
    assert!(key.is_the_store());

    test_config::set(Some(b()));
    assert!(!key.is_the_store());
    assert_eq!(key.skype_token_now().as_deref(), Some("a-own"));
    assert_eq!(key.skype_token().await.as_deref(), Some("a-own"));
    assert_eq!(key.ic3_token().await, None);
    assert!(key.calling_headers().await.is_none());

    // Signed out: as another account.
    test_config::set(Some(Config::default()));
    assert_eq!(key.skype_token_now().as_deref(), Some("a-own"));
    assert_eq!(key.ic3_token().await, None);

    // Its own token expired: nothing goes, and CallAuth says why.
    test_config::set(Some(b()));
    let expired = key.clone().with_own(own("a-old", 0));
    assert_eq!(expired.skype_token_now(), None);
    let e = expired.token_or_err().await.unwrap_err();
    assert!(e.to_string().contains("sign-in is gone"), "{e}");
    let e = super::super::incoming::CallAuth::load(&expired)
        .await
        .err()
        .unwrap();
    assert!(e.to_string().contains("sign-in is gone"), "{e}");
    // A call that knows no account (none was stored when it began).
    assert_eq!(CallKey::default().skype_token_now(), None);
}

/// The same account signing in again (new tokens): the call goes on with
/// the new ones.
#[tokio::test]
async fn the_same_account_signing_in_again_keeps_its_call() {
    let key = a_call(own("a-own", 3600));
    let mut again = a();
    again.set_skype_token("a-new-skype".into(), Some(3600));
    again.set_ic3_token("a-new-ic3".into(), Some(3600));
    test_config::set(Some(again));
    assert!(key.is_the_store());
    assert_eq!(key.skype_token_now().as_deref(), Some("a-new-skype"));
    assert_eq!(key.ic3_token().await.as_deref(), Some("a-new-ic3"));
}

/// One read of the store gives the account and the token: B's sign-in
/// landing between the gate's read and its use doesn't hand A's call B's
/// token (the token comes from the read that had A's account).
#[tokio::test]
async fn the_account_and_the_token_come_from_one_read() {
    let key = a_call(own("a-own", 3600));
    between_read_and_use(|| test_config::set(Some(b())));
    assert_eq!(key.skype_token_now().as_deref(), Some("test-skype"));
    // B stored from the start of a read: the call's own token.
    assert_eq!(key.skype_token_now().as_deref(), Some("a-own"));

    let key = a_call(own("a-own", 3600));
    between_read_and_use(|| test_config::set(Some(b())));
    assert_eq!(key.ic3_token().await.as_deref(), Some("test-ic3"));
    assert_eq!(key.ic3_token().await, None);
}

/// A renewal that began for A's lapsed token and ends after B signed in:
/// the call gets its own token, not B's, and B's sign-in stays as it is.
/// (A renewal that succeeds then isn't saved either: a sign-in starts a
/// new session, and a refresh saves only in the one it began in.)
#[tokio::test]
async fn a_renewal_ending_after_another_sign_in_gives_the_call_its_own_token() {
    use std::sync::Mutex;
    use std::sync::mpsc::channel;
    let server = MockServer::start();
    let mut lapsed = a();
    lapsed.set_skype_token("a-lapsed".into(), Some(0));
    server.sign_in_with(lapsed);
    let key = CallKey::of_store().with_own(own("a-own", 3600));
    // Azure AD answers the renewal once B is stored, and refuses it.
    let (entered_tx, entered) = channel::<()>();
    let (release, released) = channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    server.on("POST", "https://login.microsoftonline.com/", move |_| {
        let _ = entered_tx.lock().unwrap().send(());
        let _ = released
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(30));
        Reply::json(500, serde_json::json!({}))
    });
    let bound = std::time::Duration::from_secs(30);
    let sign_in_b = async {
        let asked = async {
            while entered.try_recv().is_err() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(bound, asked)
            .await
            .expect("the renewal was asked for");
        test_config::set(Some(b()));
        release.send(()).unwrap();
    };
    let (token, ()) = tokio::join!(tokio::time::timeout(bound, key.skype_token()), sign_in_b);
    assert_eq!(token.expect("the renewal ended").as_deref(), Some("a-own"));
    let stored = Config::shared().unwrap();
    assert_eq!(stored.get_skype_token().unwrap().token, "b-skype");
    assert_eq!(account_in(&stored), CallKey::of(&b()).account);
}

const LOGIN: &str = "https://login.microsoftonline.com/";

/// A renewal that fails (Azure AD answering 500) with the call's account
/// stored: its stored tokens, 200 s left, still go until their real end;
/// with another account stored, the call's own does. At their end nothing
/// goes, and the error says which: not renewed, or another account.
#[tokio::test]
async fn a_failed_renewal_leaves_the_calls_tokens_until_their_real_end() {
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    let mut near = a();
    near.set_skype_token("a-near".into(), Some(200));
    near.set_ic3_token("a-near-ic3".into(), Some(200));
    server.sign_in_with(near);
    server.json("POST", LOGIN, 500, serde_json::json!({}));
    let key = CallKey::of_store().with_own(own("a-own-near", 200));
    assert_eq!(key.skype_token().await.as_deref(), Some("a-near"));
    assert_eq!(key.ic3_token().await.as_deref(), Some("a-near-ic3"));
    assert!(!server.requests_to(LOGIN).is_empty(), "a renewal was asked");
    test_config::set(Some(b()));
    assert_eq!(key.skype_token().await.as_deref(), Some("a-own-near"));
    assert_eq!(key.ic3_token().await, None);

    // At their real end: nothing.
    let mut ended = a();
    ended.set_skype_token("a-ended".into(), Some(0));
    ended.set_ic3_token("a-ended-ic3".into(), Some(0));
    server.sign_in_with(ended);
    let key = CallKey::of_store().with_own(own("a-own-ended", 0));
    assert_eq!(key.skype_token().await, None);
    assert_eq!(key.ic3_token().await, None);
    let e = key.token_or_err().await.unwrap_err().to_string();
    assert_eq!(e, "The call's sign-in couldn't be renewed: not sent");
    test_config::set(Some(b()));
    let e = key.token_or_err().await.unwrap_err().to_string();
    assert_eq!(
        e,
        "The call's sign-in is gone (another account signed in): not sent"
    );
}

/// A work sign-in stored without a Skype token (its exchange failed at
/// sign-in, the other tokens saved; the background renewal leaves it so): a
/// call's request renews it in full first and goes with the new one
/// (Codex on #1052).
#[tokio::test]
async fn a_work_sign_in_without_a_skype_token_is_renewed_for_the_calls_request() {
    use crate::auth::oauth::net_tests::{ONE_AT_A_TIME, WORK_TOKEN, token_endpoint};
    let _one = ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    server.json(
        "POST",
        "https://teams.microsoft.com/api/authsvc/v1.0/authz",
        200,
        serde_json::json!({"tokens": {"skypeToken": "new-skype", "expiresIn": 86399}}),
    );
    token_endpoint(&server, WORK_TOKEN);
    let mut without = a();
    without.skype_token = None;
    server.sign_in_with(without);
    let key = CallKey::of_store();
    assert!(key.account().is_some(), "the call has its account");
    assert_eq!(key.skype_token().await.as_deref(), Some("new-skype"));
    assert!(
        !server.requests_to(WORK_TOKEN).is_empty(),
        "a renewal was asked"
    );
}

/// The same sign-in without a Skype token, but a call whose own token is
/// good: its request goes with that, and Azure AD isn't asked (the
/// keep-alive asks all through a call).
#[tokio::test]
async fn a_call_with_its_own_good_token_doesnt_renew_a_missing_skype_token() {
    use crate::auth::oauth::net_tests::{ONE_AT_A_TIME, WORK_TOKEN, token_endpoint};
    let _one = ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    server.json(
        "POST",
        "https://teams.microsoft.com/api/authsvc/v1.0/authz",
        200,
        serde_json::json!({"tokens": {"skypeToken": "new-skype", "expiresIn": 86399}}),
    );
    token_endpoint(&server, WORK_TOKEN);
    let mut without = a();
    without.skype_token = None;
    server.sign_in_with(without);
    let key = CallKey::of_store().with_own(own("a-own", 3600));
    let token = key.skype_token().await;
    assert!(
        server.requests_to(WORK_TOKEN).is_empty(),
        "no renewal while the call's own token is good"
    );
    assert_eq!(token.as_deref(), Some("a-own"));
}

/// A token minted from the stored sign-in for a call (the recorder's) only
/// while the store is the call's account, before the mint and after it:
/// B's sign-in landing during the mint leaves the call without it, and
/// with B stored nothing is minted.
#[tokio::test]
async fn a_token_minted_while_another_account_signs_in_is_not_the_calls() {
    use std::sync::Mutex;
    use std::sync::mpsc::channel;
    let server = MockServer::start();
    server.sign_in_with(a());
    let key = CallKey::of_store();
    let (entered_tx, entered) = channel::<()>();
    let (release, released) = channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    server.on("POST", LOGIN, move |_| {
        let _ = entered_tx.lock().unwrap().send(());
        let _ = released
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(30));
        Reply::json(
            200,
            serde_json::json!({ "access_token": "minted-a", "expires_in": 3600, "token_type": "Bearer" }),
        )
    });
    let bound = std::time::Duration::from_secs(30);
    let sign_in_b = async {
        let asked = async {
            while entered.try_recv().is_err() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(bound, asked)
            .await
            .expect("the mint was asked for");
        test_config::set(Some(b()));
        release.send(()).unwrap();
    };
    let (minted, ()) = tokio::join!(
        tokio::time::timeout(
            bound,
            key.access_token_for("https://mint-1172-a.example/.default")
        ),
        sign_in_b
    );
    let e = minted.expect("the mint ended").unwrap_err().to_string();
    assert!(e.contains("sign-in is gone"), "{e}");

    // B stored from the start: nothing minted.
    let asked = server.requests_to(LOGIN).len();
    let e = key
        .access_token_for("https://mint-1172-b.example/.default")
        .await
        .unwrap_err();
    assert!(e.to_string().contains("sign-in is gone"), "{e}");
    assert_eq!(server.requests_to(LOGIN).len(), asked);

    // A stored: minted.
    test_config::set(Some(a()));
    release.send(()).unwrap();
    let t = key
        .access_token_for("https://mint-1172-c.example/.default")
        .await
        .unwrap();
    assert_eq!(t, "minted-a");
}

/// The recorder's commands go with the call's own account only: with
/// another stored, none is sent and no token is minted for it.
#[tokio::test]
async fn a_recorder_command_goes_only_while_the_call_is_the_store() {
    use super::super::recorder::{Command, Meeting, Tracker};
    let server = MockServer::start();
    server.sign_in_with(a());
    let key = CallKey::of_store();
    test_config::set(Some(b()));
    let recorder = Tracker::from_join(&serde_json::json!({ "roster": { "participants": {
        "28:bdd75849-e0a6-4cce-8fc1-d7c0d4da43e5": { "endpoints": { "e1": { "endpointMetadata": {
            "commandUrl": "https://api.flightproxy.teams.microsoft.com/api/v2/ep/x/v2/oncommand/1",
        } } } },
    } } }));
    assert!(recorder.has_recorder());
    let e = recorder
        .command(
            &crate::auth::token_hosts::http_client(),
            &key,
            &serde_json::json!({ "id": "8:orgid:a", "participantId": "p" }),
            "chain-1",
            Command::StartCaptions,
            &Meeting::default(),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("sign-in is gone"), "{e}");
    assert!(server.requests().is_empty(), "{:?}", server.requests());
}

/// A call that begins in A's window while B's sign-in is stored isn't B's:
/// it knows no account and has no token (TASK-1205).
#[tokio::test]
async fn a_call_begun_under_another_accounts_sign_in_has_none() {
    let server = MockServer::start();
    server.sign_in_with(a());
    assert!(crate::auth::pin::load_begins(a().object_id().as_deref(), 1));
    assert!(CallKey::of_store().is_the_store());
    server.sign_in_with(b());
    let key = CallKey::of_store();
    assert_eq!(key.account, None);
    assert!(!key.is_the_store());
    assert_eq!(key.skype_token_now(), None);
    assert_eq!(key.ic3_token().await, None);
    assert!(server.requests().is_empty(), "{:?}", server.requests());
}

/// The calling code reads the stored sign-in's tokens only here, and where
/// a call or a session begins (and notes its sign-in) or nothing in a call
/// yet: a source check, so a new request path can't skip the gate.
#[test]
fn calls_read_the_stored_tokens_only_through_the_gate() {
    // (A token minted from the stored sign-in counts: the gate's own
    // `key.access_token_for(` is the way, not `oauth`'s.)
    const READS: &[&str] = &[
        "get_skype_token()",
        "get_ic3_token()",
        "get_recorder_token()",
        "calling_token(&",
        "access_token_for(",
    ];
    // (file, function): why it may read the store itself.
    const ALLOWED: &[(&str, &str)] = &[
        // The echo test call's start.
        ("call_test.rs", "run_call_test"),
        // The calling token's definition (`calling_token` reads through it).
        ("consumer.rs", "stored_calling_token"),
        // Before joining: the meeting's captcha.
        ("join_checks.rs", "fetch_captcha_signed_in"),
        // A roster subscription's start (no call).
        ("live_roster.rs", "subscribe_as"),
        // Where a call or a kept conversation begins and notes its key.
        ("outgoing.rs", "keep_conversation"),
        ("outgoing.rs", "resolve_meeting_id"),
        ("outgoing.rs", "start_tagged"),
        // A live event's file from its own site (no call).
        ("live_stream.rs", "fetch_as"),
    ];
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/calling");
    let mut found = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    for path in files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".rs") || name.ends_with("tests.rs") || name == "call_account.rs" {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        // (A file's own test module, inline, is its tests'.)
        let src = src.split("#[cfg(test)]\nmod ").next().unwrap_or(&src);
        let mut in_fn = String::new();
        for (n, line) in src.lines().enumerate() {
            if let Some(at) = line.find("fn ") {
                let rest = &line[at + 3..];
                let id: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !id.is_empty() && !line.trim_start().starts_with("//") {
                    in_fn = id;
                }
            }
            if READS.iter().any(|r| reads(line, r))
                && !line.trim_start().starts_with("//")
                && !ALLOWED.contains(&(name.as_str(), in_fn.as_str()))
            {
                found.push(format!("{name}:{} in {in_fn}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "stored tokens read on a call's path outside call_account.rs (TASK-1172):\n{}",
        found.join("\n")
    );
}

/// Whether `line` reads `read` itself: not a call's key's method of that
/// name (`key.access_token_for(`, the gate).
fn reads(line: &str, read: &str) -> bool {
    line.match_indices(read)
        .any(|(at, _)| read.starts_with("get_") || !line[..at].ends_with('.'))
}

/// A renewal a call's request asked for runs to its save even when the
/// request is dropped meanwhile (gather drops its relay request at
/// `GATHERING_TIMEOUT`): Azure AD's answer rotates a personal account's
/// refresh token (the one used is spent), and the new one is kept.
#[tokio::test]
async fn a_renewal_runs_to_its_save_when_the_calls_request_is_dropped() {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::channel;
    use std::time::Duration;
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    let mut lapsed = signed_in_config();
    lapsed.auth_flow = Some(crate::auth::TEAMS_LIVE_FLOW.into());
    lapsed.set_identity(AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: "8:live:.cid.abc".into(),
        object_id: "00000000-0000-0000-0000-000000000abc".into(),
        tenant_id: None,
        display_name: None,
        upn: None,
    });
    lapsed.set_skype_token("p-lapsed".into(), Some(0));
    server.sign_in_with(lapsed);
    // Azure AD holds its first answer until the request was dropped.
    let (entered_tx, entered) = channel::<()>();
    let (release, released) = channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    let n = AtomicUsize::new(0);
    server.on("POST", LOGIN, move |_| {
        if n.fetch_add(1, Ordering::SeqCst) == 0 {
            let _ = entered_tx.lock().unwrap().send(());
            let _ = released
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(30));
        }
        Reply::json(
            200,
            serde_json::json!({"access_token": "p-at", "refresh_token": "rt-new", "expires_in": 3599}),
        )
    });
    server.json(
        "POST",
        "https://teams.live.com/api/auth/v2.0/authz/consumer",
        200,
        serde_json::json!({
            "skypeToken": {"skypetoken": "p-skype", "expiresIn": 28799, "skypeid": "live:.cid.abc"},
            "regionGtms": {"chatServiceAfd": "https://teams.live.com/api/chatsvc/consumer"},
        }),
    );
    let key = CallKey::of_store();
    let asked = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
    };
    // The request gives up while Azure AD holds the renewal: dropped.
    let ended = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::select! {
            t = key.skype_token() => Some(t),
            () = asked => None,
        }
    })
    .await
    .expect("the renewal was asked for");
    assert_eq!(ended, None, "the request ended before Azure AD answered");
    release.send(()).unwrap();
    let kept = || server.saved_config().and_then(|c| c.get_refresh_token());
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while kept().as_deref() != Some("rt-new") && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(kept().as_deref(), Some("rt-new"));
}
