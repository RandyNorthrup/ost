// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Tokens in a window loaded for one account while another's sign-in is
//! stored (TASK-1205): none is minted, brokered or refreshed, and nothing
//! is sent; the other account's own sign-in goes through all the same.

use super::net_tests::{
    AUTHZ, AUTHZ_PERSONAL, LIVE_TOKEN, ONE_AT_A_TIME, WEB_TOKEN, WORK_TOKEN, jwt,
};
use super::*;
use crate::auth::pin::{self, AnotherAccount};
use crate::auth::spa::AnsweredForAnother;
use crate::test_support::{ME_OID, MockServer, Reply, TENANT, signed_in_config};
use serde_json::json;

const OTHER_OID: &str = "99999999-2222-3333-4444-555555555555";

/// `oid`'s sign-in, every token of it lapsed.
fn lapsed_of(oid: &str, flow: Option<&str>) -> Config {
    let mut c = signed_in_config();
    c.set_identity(crate::identity::AccountIdentity::work(
        oid,
        Some(TENANT.into()),
        None,
        None,
    ));
    c.auth_flow = flow.map(str::to_string);
    for t in [
        &mut c.access_token,
        &mut c.skype_token,
        &mut c.graph_token,
        &mut c.ic3_token,
        &mut c.recorder_token,
    ] {
        *t = Some(crate::auth::StoredToken {
            token: "old".into(),
            expires_at: Some(1),
        });
    }
    c
}

/// Every token address answers, so a request that went would succeed.
fn answers(server: &MockServer) {
    server.mint_tokens();
    server.json(
        "POST",
        AUTHZ,
        200,
        json!({"tokens": {"skypeToken": "new-skype", "expiresIn": 86399}}),
    );
    server.json(
        "POST",
        AUTHZ_PERSONAL,
        200,
        json!({"skypeToken": {"skypetoken": "p-skype", "expiresIn": 28799}}),
    );
}

#[tokio::test]
async fn no_token_of_another_account_is_minted_brokered_or_refreshed() {
    let _one = ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    answers(&server);
    server.sign_in();
    assert!(pin::load_begins(Some(ME_OID), 1));
    const SCOPE: &str = "https://outlook.office.com/.default";
    // The window's own account: minted.
    access_token_for(SCOPE).await.unwrap();
    let sent = server.requests().len();
    assert_eq!(sent, 1);

    for flow in [
        None,
        Some(super::super::TEAMS_WEB_FLOW),
        Some(super::super::TEAMS_LIVE_FLOW),
    ] {
        server.sign_in_with(lapsed_of(OTHER_OID, flow));
        let refused = [
            ("minted", access_token_for(SCOPE).await.map(|_| ())),
            ("minted anew", access_token_fresh(SCOPE).await.map(|_| ())),
            (
                "minted in turn",
                mint_rotating("s offline_access", "s", SESSION.current())
                    .await
                    .map(|_| ()),
            ),
            (
                "brokered",
                brokered_token("app", "https://app.example", "api://app/.default", None)
                    .await
                    .map(|_| ()),
            ),
            ("refreshed", refresh().await.map(|_| ())),
            ("renewed", refresh_expired().await.map(|_| ())),
        ];
        for (what, r) in refused {
            let e = r.expect_err(what);
            assert!(e.is::<AnotherAccount>(), "{flow:?} {what}: {e:#}");
        }
        assert_eq!(server.requests().len(), sent, "{flow:?}: nothing was sent");
        let kept = server.saved_config().unwrap();
        assert_eq!(kept.get_access_token().unwrap().token, "old", "{flow:?}");
    }
}

