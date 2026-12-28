// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Azure AD refuses the renewed tokens this run holds because the keyring
//! refused their save (TASK-1027), while another run of the profile may have
//! signed in again (TASK-1044): against the local HTTPS test server and a
//! keyring stand-in. Refresh tokens are named after whose they are: the
//! keyring's `earlier` one, this run's `held` one, the other run's `theirs`,
//! and `new0`, `new1`, … that Azure AD gives for one it takes.

use super::net_tests::{ONE_AT_A_TIME, WORK_TOKEN, form};
use super::renew_net_tests::{LIVE_TOKEN, personal_authz, personal_config, refused};
use super::to_its_save_net_tests::{FILES, first_held, until_asked};
use super::*;
use crate::auth::spa::needs_renewal;
use crate::config::holds_for_keyring;
use crate::config::test_keyring::Profile;
use crate::identity::AccountIdentity;
use crate::test_support::{MockServer, Reply, Request, TENANT, signed_in_config};
use serde_json::json;

/// `config` with the refresh token `rt`, its Graph token lapsed.
fn with_token(config: Config, rt: &str) -> Config {
    let mut config = config;
    config.set_refresh_token(rt.into());
    config.graph_token = Some(crate::auth::StoredToken {
        token: "old".into(),
        expires_at: Some(1),
    });
    config
}

fn work(rt: &str) -> Config {
    with_token(signed_in_config(), rt)
}

/// Azure AD's answers: `refuse` (the refresh token, the scope), else tokens
/// and the next new refresh token.
fn azure(
    refuse: impl Fn(&str, &str) -> bool + Send + Sync + 'static,
) -> impl Fn(&Request) -> Reply + Send + Sync + 'static {
    let n = std::sync::atomic::AtomicUsize::new(0);
    move |r| {
        let f = form(r);
        if refuse(&f["refresh_token"], &f["scope"]) {
            return refused();
        }
        let i = n.fetch_add(1, Ordering::SeqCst);
        Reply::json(
            200,
            json!({"access_token": "at", "refresh_token": format!("new{i}"), "expires_in": 3599}),
        )
    }
}

fn server() -> MockServer {
    let server = MockServer::start();
    personal_authz(&server);
    server.json(
        "POST",
        "https://teams.microsoft.com/api/authsvc/v1.0/authz",
        200,
        json!({"tokens": {"skypeToken": "new-skype", "expiresIn": 86399}}),
    );
    let _ = take_sign_in_refused();
    server
}

/// The refresh tokens Azure AD was asked with, in turn.
fn asked(server: &MockServer, url: &str) -> Vec<String> {
    let requests = server.requests_to(url);
    let token = |r| form(r).remove("refresh_token");
    requests.iter().filter_map(token).collect()
}

fn loaded() -> Option<String> {
    Config::load().unwrap().get_refresh_token()
}

/// AC #1, #2, #3: whatever asked, the held tokens are let go and the other
/// run's sign-in, which the keyring has, is gone on with and stays there.
#[tokio::test]
async fn refused_held_tokens_give_way_to_another_runs_sign_in() {
    let _one = ONE_AT_A_TIME.lock().await;
    let app = format!("https://login.microsoftonline.com/{TENANT}/oauth2/v2.0/token");
    for (what, url, account) in [
        ("renewal", WORK_TOKEN, signed_in_config()),
        ("renewal", LIVE_TOKEN, personal_config()),
        ("lapsed", WORK_TOKEN, signed_in_config()),
        ("lapsed", LIVE_TOKEN, personal_config()),
        ("token", WORK_TOKEN, signed_in_config()),
        ("token", LIVE_TOKEN, personal_config()),
        ("app's token", WORK_TOKEN, signed_in_config()),
    ] {
        let case = format!("{what} at {url}");
        let (run, server) = (Profile::new(), server());
        server.on("POST", url, azure(|rt, _| rt == "held"));
        server.on("POST", &app, azure(|rt, _| rt == "held"));
        run.holds(
            &with_token(account.clone(), "earlier"),
            &with_token(account.clone(), "held"),
        );
        run.another_run_signs_in(&with_token(account, "theirs"));
        let reads = run.keyring.gets.get();
        let done = match what {
            "renewal" => refresh().await,
            "lapsed" => refresh_expired().await,
            "token" => access_token_fresh(FILES).await.map(|_| true),
            _ => brokered_tokens_fresh("app-id", "https://app.example", "api://app/.default", None)
                .await
                .map(|_| true),
        };
        let reads = run.keyring.gets.get() - reads;
        assert!(done.unwrap(), "{case}");
        let asked = asked(&server, url);
        let next = asked.iter().find(|rt| *rt != "held");
        assert_eq!(
            next.map(String::as_str),
            Some("theirs"),
            "{case}: {asked:?}"
        );
        if matches!(what, "renewal" | "lapsed") {
            assert_eq!(asked[1], "theirs", "{case}: {asked:?}");
            assert_eq!(reads, 1, "{case}: the keyring was read once");
        }
        let kept = run.stored();
        assert!(
            kept.as_deref().is_some_and(|rt| rt.starts_with("new")),
            "{case}: the keyring has theirs, renewed: {kept:?}"
        );
        assert_eq!(loaded(), kept, "{case}: and this run goes on with it");
        assert!(!holds_for_keyring() && !take_sign_in_refused(), "{case}");
    }
}

