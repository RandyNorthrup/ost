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