/// Stored while the window's own client waits for a refresh: what the wait
/// ends with is the same one error, and nothing is sent.
#[tokio::test]
async fn a_sign_in_stored_while_a_client_waits_is_refused_too() {
    let _one = ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    answers(&server);
    server.sign_in_with(lapsed_of(ME_OID, None));
    assert!(pin::load_begins(Some(ME_OID), 1));
    let refreshing = REFRESHING.lock().await;
    let mut client = std::pin::pin!(crate::api::client::TeamsClient::new());
    tokio::select! {
        biased;
        _ = &mut client => panic!("it waits for the refresh under way"),
        () = tokio::task::yield_now() => {}
    }
    server.sign_in_with(lapsed_of(OTHER_OID, None));
    drop(refreshing);
    let e = client.await.map(|_| ()).unwrap_err();
    assert!(e.is::<AnotherAccount>(), "{e:#}");
    assert!(server.requests().is_empty(), "nothing was sent");
}

/// The sign-in stored is read once for a request, through the check: a
/// second, unchecked read could be another account's.
#[test]
fn a_request_goes_by_the_sign_in_that_was_checked() {
    let oauth = include_str!("oauth.rs");
    let client = include_str!("../api/client.rs");
    for (src, name) in [
        (oauth, "async fn access_token_once("),
        (oauth, "async fn mint_rotating("),
        (oauth, "pub async fn refresh_expired("),
        (oauth, "pub async fn refresh("),
        (oauth, "async fn brokered_tokens_once("),
        (client, "    pub async fn new() -> Result<Self> {"),
    ] {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        let end = if name.starts_with(' ') {
            "\n    }\n"
        } else {
            "\n}\n"
        };
        let body = &src[at..at + src[at..].find(end).unwrap()];
        assert!(body.contains("Config::of_window()?"), "{name}");
        assert!(
            !body.contains("Config::load()") && !body.contains("Config::shared()"),
            "{name} reads it unchecked"
        );
    }
}

/// A token endpoint for a sign-in as `oid`: the code's token names the
/// account, each other scope gets one of its own.
fn token_endpoint_of(server: &MockServer, url: &str, oid: &str) {
    let named = jwt(json!({"oid": oid, "tid": TENANT, "name": "Other", "upn": "o@example.test"}));
    let id_token =
        jwt(json!({"oid": oid, "name": "Other", "preferred_username": "o@example.test"}));
    token_endpoint_with(server, url, named, id_token);
}

/// A token endpoint whose answer to the code is `named`, with `id_token`.
fn token_endpoint_with(server: &MockServer, url: &str, named: String, id_token: String) {
    server.on("POST", url, move |r| {
        let f: std::collections::HashMap<String, String> =
            url::form_urlencoded::parse(&r.body).into_owned().collect();
        let first = f["grant_type"] != "refresh_token";
        let token = if first { named.clone() } else { "minted".into() };
        Reply::json(
            200,
            json!({"access_token": token, "refresh_token": "rt", "id_token": id_token, "expires_in": 3599}),
        )
    });
}

/// Another account's sign-in in a window loaded for the first passes: it
/// takes its tokens from its own code. Every token is stored, and only then
/// the window's requests are refused.
#[tokio::test]
async fn another_accounts_own_sign_in_is_never_refused() {
    let _one = ONE_AT_A_TIME.lock().await;
    const PERSONAL_OID: &str = "00000000-0000-0000-0ca2-738c364862c6";
    for (what, oid) in [
        ("a device code", OTHER_OID),
        ("a browser's", OTHER_OID),
        ("a personal account's", PERSONAL_OID),
    ] {
        let server = MockServer::start();
        answers(&server);
        server.sign_in();
        assert!(pin::load_begins(Some(ME_OID), 1));
        let missing = match what {
            "a device code" => {
                server.json(
                    "POST",
                    "https://login.microsoftonline.com/common/oauth2/v2.0/devicecode",
                    200,
                    json!({
                        "device_code": "dc", "user_code": "ABC123",
                        "verification_uri": "https://microsoft.com/devicelogin",
                        "expires_in": 900, "interval": 1,
                    }),
                );
                token_endpoint_of(&server, WORK_TOKEN, oid);
                let pending = begin_sign_in().await.unwrap();
                finish_sign_in(pending).await
            }
            "a browser's" => {
                token_endpoint_of(&server, WEB_TOKEN, oid);
                let pending = crate::auth::spa::BrowserSignIn::new(None);
                finish_browser_sign_in(&pending, "code").await
            }
            _ => {
                token_endpoint_of(&server, LIVE_TOKEN, oid);
                let pending = crate::auth::spa::BrowserSignIn::personal(None);
                finish_browser_sign_in(&pending, "code").await
            }
        };
        let missing = missing.unwrap_or_else(|e| panic!("{what}: {e:#}"));
        assert!(missing.is_empty(), "{what}: {missing:?}");
        let saved = server.saved_config().unwrap();
        assert_eq!(saved.object_id().as_deref(), Some(oid), "{what}");
        assert!(saved.get_skype_token().is_some(), "{what}");
        assert!(saved.get_graph_token().is_some(), "{what}");
        // The window's own work now: refused, with nothing sent.
        let sent = server.requests().len();
        for r in [
            access_token_for("https://outlook.office.com/.default")
                .await
                .map(|_| ()),
            crate::api::client::TeamsClient::new().await.map(|_| ()),
        ] {
            let e = r.expect_err(what);
            assert!(e.is::<AnotherAccount>(), "{what}: {e:#}");
        }
        assert_eq!(server.requests().len(), sent, "{what}");
    }
}

