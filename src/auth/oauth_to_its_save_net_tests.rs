// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A renewal whose caller is dropped while Azure AD still holds its answer
//! (a timeout, a cancelled sync, a hang-up) runs to its save, under the one
//! lock (TASK-1192), against the local HTTPS test server. They take
//! oauth_net_tests' [`ONE_AT_A_TIME`] lock, as oauth_renew_net_tests do.

use super::net_tests::{ONE_AT_A_TIME, WORK_TOKEN, token_endpoint};
use super::renew_net_tests::{LIVE_TOKEN, personal_authz, personal_config};
use super::*;
use crate::test_support::{MockServer, Reply, Request, signed_in_config};
use serde_json::json;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(30);
pub(super) const FILES: &str = "https://api.fl.spaces.skype.com/.default";

/// The three ways a personal account's refresh token is spent and replaced,
/// each with the token requests it takes when only Graph's token lapsed.
#[derive(Clone, Copy, Debug)]
enum Way {
    Refresh,
    Expired,
    Minted,
}

const WAYS: [(Way, usize); 3] = [(Way::Refresh, 3), (Way::Expired, 1), (Way::Minted, 1)];

async fn ask(way: Way) -> Result<bool> {
    match way {
        Way::Refresh => refresh().await,
        Way::Expired => refresh_expired().await,
        Way::Minted => access_token_fresh(FILES).await.map(|_| true),
    }
}

/// `url`, answered with `reply`: it tells of its first request and holds
/// that one's answer until told to give it.
pub(super) fn first_held(
    server: &MockServer,
    url: &str,
    reply: impl Fn(&Request) -> Reply + Send + Sync + 'static,
) -> (Receiver<()>, Sender<()>) {
    let (tell, asked) = channel();
    let (answer, answered) = channel::<()>();
    let held = Mutex::new(Some((tell, answered)));
    server.on("POST", url, move |r| {
        if let Some((tell, answered)) = held.lock().unwrap().take() {
            let _ = tell.send(());
            let _ = answered.recv_timeout(LIMIT);
        }
        reply(r)
    });
    (asked, answer)
}

