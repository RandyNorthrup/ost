// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The identity broker's sign-in (web_sso.rs) against stand-ins answered
//! over a private D-Bus connection (a socket pair, no bus daemon): a bus
//! with or without the broker, and brokers answering as 2.0.1 and 3.x do.

use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A stand-in cookie (the real one is a signed JWT, about 2.5 KB).
const COOKIE: &str = "header.payload.signature";
const UPN: &str = "pat@contoso.example";

/// The session bus's own answers about the broker.
struct FakeBus {
    /// The broker is startable (in ListActivatableNames).
    startable: bool,
}

#[zbus::interface(name = "org.freedesktop.DBus")]
impl FakeBus {
    #[zbus(name = "NameHasOwner")]
    fn name_has_owner(&self, _name: &str) -> bool {
        false
    }

    #[zbus(name = "ListActivatableNames")]
    fn list_activatable_names(&self) -> Vec<String> {
        let mut names = vec!["org.freedesktop.Notifications".to_owned()];
        if self.startable {
            names.push(BROKER.to_owned());
        }
        names
    }
}

#[derive(Clone, Copy)]
enum Shape {
    /// 2.0.1: ssoUrl beside authParameters, cookieName/cookieContent.
    V201,
    /// 3.x (as 3.0.2 answered on 2026-12-13): ssoUrl inside
    /// authParameters, cookieItems[].
    V3,
    /// An error object, as the broker answers one.
    Refuses,
}

/// A broker that counts the calls it gets. As broker 3.0.2 does, it lists
/// the device's accounts to Edge's client only (unless `teams_too`).
struct FakeBroker {
    shape: Shape,
    calls: Arc<AtomicUsize>,
    accounts: Vec<&'static str>,
    teams_too: bool,
}

fn error(context: &str) -> String {
    json!({ "error": { "context": context, "errorCode": 0, "status": 0, "subStatus": 0, "tag": 507_331_778 }, "telemetry": {} })
        .to_string()
}

#[zbus::interface(name = "com.microsoft.identity.Broker1")]
impl FakeBroker {
    #[zbus(name = "getAccounts")]
    fn get_accounts(&self, protocol: &str, _correlation: &str, request: &str) -> String {
        self.calls.fetch_add(1, Ordering::SeqCst);
        assert_eq!(protocol, "0.0");
        let r: Value = serde_json::from_str(request).unwrap();
        assert!(CLIENTS.contains(&r["clientId"].as_str().unwrap()));
        if r["clientId"] == CLIENTS[0] && !self.teams_too {
            return json!({ "accounts": [], "telemetry": {} }).to_string();
        }
        let accounts: Vec<Value> = self
            .accounts
            .iter()
            .map(|u| json!({ "username": u, "homeAccountId": "home", "realm": "tenant", "environment": "login.microsoftonline.com" }))
            .collect();
        json!({ "accounts": accounts, "telemetry": {} }).to_string()
    }

    #[zbus(name = "acquirePrtSsoCookie")]
    fn acquire_prt_sso_cookie(&self, protocol: &str, _correlation: &str, request: &str) -> String {
        self.calls.fetch_add(1, Ordering::SeqCst);
        assert_eq!(protocol, "0.0");
        let r: Value = serde_json::from_str(request).unwrap();
        assert_eq!(r["account"]["username"], r["authParameters"]["username"]);
        match self.shape {
            Shape::V201 => {
                if r["ssoUrl"].as_str().is_none() {
                    return error("no sso url");
                }
                json!({ "cookieName": "x-ms-RefreshTokenCredential", "cookieContent": COOKIE })
                    .to_string()
            }
            Shape::V3 => {
                if r["authParameters"]["ssoUrl"].as_str().is_none() {
                    return error("Cannot generate a sso cookie code if no sso url was provided");
                }
                json!({ "account": r["account"], "cookieItems": [{ "cookieName": "x-ms-RefreshTokenCredential", "cookieContent": COOKIE }], "telemetry": {} })
                    .to_string()
            }
            Shape::Refuses => error("Something about (pii) the user"),
        }
    }
}