/// A renewal goes on with the sign-in stored since only in its own session,
/// and that stays the sign-in it was (TASK-1069). One refused after the
/// person signed in again in this run spends nothing of the new sign-in: it
/// couldn't save what it got for it.
#[tokio::test]
async fn a_renewal_from_before_a_sign_in_spends_nothing_of_the_new_one() {
    let _one = ONE_AT_A_TIME.lock().await;
    for signed_in_since in [false, true] {
        let (run, server) = (Profile::new(), server());
        server.on("POST", LIVE_TOKEN, azure(|rt, _| rt == "held"));
        run.holds(
            &with_token(personal_config(), "earlier"),
            &with_token(personal_config(), "held"),
        );
        let session = Session::new();
        let started = session.current();
        let mut config = Config::load().unwrap();
        run.another_run_signs_in(&with_token(personal_config(), "theirs"));
        if signed_in_since {
            session.renew(|| Ok(())).unwrap();
        }
        let numbers = (session.current(), session.sign_in());
        let done = renew_locked(&session, &mut config, started, Renew::All).await;
        let asked = asked(&server, LIVE_TOKEN);
        if signed_in_since {
            assert!(needs_renewal(&done.unwrap_err()));
            assert_eq!(asked, ["held"], "signed in since");
            assert_eq!(run.stored().as_deref(), Some("theirs"));
        } else {
            assert!(done.unwrap());
            assert_eq!(asked[..2], ["held", "theirs"], "{asked:?}");
        }
        let now = (session.current(), session.sign_in());
        assert_eq!(now, numbers, "signed in since: {signed_in_since}");
        assert!(!take_sign_in_refused());
    }
}

/// AC #2: the sign-in ends once the keyring's own token is refused as well,
/// asked for once, or not again when it's the one that was refused.
#[tokio::test]
async fn a_refusal_of_the_keyrings_own_token_ends_the_sign_in() {
    let _one = ONE_AT_A_TIME.lock().await;
    for (earlier, asks) in [("earlier", vec!["held", "earlier"]), ("held", vec!["held"])] {
        let (run, server) = (Profile::new(), server());
        server.on("POST", WORK_TOKEN, azure(|_, _| true));
        run.holds(&work(earlier), &work("held"));
        let e = refresh().await.unwrap_err();
        assert!(needs_renewal(&e), "{e:#}");
        assert_eq!(asked(&server, WORK_TOKEN), asks);
        assert!(take_sign_in_refused(), "{earlier}: it ended");
        assert_eq!(*run.keyring.value.borrow(), None, "{earlier}");
        assert_eq!(loaded(), None, "{earlier}");
    }
}

