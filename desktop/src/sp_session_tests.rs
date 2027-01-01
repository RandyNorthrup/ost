// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! SharePoint's cookie for the web pages (sp_session.rs): what is taken from
//! NativeClient/Authenticate's answer, and the request against a local
//! stand-in.

use super::*;

const HOST: &str = "contoso.sharepoint.com";

#[test]
fn only_sharepoint_online_hosts_are_signed_in() {
    assert!(sharepoint_host("contoso.sharepoint.com"));
    assert!(sharepoint_host("contoso-my.sharepoint.com"));
    assert!(!sharepoint_host("sharepoint.com"));
    assert!(!sharepoint_host(".sharepoint.com"));
    assert!(!sharepoint_host("a.b.sharepoint.com"));
    assert!(!sharepoint_host("contoso.sharepoint.com.example"));
    assert!(!sharepoint_host("evil.example"));
}

#[test]
fn the_spoidcrl_cookie_is_taken_with_its_path_and_httponly() {
    let c = parse_set_cookie(
        "SPOIDCRL=77u/PD94bWwgdmVy+c2lv/bj0iMS4w; path=/; secure; HttpOnly; SameSite=None",
        "Contoso.SharePoint.com",
    )
    .unwrap();
    assert_eq!(c.name, COOKIE);
    assert_eq!(c.value, "77u/PD94bWwgdmVy+c2lv/bj0iMS4w");
    assert_eq!(c.host, HOST);
    assert_eq!(c.path, "/");
    assert!(c.http_only);
    let plain = parse_set_cookie("SPOIDCRL=abc; path=/sites/x", HOST).unwrap();
    assert_eq!(plain.path, "/sites/x");
    assert!(!plain.http_only);
}

#[test]
fn other_cookies_and_unsafe_or_spent_values_are_not_taken() {
    // Another cookie of the answer.
    assert!(parse_set_cookie("FedAuth=abc; path=/", HOST).is_none());
    // A value that would end the cookie or add a header line.
    assert!(parse_set_cookie("SPOIDCRL=a\"b; path=/", HOST).is_none());
    assert!(parse_set_cookie("SPOIDCRL=a\\b", HOST).is_none());
    assert!(parse_set_cookie("SPOIDCRL=a b", HOST).is_none());
    assert!(parse_set_cookie("SPOIDCRL=", HOST).is_none());
    assert!(parse_set_cookie(&format!("SPOIDCRL={}", "a".repeat(MAX_VALUE + 1)), HOST).is_none());
    // A deletion (Max-Age 0).
    assert!(parse_set_cookie("SPOIDCRL=abc; Max-Age=0", HOST).is_none());
    // A path that isn't one keeps the default.
    assert_eq!(
        parse_set_cookie("SPOIDCRL=abc; path=x", HOST).unwrap().path,
        "/"
    );
}

#[test]
fn the_cookie_is_never_printed() {
    let c = parse_set_cookie("SPOIDCRL=secretvalue; path=/", HOST).unwrap();
    let shown = format!("{c:?}");
    assert!(!shown.contains("secretvalue"), "{shown}");
    assert!(shown.contains(HOST));
}

/// One HTTP exchange on a local port: the request's head, then `answer`.
async fn serve_once(answer: &'static str) -> (String, tokio::task::JoinHandle<String>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let served = tokio::spawn(async move {
        let (mut s, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 8192];
        let n = s.read(&mut buf).await.unwrap();
        s.write_all(answer.as_bytes()).await.unwrap();
        String::from_utf8_lossy(&buf[..n]).into_owned()
    });
    (base, served)
}