pub(super) async fn until_asked(asked: &Receiver<()>) {
    let wait = async {
        while asked.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(LIMIT, wait)
        .await
        .expect("Azure AD was asked");
}

/// `way` asked for `config`, and its caller dropped while Azure AD (`url`)
/// holds the first answer, which the sender lets go. Each answer has a new
/// refresh token (`rt0`, `rt1`, …).
async fn dropped_midway(server: &MockServer, url: &str, config: Config, way: Way) -> Sender<()> {
    let mut config = config;
    config.graph_token = Some(crate::auth::StoredToken {
        token: "old".into(),
        expires_at: Some(1),
    });
    server.sign_in_with(config);
    let n = std::sync::atomic::AtomicUsize::new(0);
    let (asked, answer) = first_held(server, url, move |_| {
        let i = n.fetch_add(1, Ordering::SeqCst);
        Reply::json(
            200,
            json!({"access_token": "at", "refresh_token": format!("rt{i}"), "expires_in": 3599}),
        )
    });
    tokio::select! {
        ended = ask(way) => panic!("{way:?} ended before Azure AD answered: {ended:?}"),
        () = until_asked(&asked) => {}
    }
    answer
}

fn saved(server: &MockServer) -> Option<String> {
    server.saved_config().and_then(|c| c.get_refresh_token())
}

/// AC #1, #2: each way keeps the refresh token that replaces the spent one;
/// a caller waiting behind it is answered by it, not by a second renewal.
/// The end of the program waits for it, but not longer than its limit.
#[tokio::test]
async fn a_renewal_whose_caller_is_dropped_still_saves() {
    let _one = ONE_AT_A_TIME.lock().await;
    for (way, requests) in WAYS {
        let server = MockServer::start();
        personal_authz(&server);
        let answer = dropped_midway(&server, LIVE_TOKEN, personal_config(), way).await;
        // (A second mint is one of its own: it asks for another token.)
        let waiting = (!matches!(way, Way::Minted)).then(|| tokio::spawn(ask(way)));
        renewal_saved(Duration::from_millis(50)).await;
        assert_eq!(
            saved(&server).as_deref(),
            Some("test-refresh"),
            "{way:?}: held"
        );
        answer.send(()).unwrap();
        renewal_saved(LIMIT).await;
        let last = format!("rt{}", requests - 1);
        assert_eq!(saved(&server), Some(last), "{way:?}: saved");
        if let Some(waiting) = waiting {
            assert!(waiting.await.unwrap().unwrap(), "{way:?}: the one waiting");
        }
        assert_eq!(
            server.requests_to(LIVE_TOKEN).len(),
            requests,
            "{way:?}: one renewal"
        );
    }
}

/// AC #1: a work account's lapsed tokens too, and the full refresh waiting
/// behind takes them; a personal account's that fails after Azure AD's
/// answer keeps the new refresh token.
#[tokio::test]
async fn a_dropped_work_renewal_is_shared_and_a_failed_one_keeps_its_token() {
    let _one = ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    server.json(
        "POST",
        "https://teams.microsoft.com/api/authsvc/v1.0/authz",
        200,
        json!({"tokens": {"skypeToken": "new-skype", "expiresIn": 86399}}),
    );
    let answer = dropped_midway(&server, WORK_TOKEN, signed_in_config(), Way::Expired).await;
    let waiting = tokio::spawn(refresh());
    tokio::task::yield_now().await;
    answer.send(()).unwrap();
    assert!(waiting.await.unwrap().unwrap());
    // (The primary token, then Graph's, IC3's and the recorder's.)
    assert_eq!(server.requests_to(WORK_TOKEN).len(), 4, "one renewal");
    assert_eq!(saved(&server).as_deref(), Some("rt0"));

    let server = MockServer::start();
    server.json(
        "POST",
        "https://teams.live.com/api/auth/v2.0/authz/consumer",
        500,
        json!({"error": "down"}),
    );
    let answer = dropped_midway(&server, LIVE_TOKEN, personal_config(), Way::Refresh).await;
    answer.send(()).unwrap();
    renewal_saved(LIMIT).await;
    assert_eq!(saved(&server).as_deref(), Some("rt0"), "the rotated one");
}

/// AC #2: the broker mints nothing from a personal account's refresh token,
/// so it can't lose one.
#[tokio::test]
async fn the_broker_spends_no_personal_refresh_token() {
    let _one = ONE_AT_A_TIME.lock().await;
    for flow in [
        super::super::TEAMS_LIVE_FLOW,
        super::super::TEAMS_LIVE_DEVICE_FLOW,
    ] {
        let server = MockServer::start();
        token_endpoint(&server, LIVE_TOKEN);
        let mut config = personal_config();
        config.auth_flow = Some(flow.into());
        server.sign_in_with(config);
        let refused = brokered_token("app-id", "https://app.example", "api://app/.default", None)
            .await
            .unwrap_err();
        assert!(format!("{refused}").contains("work account"), "{refused}");
        assert!(server.requests().is_empty(), "{flow}: nothing asked");
    }
}

/// AC #3: signed out while a dropped caller's renewal runs, whichever it
/// is: nothing of it is written back. (A refresh asks on for its other
/// tokens; that each runs to its end is the first test's.)
#[tokio::test]
async fn a_sign_out_during_a_dropped_renewal_wins() {
    let _one = ONE_AT_A_TIME.lock().await;
    for (way, requests) in WAYS {
        let server = MockServer::start();
        personal_authz(&server);
        let answer = dropped_midway(&server, LIVE_TOKEN, personal_config(), way).await;
        // (As oauth::sign_out, without the device's keyring.)
        SESSION.renew(|| Config::default().save()).unwrap();
        answer.send(()).unwrap();
        renewal_saved(LIMIT).await;
        assert_eq!(server.requests_to(LIVE_TOKEN).len(), requests, "{way:?}");
        let after = server.saved_config().unwrap();
        assert_eq!(after.get_refresh_token(), None, "{way:?}: signed in again");
        assert!(
            after.get_skype_token().is_none() && after.get_graph_token().is_none(),
            "{way:?}: its tokens are back"
        );
    }
}

/// AC #4: on a runtime of several threads the renewal runs on another
/// thread than its test, with the test's sign-in and server all the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_renewal_on_another_thread_is_still_its_tests() {
    let _one = ONE_AT_A_TIME.lock().await;
    for (way, requests) in WAYS {
        let server = MockServer::start();
        personal_authz(&server);
        let answer = dropped_midway(&server, LIVE_TOKEN, personal_config(), way).await;
        answer.send(()).unwrap();
        renewal_saved(LIMIT).await;
        let last = format!("rt{}", requests - 1);
        assert_eq!(saved(&server), Some(last), "{way:?}");
    }
}

async fn panics() -> Result<bool> {
    panic!("a renewal's own panic")
}

/// A runtime that stops ends a renewal with an error that signs nobody out,
/// and one that panics panics in its caller; the lock is free after both.
#[test]
fn a_renewal_that_is_stopped_or_panics_frees_the_lock() {
    let _one = ONE_AT_A_TIME.blocking_lock();
    let runtime = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    };
    let stops = runtime();
    let one = stops.block_on(REFRESHING.lock());
    let stopped = {
        let _in = stops.enter();
        to_its_save(one, std::future::pending::<Result<bool>>())
    };
    drop(stops);
    runtime().block_on(async {
        let e = stopped.await.unwrap_err();
        assert!(format!("{e}").contains("the token renewal was stopped"));
        assert!(!crate::auth::spa::needs_renewal(&e), "it signs nobody out");
        let caller = tokio::spawn(to_its_save(REFRESHING.lock().await, panics()));
        assert!(caller.await.unwrap_err().is_panic());
        let free = tokio::time::timeout(LIMIT, REFRESHING.lock()).await;
        assert!(free.is_ok(), "the lock is free");
    });
}