/// A client connected to `broker`, and to the bus's own object if given.
async fn peer(bus: Option<FakeBus>, broker: FakeBroker) -> (zbus::Connection, zbus::Connection) {
    let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
    let guid = zbus::Guid::generate();
    let server = async {
        let mut builder = zbus::connection::Builder::unix_stream(b)
            .server(guid)
            .p2p()
            .serve_at(BROKER_PATH, broker);
        if let Some(bus) = bus {
            builder = builder.serve_at("/org/freedesktop/DBus", bus);
        }
        builder.build().await.unwrap()
    };
    let client = async {
        zbus::connection::Builder::unix_stream(a)
            .p2p()
            .build()
            .await
            .unwrap()
    };
    futures::join!(client, server)
}

fn broker(shape: Shape, accounts: Vec<&'static str>) -> (FakeBroker, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    (
        FakeBroker {
            shape,
            calls: calls.clone(),
            accounts,
            teams_too: false,
        },
        calls,
    )
}

#[tokio::test]
async fn without_the_broker_nothing_is_asked_and_nothing_changes() {
    let (fake, calls) = broker(Shape::V3, vec![UPN]);
    let (client, _server) = peer(Some(FakeBus { startable: false }), fake).await;
    let look = look_on(&client, None, Some(UPN)).await;
    assert!(look.is_none(), "no broker on the bus: no look");
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "the broker is never called"
    );
    // The refresher stops for good: no header, no plugin, no retry.
    assert_eq!(step(look), Step::Stop);
}