#[tokio::test]
async fn native_client_authenticate_is_asked_with_the_bearer_token() {
    let (base, served) = serve_once(
        "HTTP/1.1 200 OK\r\nSet-Cookie: other=1; path=/\r\nSet-Cookie: SPOIDCRL=abc123; path=/; secure; HttpOnly\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    )
    .await;
    let http = reqwest::Client::new();
    let c = sign_in(&http, &base, HOST, "tok-123").await.unwrap();
    assert_eq!(
        (c.name.as_str(), c.value.as_str(), c.host.as_str()),
        (COOKIE, "abc123", HOST)
    );
    let head = served.await.unwrap();
    assert!(
        head.starts_with("POST /_api/SP.OAuth.NativeClient/Authenticate "),
        "{head}"
    );
    assert!(
        head.to_ascii_lowercase()
            .contains("authorization: bearer tok-123")
    );
}

#[tokio::test]
async fn a_refusal_or_an_answer_without_the_cookie_is_an_error() {
    let (base, _served) =
        serve_once("HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await;
    assert!(
        sign_in(&reqwest::Client::new(), &base, HOST, "t")
            .await
            .is_err()
    );
    let (base, _served) =
        serve_once("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
    assert!(
        sign_in(&reqwest::Client::new(), &base, HOST, "t")
            .await
            .is_err()
    );
    // Only a SharePoint host is asked at all.
    assert!(
        sign_in(
            &reqwest::Client::new(),
            "http://127.0.0.1:9",
            "evil.example",
            "t"
        )
        .await
        .is_err()
    );
}

/// SharePoint's cookies are fetched ahead only for a work account's
/// device-code session: a browser sign-in in OST has Microsoft's web
/// session, a personal account no SharePoint, and nobody signed in nothing.
#[test]
fn only_a_work_accounts_device_code_session_wants_them() {
    let config = |flow: Option<&str>, token: Option<&str>| teams_cli::config::Config {
        auth_flow: flow.map(str::to_string),
        refresh_token: token.map(str::to_string),
        ..Default::default()
    };
    assert_eq!(wanted_by(&config(None, Some("t"))).as_deref(), Some(""));
    assert_eq!(wanted_by(&config(None, None)), None);
    assert_eq!(
        wanted_by(&config(Some(teams_cli::auth::TEAMS_WEB_FLOW), Some("t"))),
        None
    );
    for personal in [
        teams_cli::auth::TEAMS_LIVE_FLOW,
        teams_cli::auth::TEAMS_LIVE_DEVICE_FLOW,
    ] {
        assert_eq!(wanted_by(&config(Some(personal), Some("t"))), None);
    }
}

/// The cookies are the window's own account's (TASK-1205): a fresh sign-in's
/// before anything was loaded for it, and once it was; never another
/// account's stored beside it, for which OST restarts.
#[test]
fn only_the_windows_own_account_wants_them() {
    use teams_cli::auth::pin;
    use teams_cli::identity::AccountIdentity;
    use teams_cli::test_support::{ME_OID, MockServer, signed_in_config};
    let server = MockServer::start();
    let ann = signed_in_config();
    let anns = ann.user_principal_name();
    assert!(anns.is_some());
    let mut bob = signed_in_config();
    let (bobs_oid, bobs) = ("99999999-8888-7777-6666-555555555555", "bob@contoso.com");
    bob.set_identity(AccountIdentity::work(
        bobs_oid,
        None,
        None,
        Some(bobs.into()),
    ));
    server.sign_in_with(ann.clone());
    pin::forget_for_tests();
    assert_eq!(wanted(), anns, "signed in, nothing loaded yet");
    assert!(pin::load_begins(Some(ME_OID), teams_cli::auth::sign_in()));
    assert_eq!(wanted(), anns, "loaded for it");
    server.sign_in_with(bob.clone());
    assert_eq!(wanted(), None, "another account's beside it");
    server.sign_in_with(ann);
    assert_eq!(wanted(), anns, "its own again");
    // The restart's process: nothing loaded, the new account stored.
    server.sign_in_with(bob);
    pin::forget_for_tests();
    assert_eq!(wanted().as_deref(), Some(bobs));
    pin::forget_for_tests();
}

#[test]
fn a_failed_fetch_is_tried_again_sooner_and_never_later_than_the_refresh() {
    let minutes = |n: u64| Duration::from_secs(n * 60);
    let waits: Vec<_> = (0..8).map(wait_after).collect();
    assert_eq!(waits[..5], [30, 1, 2, 4, 8].map(minutes));
    assert_eq!(waits[5..], [16, 30, 30].map(minutes));
    assert_eq!(wait_after(u32::MAX), REFRESH);
}

/// One host of two without its cookie is tried again as soon as when both
/// failed, and a whole answer ends that.
#[test]
fn a_host_left_out_is_tried_again_sooner_too() {
    assert_eq!(failed_after(0, 0), 0);
    assert_eq!(wait_after(failed_after(0, 1)), Duration::from_secs(60));
    assert_eq!(wait_after(failed_after(1, 1)), Duration::from_secs(120));
    assert_eq!(failed_after(3, 0), 0);
    assert_eq!(failed_after(u32::MAX, 2), u32::MAX);
}

/// The tenant's hosts are asked at once: one that takes long keeps no other's
/// cookie waiting, and one that fails is only counted.
#[tokio::test(start_paused = true)]
async fn a_slow_host_keeps_no_other_hosts_cookie_waiting() {
    let begun = tokio::time::Instant::now();
    let hosts = ["slow", "refuses", "quick"].map(|h| format!("{h}.sharepoint.com"));
    let fetch = |host: String| async move {
        let slow = host.starts_with("slow");
        tokio::time::sleep(Duration::from_secs(if slow { 25 } else { 1 })).await;
        anyhow::ensure!(!host.starts_with("refuses"), "refused");
        parse_set_cookie("SPOIDCRL=abc; path=/", &host).ok_or_else(|| anyhow::anyhow!("none"))
    };
    let mut came = Vec::new();
    let missing = hosts_cookies(hosts.to_vec(), fetch, |c| {
        came.push((c.host, begun.elapsed().as_secs()));
    })
    .await
    .unwrap();
    assert_eq!(missing, 1);
    let at = |host: &str, s| (format!("{host}.sharepoint.com"), s);
    assert_eq!(came, [at("quick", 1), at("slow", 25)]);

    let none = hosts_cookies(vec![hosts[1].clone()], fetch, |_| unreachable!()).await;
    assert!(none.is_err(), "no host signed in is an error");
}