/// AC #2: a keyring that can't be read then, or Azure AD out of reach for
/// the keyring's sign-in, isn't its refusal. What is held stays while the
/// keyring is locked, so later loads don't ask for it.
#[tokio::test]
async fn nobody_is_signed_out_while_the_keyrings_sign_in_isnt_refused() {
    let _one = ONE_AT_A_TIME.lock().await;
    let (run, server) = (Profile::new(), server());
    server.on("POST", WORK_TOKEN, azure(|rt, _| rt == "held"));
    run.holds(&work("earlier"), &work("held"));
    run.another_run_signs_in(&work("theirs"));
    run.keyring.working.set(false);
    let e = refresh().await.unwrap_err();
    assert!(!needs_renewal(&e), "locked: {e:#}");
    assert!(!take_sign_in_refused(), "locked");
    let reads = run.keyring.gets.get();
    assert_eq!(loaded().as_deref(), Some("held"));
    assert_eq!(run.keyring.gets.get(), reads, "a load asks the keyring");
    run.keyring.working.set(true);
    assert_eq!(run.stored().as_deref(), Some("theirs"));
    assert!(refresh().await.unwrap(), "unlocked");
    assert!(run.stored().is_some_and(|rt| rt.starts_with("new")));

    let (run, server) = (Profile::new(), self::server());
    server.on("POST", WORK_TOKEN, |r| {
        match form(r)["refresh_token"].as_str() {
            "held" => refused(),
            _ => Reply::json(503, json!({"error": "temporarily_unavailable"})),
        }
    });
    run.holds(&work("earlier"), &work("held"));
    run.another_run_signs_in(&work("theirs"));
    let e = refresh().await.unwrap_err();
    assert!(!needs_renewal(&e), "out of reach: {e:#}");
    assert!(!take_sign_in_refused(), "out of reach");
    assert_eq!(run.stored().as_deref(), Some("theirs"));
    assert_eq!(loaded().as_deref(), Some("theirs"));
}

/// Another account signed in to the profile while Azure AD had the request:
/// its sign-in stays, and nothing asked for the first account goes with it.
#[tokio::test]
async fn another_accounts_sign_in_is_neither_ended_nor_used() {
    let _one = ONE_AT_A_TIME.lock().await;
    let mut other = work("theirs");
    let oid = "99999999-2222-3333-4444-555555555555";
    other.set_identity(AccountIdentity::work(oid, Some(TENANT.into()), None, None));
    for what in ["renewal", "token"] {
        let (run, server) = (Profile::new(), server());
        let (reached, answer) = first_held(&server, WORK_TOKEN, azure(|rt, _| rt == "held"));
        run.holds(&work("earlier"), &work("held"));
        let signs_in = async {
            until_asked(&reached).await;
            run.another_run_signs_in(&other);
            answer.send(()).unwrap();
        };
        let request = async {
            match what {
                "renewal" => refresh().await.map(drop),
                _ => access_token_fresh(FILES).await.map(drop),
            }
        };
        let (done, ()) = tokio::join!(request, signs_in);
        let e = done.unwrap_err();
        assert!(!take_sign_in_refused(), "{what}");
        assert!(run.stored().is_some(), "{what}: their sign-in went");
        assert_eq!(Config::load().unwrap().object_id().as_deref(), Some(oid));
        if what == "renewal" {
            assert!(format!("{e:#}").contains("another account"), "{e:#}");
            assert_eq!(asked(&server, WORK_TOKEN), ["held"]);
        }
        let files = server.requests_to(WORK_TOKEN);
        let files = files.iter().filter(|r| form(r)["scope"].contains(FILES));
        assert_eq!(files.count(), usize::from(what == "token"), "{what}");
    }
}

/// A token request refused for its own reason (a consent that's missing)
/// costs neither the held tokens nor, without any, a renewal.
#[tokio::test]
async fn a_request_refused_for_itself_keeps_the_held_tokens() {
    let _one = ONE_AT_A_TIME.lock().await;
    for held in [true, false] {
        let (run, server) = (Profile::new(), server());
        server.on("POST", LIVE_TOKEN, azure(|_, scope| scope.contains(FILES)));
        let mine = with_token(personal_config(), "held");
        if held {
            run.holds(&with_token(personal_config(), "earlier"), &mine);
        } else {
            mine.save().unwrap();
        }
        let e = access_token_fresh(FILES).await.unwrap_err();
        assert!(needs_renewal(&e), "{e:#}");
        assert!(!take_sign_in_refused(), "held: {held}");
        let asked = asked(&server, LIVE_TOKEN);
        if held {
            assert_eq!(asked[1], "held", "the held ones are renewed: {asked:?}");
            assert!(!asked.contains(&"earlier".to_string()), "{asked:?}");
            assert_eq!(run.stored(), loaded(), "and in the keyring now");
            assert!(loaded().is_some_and(|rt| rt.starts_with("new")));
        } else {
            assert_eq!(asked, ["held"], "one request");
        }
    }
}