#[tokio::test]
async fn a_bus_that_cannot_say_counts_as_no_broker_without_an_error() {
    // No org.freedesktop.DBus object at all: its calls fail, quietly.
    let (fake, calls) = broker(Shape::V3, vec![UPN]);
    let (client, _server) = peer(None, fake).await;
    assert!(!broker_on_bus(&client).await);
    assert!(look_on(&client, None, Some(UPN)).await.is_none());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn broker_3x_gives_the_header_from_cookie_items() {
    let (fake, calls) = broker(
        Shape::V3,
        vec!["someone@contoso.example", "Pat@Contoso.example"],
    );
    let (client, _server) = peer(Some(FakeBus { startable: true }), fake).await;
    let header = look_on(&client, None, Some(UPN)).await.unwrap().unwrap();
    assert_eq!(header.name, HEADER);
    assert_eq!(header.value, COOKIE);
    // getAccounts as Teams desktop (no account), as Edge, then the cookie.
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    // (A cookie with no times stays its ten minutes: the next one comes
    // before then.)
    assert_eq!(
        step(Some(Ok(header.clone()))),
        Step::Enable(header, REFRESH - REFRESH_AHEAD)
    );
}

#[tokio::test]
async fn a_broker_that_lists_the_account_to_teams_desktop_is_asked_as_it() {
    let (mut fake, calls) = broker(Shape::V3, vec![UPN]);
    fake.teams_too = true;
    let (client, _server) = peer(Some(FakeBus { startable: true }), fake).await;
    assert!(look_on(&client, None, Some(UPN)).await.unwrap().is_ok());
    // getAccounts and the cookie, both as Teams desktop.
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn broker_2_0_1_gives_the_header_from_its_top_level() {
    let (fake, _calls) = broker(Shape::V201, vec![UPN]);
    let (client, _server) = peer(Some(FakeBus { startable: true }), fake).await;
    let header = look_on(&client, None, Some(UPN)).await.unwrap().unwrap();
    assert_eq!(
        (header.name.as_str(), header.value.as_str()),
        (HEADER, COOKIE)
    );
}

#[tokio::test]
async fn the_first_sign_in_takes_the_devices_only_account() {
    let (fake, _calls) = broker(Shape::V3, vec![UPN]);
    let (client, _server) = peer(Some(FakeBus { startable: true }), fake).await;
    assert!(look_on(&client, None, None).await.unwrap().is_ok());
}

#[tokio::test]
async fn another_users_device_gives_no_header() {
    let (fake, calls) = broker(Shape::V3, vec!["someone@contoso.example"]);
    let (client, _server) = peer(Some(FakeBus { startable: true }), fake).await;
    let look = look_on(&client, None, Some(UPN)).await;
    assert_eq!(look, Some(Err(BrokerFailure::NoAccount)));
    assert_eq!(calls.load(Ordering::SeqCst), 2, "no cookie is asked for");
    assert_eq!(step(look), Step::Disable(REFRESH));
}

#[tokio::test]
async fn a_refusal_keeps_the_status_and_tag_but_not_the_context() {
    let (fake, _calls) = broker(Shape::Refuses, vec![UPN]);
    let (client, _server) = peer(Some(FakeBus { startable: true }), fake).await;
    let failure = look_on(&client, None, Some(UPN))
        .await
        .unwrap()
        .unwrap_err();
    assert_eq!(
        failure,
        BrokerFailure::Refused {
            status: 0,
            tag: "507331778".to_owned()
        }
    );
    assert!(!failure.to_string().contains("pii"));
    assert_eq!(step(Some(Err(failure))), Step::Disable(RETRY));
}

#[test]
fn the_cookie_request_carries_sso_url_for_both_broker_shapes() {
    let account = json!({ "username": UPN, "homeAccountId": "home" });
    let r: Value = serde_json::from_str(&cookie_request(CLIENTS[1], &account)).unwrap();
    assert_eq!(r["authParameters"]["clientId"], CLIENTS[1]);
    assert_eq!(r["ssoUrl"], SSO_URL);
    assert_eq!(r["authParameters"]["ssoUrl"], SSO_URL);
    assert_eq!(r["authParameters"]["authorizationType"], 8);
    assert_eq!(r["authParameters"]["username"], UPN);
    assert_eq!(r["account"], account);
    assert_eq!(r["mamEnrollment"], false);
}

#[test]
fn accounts_are_matched_by_address_in_any_case() {
    let two = json!({ "accounts": [{ "username": "A@x.example" }, { "username": "b@x.example" }] })
        .to_string();
    assert_eq!(
        pick_account(&two, Some("a@X.example")).unwrap()["username"],
        "A@x.example"
    );
    assert_eq!(pick_account(&two, None), Err(BrokerFailure::NoAccount));
    assert_eq!(
        pick_account(&two, Some("c@x.example")),
        Err(BrokerFailure::NoAccount)
    );
    let none = json!({ "accounts": [] }).to_string();
    assert_eq!(pick_account(&none, None), Err(BrokerFailure::NoAccount));
    assert!(matches!(
        pick_account("not json", None),
        Err(BrokerFailure::Malformed(_))
    ));
}

#[test]
fn only_a_prt_header_of_jwt_characters_is_taken() {
    let item = |name: &str, value: &str| {
        json!({ "cookieItems": [{ "cookieName": name, "cookieContent": value }] }).to_string()
    };
    assert!(parse_cookie(&item(HEADER, COOKIE)).is_ok());
    // Another header, a value that would add a line, one too long, none.
    assert!(parse_cookie(&item("Cookie", COOKIE)).is_err());
    assert!(parse_cookie(&item(HEADER, "a.b.c\r\nX-Other: 1")).is_err());
    assert!(parse_cookie(&item(HEADER, &"a".repeat(MAX_COOKIE + 1))).is_err());
    assert!(parse_cookie(&item(HEADER, "")).is_err());
    assert!(parse_cookie(&json!({ "cookieItems": [] }).to_string()).is_err());
}

#[test]
fn the_header_is_never_printed() {
    let header =
        parse_cookie(&json!({ "cookieName": HEADER, "cookieContent": COOKIE }).to_string())
            .unwrap();
    let shown = format!("{header:?}");
    assert!(!shown.contains(COOKIE), "{shown}");
    assert!(shown.contains(HEADER));
}

#[test]
fn the_plugin_is_found_in_the_packages_private_folder_or_beside_the_binary() {
    let root = std::env::temp_dir().join(format!("ost-websso-{}", uuid::Uuid::new_v4()));
    let bin = root.join("usr/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let exe = bin.join("ost-desktop");
    // None installed: no plugin, so OST never looks for the broker.
    assert_eq!(plugin_beside(&exe), None);
    // A cargo build: beside the binary.
    std::fs::write(bin.join(PLUGIN_FILE), b"").unwrap();
    assert_eq!(plugin_beside(&exe), Some(bin.join(PLUGIN_FILE)));
    // The package's private folder comes first: lib, then lib64 (Fedora, openSUSE).
    for lib in ["usr/lib64/ost-desktop", "usr/lib/ost-desktop"] {
        let dir = root.join(lib);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PLUGIN_FILE), b"").unwrap();
        assert_eq!(plugin_beside(&exe), Some(dir.join(PLUGIN_FILE)));
    }
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_refresher_follows_the_account_the_sign_in_names() {
    // Started before the first sign-in: no account.
    assert_eq!(
        start_decision(false, None, ""),
        Start::Restart { drop_header: false }
    );
    assert_eq!(start_decision(true, Some(""), ""), Start::Keep);
    // The sign-in names the account: it starts again for it, and the
    // header it chose without one goes (Codex).
    assert_eq!(
        start_decision(true, Some(""), "ann@contoso.com"),
        Start::Restart { drop_header: true }
    );
    assert_eq!(
        start_decision(true, Some("ann@contoso.com"), "ann@contoso.com"),
        Start::Keep
    );
    // Another account later: the same.
    assert_eq!(
        start_decision(true, Some("ann@contoso.com"), "bob@contoso.com"),
        Start::Restart { drop_header: true }
    );
    // A refresher that stopped (the broker went away) starts again.
    assert_eq!(
        start_decision(false, Some("ann@contoso.com"), "ann@contoso.com"),
        Start::Restart { drop_header: false }
    );
}

/// Signing out takes the credential out of every profile: Main.qml's
/// sign-in watcher calls WebSso.signedOut when the account signs out
/// (--websso-redirect-test proves the plugin then sends none).
#[test]
fn signing_out_takes_the_credential_out() {
    let main = include_str!("../qml/Main.qml");
    let watcher = &main[main.find("property Connections ssoAccount").unwrap()..];
    let watcher = &watcher[..watcher.find("\n        }\n").unwrap()];
    assert!(watcher.contains("else webAppsProfile.sso.signedOut()"));
    let src = include_str!("web_sso.rs");
    let body = &src[src.find("fn signed_out(self: Pin<&mut Self>)").unwrap()..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    assert!(body.contains("t.abort()") && body.contains("ost_websso_disable()"));
    // SharePoint's cookies too (issue #402): its refresher, what it still
    // brings, and what the profiles hold (--websso-redirect-test: the
    // servers then see none).
    assert!(body.contains("s.signed_in = false;") && body.contains("stop_sharepoint(&mut s);"));
    let stop = &src[src.find("fn stop_sharepoint(").unwrap()..];
    let stop = &stop[..stop.find("\n}\n").unwrap()];
    assert!(stop.contains("task.abort()") && stop.contains("ost_websso_clear_site_cookies()"));
    assert!(stop.contains("SHAREPOINT_GENERATION.fetch_add(1, Ordering::SeqCst)"));
}

/// SharePoint's cookies follow the account: kept while it is the same, taken
/// out when nobody's are wanted, and fetched anew for another account or
/// after the refresher ended.
#[test]
fn sharepoints_cookies_follow_the_account() {
    use SharePoint::{Keep, Start, Stop};
    let (ann, bob) = (Some("ann@contoso.com"), Some("bob@contoso.com"));
    assert_eq!(sharepoint_decision(None, None), Keep);
    assert_eq!(sharepoint_decision(None, ann), Start);
    assert_eq!(sharepoint_decision(ann, ann), Keep);
    assert_eq!(sharepoint_decision(ann, bob), Start);
    assert_eq!(sharepoint_decision(ann, None), Stop);
}

/// A refused sign-in (Backend::refused) signs OST out while its tokens stay
/// in the config until the restart, and the sign-in page then looks for the
/// broker again: that starts no fetch for the refused account. Once somebody
/// is signed in, the next look does.
#[tokio::test]
async fn a_refused_sign_ins_tokens_sign_no_page_in() {
    let mut s = Shared {
        broker: None,
        upn: None,
        task: None,
        sharepoint: None,
        signed_in: false,
    };
    let begun = AtomicUsize::new(0);
    let look = |s: &mut Shared, signed_in: bool| {
        let did = follow_sharepoint(
            s,
            signed_in,
            || Some(UPN.to_owned()),
            |_| {
                begun.fetch_add(1, Ordering::SeqCst);
                tokio::spawn(std::future::pending::<()>()).abort_handle()
            },
        );
        let begun = begun.load(Ordering::SeqCst);
        (begun, s.sharepoint.is_some(), pages_wait(did))
    };
    // (Last: whether a SharePoint page that opens now waits; None: as before.)
    assert_eq!(look(&mut s, true), (1, true, Some(true)));
    assert_eq!(
        look(&mut s, true),
        (1, true, None),
        "the same account: kept, and no page waits again for its next fetch"
    );
    // Refused: signed_out(), then the sign-in page's prepare().
    s.signed_in = false;
    stop_sharepoint(&mut s);
    assert_eq!(
        look(&mut s, false),
        (1, false, None),
        "signed out: nothing starts"
    );
    assert!(!s.signed_in);
    assert_eq!(look(&mut s, true), (2, true, Some(true)), "signed in again");
    // (Said to be signed out without signed_out(): it stops too.)
    assert_eq!(look(&mut s, false), (2, false, Some(false)));

    // What the pages say, and signing one page in asks the same.
    let main = include_str!("../qml/Main.qml");
    assert!(main.contains("s.prepare(backend.userMail, backend.signedIn); return s }"));
    let src = include_str!("web_sso.rs");
    let body = &src[src
        .find("    unsafe fn sign_in_share_point(\n        self: Pin<&mut Self>")
        .unwrap()..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    let check = body.find("|| !shared().signed_in").unwrap();
    assert!(check < body.find("tenant_cookie(").unwrap());
}

/// Each way a SharePoint cookie reaches the profiles checks that the account
/// is still the one it was fetched for.
#[test]
fn an_older_sharepoint_cookie_is_let_go() {
    let src = include_str!("web_sso.rs");
    let at = src.find("fn set_site_cookie(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n}\n").unwrap()];
    let check = body
        .find("if SHAREPOINT_GENERATION.load(Ordering::SeqCst) != generation {")
        .unwrap();
    assert!(check < body.find("ost_websso_set_site_cookie(").unwrap());
    // (Its declaration and this one call.)
    assert_eq!(src.matches("ost_websso_set_site_cookie(").count(), 2);
}

/// The pages waiting for the first fetch are let go when it takes longer than
/// their wait, once, and the fetch goes on; one that's over in time, or that
/// fails, calls nothing.
#[tokio::test(start_paused = true)]
async fn a_slow_fetch_lets_the_pages_go_and_goes_on() {
    let begun = tokio::time::Instant::now();
    let slow = async {
        tokio::time::sleep(PAGE_WAIT * 3).await;
        "its cookies"
    };
    let mut let_go = Vec::new();
    let got = let_go_after(PAGE_WAIT, slow, || let_go.push(begun.elapsed())).await;
    assert_eq!(got, "its cookies");
    assert_eq!(let_go.len(), 1);
    assert!(let_go[0] >= PAGE_WAIT && let_go[0] < PAGE_WAIT * 2);
    assert!(begun.elapsed() >= PAGE_WAIT * 3, "the fetch went on");

    let quick = async {
        tokio::time::sleep(PAGE_WAIT / 2).await;
        Err::<(), _>("refused")
    };
    let got = let_go_after(PAGE_WAIT, quick, || let_go.clear()).await;
    assert_eq!(got, Err("refused"));
    assert_eq!(let_go.len(), 1);
}

/// The pages are let go after the cookies are set (both queued to the UI
/// thread, in this order), whatever the fetch brought, and only by the
/// refresher that is still the current one. Signing out lets them go too.
#[test]
fn the_waiting_pages_load_after_the_cookies_are_set() {
    let src = include_str!("web_sso.rs");
    let at = src.find("async fn sharepoint(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n}\n").unwrap()];
    let let_go = body.find("this.set_share_point_pending(false)").unwrap();
    let current = body
        .find("if SHAREPOINT_GENERATION.load(Ordering::SeqCst) == generation {")
        .unwrap();
    assert!(current < let_go);
    let set = body.find("set_site_cookie(&c, generation);").unwrap();
    let after = body.find("if pages_load().is_err() {").unwrap();
    assert!(set < after);
    assert!(after < body.find("tokio::time::sleep(").unwrap());

    for (start, says) in [
        ("    fn prepare(mut self:", "self.hold_share_point(did);"),
        (
            "    unsafe fn attach(\n        self:",
            "self.hold_share_point(did);",
        ),
        (
            "    fn signed_out(self: Pin<&mut Self>) {",
            "self.hold_share_point(SharePoint::Stop);",
        ),
    ] {
        let body = &src[src.find(start).expect(start)..];
        let body = &body[..body.find("\n    }\n").unwrap()];
        assert!(body.contains(says), "{start}");
    }
}

/// The cookie stays in the store until its own expiry, never past
/// COOKIE_LIFETIME, and not at all once expired (its claims read only for
/// the times).
#[test]
fn the_cookie_stays_only_as_long_as_it_is_good() {
    use base64::Engine;
    let jwt = |claims: serde_json::Value| {
        let e = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        format!(
            "{}.{}.sig",
            e.encode("{\"alg\":\"HS256\"}"),
            e.encode(claims.to_string())
        )
    };
    let now = 1_800_000_000;
    let cap = COOKIE_LIFETIME;
    assert_eq!(
        cookie_lifetime(&jwt(serde_json::json!({ "exp": now + 120 })), now),
        Some(Duration::from_secs(120))
    );
    assert_eq!(
        cookie_lifetime(&jwt(serde_json::json!({ "exp": now + 99_999 })), now),
        Some(cap)
    );
    assert_eq!(
        cookie_lifetime(&jwt(serde_json::json!({ "iat": now - 60 })), now),
        Some(cap - Duration::from_secs(60))
    );
    assert_eq!(
        cookie_lifetime(&jwt(serde_json::json!({ "request_nonce": "n" })), now),
        Some(cap)
    );
    assert_eq!(
        cookie_lifetime(&jwt(serde_json::json!({ "exp": now - 1 })), now),
        None
    );
    assert_eq!(cookie_lifetime("not-a-jwt", now), Some(cap));
}

/// The next cookie is fetched before this one leaves the store, with time
/// for the broker's calls, never after a fixed ten minutes when it has
/// less (Codex).
#[test]
fn the_next_cookie_comes_before_this_one_goes() {
    use base64::Engine;
    let jwt = |claims: serde_json::Value| {
        let e = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        format!(
            "{}.{}.sig",
            e.encode("{\"alg\":\"HS256\"}"),
            e.encode(claims.to_string())
        )
    };
    let now = 1_800_000_000;
    let secs = Duration::from_secs;
    // Two minutes left: fetched 30 s before they're up.
    assert_eq!(
        refresh_wait(&jwt(json!({ "exp": now + 120 })), now),
        secs(90)
    );
    // Issued 9 min 40 s ago (its ten minutes nearly up): soon, not never.
    assert_eq!(
        refresh_wait(&jwt(json!({ "iat": now - 580 })), now),
        REFRESH_MIN
    );
    // A fresh one: before its ten minutes are up.
    assert_eq!(
        refresh_wait(&jwt(json!({ "iat": now })), now),
        REFRESH - REFRESH_AHEAD
    );
    assert!(refresh_wait(&jwt(json!({ "exp": now + 99_999 })), now) <= REFRESH);
    // Already expired: looked for again after RETRY.
    assert_eq!(refresh_wait(&jwt(json!({ "exp": now - 1 })), now), RETRY);
    // And the refresher waits that long.
    let header = SsoHeader {
        name: HEADER.to_owned(),
        value: jwt(json!({ "exp": now + 120 })),
    };
    assert_eq!(
        step_at(Some(Ok(header.clone())), now),
        Step::Enable(header, secs(90))
    );
}

/// What an older refresher queued (a cookie, or taking it out) is let go
/// once another one starts or the account signs out (Codex).
#[test]
fn an_older_refreshers_results_are_let_go() {
    let src = include_str!("web_sso.rs");
    let at = src.find("async fn refresh(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n}\n").unwrap()];
    // Each queued plugin change checks the generation first.
    assert_eq!(
        body.matches("if current_generation(generation) {").count(),
        3
    );
    assert_eq!(
        body.matches("ost_websso_disable()").count() + body.matches("enable(&header)").count(),
        3
    );
    let at = src.find("fn signed_out(self: Pin<&mut Self>)").unwrap();
    assert!(src[at..at + 300].contains("GENERATION.fetch_add(1, Ordering::SeqCst);"));
    let at = src.find("fn start(thread").unwrap();
    let start = &src[at..];
    let start = &start[..start.find("\n}\n").unwrap()];
    assert!(start.contains("let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;"));
    assert!(start.contains(".spawn(refresh(thread, upn, generation))"));
    let now = GENERATION.load(Ordering::SeqCst);
    assert!(current_generation(now));
    assert!(!current_generation(now.wrapping_sub(1)));
}

/// The refresher waits for its next fetch, or less: as soon as a sign-in
/// used the cookie, so the next sign-in gets a fresh one (Codex).
#[tokio::test(start_paused = true)]
async fn the_refresher_fetches_again_once_the_cookie_was_used() {
    let start = tokio::time::Instant::now();
    let mut asked = 0;
    let used = wait_or_used(COOKIE_LIFETIME, Duration::from_secs(2), || {
        asked += 1;
        asked == 3
    })
    .await;
    assert!(used);
    assert_eq!(start.elapsed(), Duration::from_secs(6));
    // Unused, it waits the whole time.
    let start = tokio::time::Instant::now();
    assert!(!wait_or_used(Duration::from_secs(10), Duration::from_secs(2), || false).await);
    assert_eq!(start.elapsed(), Duration::from_secs(10));
}

/// The 6.11 cookie policy (session cookies off disk) is set as the profile
/// is held, when it's made, before any page of it loads; never later by the
/// plugin, where changing it would reset the network context under a
/// sign-in already loading (Codex).
#[test]
fn the_cookie_policy_is_set_before_any_page_loads() {
    let core = include_str!("webengine.cpp");
    let at = core
        .find("extern \"C\" void ost_websso_hold(void *profile) noexcept")
        .unwrap();
    let hold = &core[at..];
    let hold = &hold[..hold.find("\n}\n").unwrap()];
    let policy = hold.find("onlyPersistentCookies(p);").unwrap();
    assert!(policy < hold.find("webSsoAttach(p);").unwrap());
    let at = core
        .find("void onlyPersistentCookies(QObject *profile)")
        .unwrap();
    let f = &core[at..];
    let f = &f[..f.find("\n}\n").unwrap()];
    assert!(f.contains("keyToValue(\"OnlyPersistentCookies\", &has)"));
    assert!(f.contains("policy.read(profile).toInt() != allow"));
    let plugin = include_str!("websso_plugin.cpp");
    assert!(!plugin.contains("setPersistentCookiesPolicy"));
    // The profile is held as it's made, before a view takes it.
    let qml = include_str!("../qml/WebProfile.qml");
    assert!(qml.contains(
        "wp.sso.attach(p, wp.backend.userMail, wp.backend.signedIn)\n        return p\n"
    ));
}
