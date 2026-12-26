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

/// The calling code reads the stored sign-in's tokens only here, and where
/// a call or a session begins (and notes its sign-in) or nothing in a call
/// yet: a source check, so a new request path can't skip the gate.
#[test]
fn calls_read_the_stored_tokens_only_through_the_gate() {
    const READS: [&str; 4] = [
        "get_skype_token()",
        "get_ic3_token()",
        "get_recorder_token()",
        "calling_token(&",
    ];
    // (file, function): why it may read the store itself.
    const ALLOWED: [(&str, &str); 8] = [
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
        // Media relays, gathered when a call's media starts.
        ("relays.rs", "credentials"),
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
            if READS.iter().any(|r| line.contains(r))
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