/// A browser sign-in stored as `oid`'s (a personal account's when `oid` is
/// one's), with its sign-in name.
fn browser_sign_in_of(oid: &str) -> Config {
    let mut c = signed_in_config();
    let personal = oid.starts_with("00000000-0000-0000-");
    let me = if personal {
        let claims = json!({"oid": oid, "preferred_username": "me@example.test"});
        crate::identity::AccountIdentity::from_personal_id_token(&jwt(claims)).unwrap()
    } else {
        let upn = Some("me@example.test".into());
        crate::identity::AccountIdentity::work(oid, Some(TENANT.into()), None, upn)
    };
    c.set_identity(me);
    let flow = if personal {
        super::super::TEAMS_LIVE_FLOW
    } else {
        super::super::TEAMS_WEB_FLOW
    };
    c.auth_flow = Some(flow.into());
    c
}

/// What the page of `pending` asks Microsoft: its `prompt` and, if any, its
/// `login_hint`.
fn asks(pending: &crate::auth::spa::BrowserSignIn) -> (String, Option<String>) {
    let page = url::Url::parse(&pending.url).unwrap();
    let q = |k: &str| {
        let found = page.query_pairs().find(|(n, _)| n == k);
        found.map(|(_, v)| v.into_owned())
    };
    (q("prompt").unwrap(), q("login_hint"))
}

/// A silent renewal's answer for another account than its own is a failed
/// renewal: the code is redeemed (only its tokens say whose they are), and
/// then nothing more is asked with them or stored of them. Its own account's
/// renews; one that can't be told goes as before.
#[tokio::test]
async fn a_renewal_answered_for_another_account_stores_nothing() {
    let _one = ONE_AT_A_TIME.lock().await;
    const PERSONAL: &str = "00000000-0000-0000-0ca2-738c364862c6";
    const OTHER_PERSONAL: &str = "00000000-0000-0000-0ca2-738c364862c7";
    const OTHER_TENANT: &str = "99999999-aaaa-bbbb-cccc-555555555555";
    let work = |oid: &str, tenant: &str| jwt(json!({"oid": oid, "tid": tenant}));
    let id = |oid: &str| jwt(json!({"oid": oid}));
    let capitals = ME_OID.to_ascii_uppercase();
    let rows = [
        (
            "another",
            ME_OID,
            work(OTHER_OID, TENANT),
            id(OTHER_OID),
            false,
        ),
        (
            "another tenant's",
            ME_OID,
            work(ME_OID, OTHER_TENANT),
            id(ME_OID),
            false,
        ),
        (
            "another personal",
            PERSONAL,
            "x".into(),
            id(OTHER_PERSONAL),
            false,
        ),
        ("its own", ME_OID, work(&capitals, TENANT), id(ME_OID), true),
        ("its own personal", PERSONAL, "x".into(), id(PERSONAL), true),
        ("one not told", ME_OID, "x".into(), id(OTHER_OID), true),
    ];
    for (what, mine, named, id_token, renews) in rows {
        let server = MockServer::start();
        answers(&server);
        server.sign_in_with(browser_sign_in_of(mine));
        let url = if mine == PERSONAL {
            LIVE_TOKEN
        } else {
            WEB_TOKEN
        };
        token_endpoint_with(&server, url, named, id_token);
        let was = (session(), sign_in());

        let pending = begin_renewal().unwrap();
        assert_eq!(pending.is_personal(), mine == PERSONAL, "{what}");
        assert_eq!(
            asks(&pending),
            ("none".into(), Some("me@example.test".into())),
            "{what}"
        );
        let result = finish_browser_sign_in(&pending, "code").await;

        let saved = server.saved_config().unwrap();
        let kept = saved.get_refresh_token().as_deref() == Some("test-refresh");
        if renews {
            result.unwrap_or_else(|e| panic!("{what}: {e:#}"));
            assert!(!kept, "{what}: not stored");
            assert_ne!(session(), was.0, "{what}");
        } else {
            let e = result.expect_err(what);
            assert!(e.is::<AnsweredForAnother>(), "{what}: {e:#}");
            assert!(kept, "{what}: stored");
            assert_eq!(saved.object_id().as_deref(), Some(mine), "{what}");
            assert_eq!(saved.get_access_token().unwrap().token, "test-access");
            assert_eq!((session(), sign_in()), was, "{what}");
            assert_eq!(server.requests().len(), 1, "{what}: only the code's redeem");
        }
    }
}

/// Right after its refresh token was refused nothing of the account is
/// stored, not even whose it was: the renewal is still for it alone, asks
/// for it by name, and takes no other's answer. With nobody known to have
/// ended here, the window's account counts.
#[tokio::test]
async fn a_renewal_after_a_refused_refresh_token_is_for_the_same_account() {
    let _one = ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    answers(&server);
    let _ = take_sign_in_refused();
    let refused = |server: &MockServer| {
        let answer = json!({"error": "invalid_grant", "error_description": "AADSTS700084: ended"});
        server.json("POST", WEB_TOKEN, 400, answer);
    };
    let me = Some("me@example.test".to_string());

    // Before anything was loaded (the start's read met the refusal).
    server.sign_in_with(browser_sign_in_of(ME_OID));
    refused(&server);
    refresh().await.unwrap_err();
    assert!(take_sign_in_refused());
    let left = server.saved_config().unwrap();
    assert!(left.object_id().is_none() && left.get_refresh_token().is_none());

    let pending = begin_renewal().unwrap();
    assert_eq!(asks(&pending), ("none".into(), me.clone()));
    token_endpoint_of(&server, WEB_TOKEN, OTHER_OID);
    let e = finish_browser_sign_in(&pending, "code").await.unwrap_err();
    assert!(e.is::<AnsweredForAnother>(), "{e:#}");
    let left = server.saved_config().unwrap();
    assert!(left.object_id().is_none() && left.get_refresh_token().is_none());

    // The next try is for the same one, and its own answer signs it in.
    let pending = begin_renewal().unwrap();
    assert_eq!(asks(&pending), ("none".into(), me));
    token_endpoint_of(&server, WEB_TOKEN, ME_OID);
    finish_browser_sign_in(&pending, "code").await.unwrap();
    let saved = server.saved_config().unwrap();
    assert_eq!(saved.object_id().as_deref(), Some(ME_OID));

    // That sign-in ended the wait: whoever ended before counts no more. The
    // window's account does, by its object ID.
    let mut untold = browser_sign_in_of(ME_OID);
    untold.identity = None;
    server.sign_in_with(untold);
    let pending = begin_renewal().unwrap();
    assert_eq!(asks(&pending), ("none".into(), None));
    let other = crate::identity::AccountIdentity::work(OTHER_OID, None, None, None);
    assert_eq!(pending.answered_for(Some(&other)), Ok(()));
    assert!(pin::load_begins(Some(ME_OID), 1));
    let pending = begin_renewal().unwrap();
    assert_eq!(pending.answered_for(Some(&other)), Err(AnsweredForAnother));
}
