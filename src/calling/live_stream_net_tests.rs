// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The stream proxy's upstream requests against the local HTTPS test
//! server, and its loopback server.

use super::*;
use crate::net::public_ip;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const KEY: &str = "https://euno.keys.ml.teams.microsoft.com/v3/hlskeydelivery/s/get-key/k1";
const PREFIX: &str = "/proxy/secret";

fn state(auth: ProxyAuth) -> ProxyState {
    ProxyState {
        http: crate::auth::token_hosts::http_client(),
        urls: Default::default(),
        auth,
        served: Default::default(),
    }
}

#[tokio::test]
async fn a_town_halls_playlist_comes_back_rewritten_and_only_keys_carry_the_token() {
    let server = MockServer::start();
    server.on("GET", "https://cdn.example/live/master.m3u8", |_| {
        Reply::bytes(
            200,
            "application/vnd.apple.mpegurl",
            format!(
                "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"{KEY}\",IV=0x1\n#EXT-X-STREAM-INF:BANDWIDTH=1\nv1/index.m3u8\n\nseg-1.ts\n"
            )
            .into_bytes(),
        )
    });
    server.on("GET", KEY, |_| {
        Reply::bytes(200, "application/octet-stream", vec![1, 2, 3])
    });
    server.on("GET", "https://cdn.example/live/seg-1.ts", |_| {
        Reply::bytes(200, "video/mp2t", vec![0x47, 0, 1])
    });
    let st = state(ProxyAuth::Key("key-token".into()));
    let (ctype, body) = fetch(&st, "https://cdn.example/live/master.m3u8", PREFIX)
        .await
        .unwrap();
    assert_eq!(ctype, "application/vnd.apple.mpegurl");
    let text = String::from_utf8(body).unwrap();
    assert_eq!(
        text,
        format!(
            "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"{PREFIX}/0.bin\",IV=0x1\n#EXT-X-STREAM-INF:BANDWIDTH=1\n{PREFIX}/1.m3u8\n\n{PREFIX}/2.ts\n"
        )
    );
    assert_eq!(
        *st.urls.lock().unwrap(),
        [
            KEY.to_string(),
            "https://cdn.example/live/v1/index.m3u8".to_string(),
            "https://cdn.example/live/seg-1.ts".to_string(),
        ]
    );
    // The playlist itself went without the token.
    let sent = server.requests_to("https://cdn.example/live/master.m3u8");
    assert_eq!(sent[0].header("authorization"), None);

    let (_, key) = fetch(&st, KEY, PREFIX).await.unwrap();
    assert_eq!(key, [1, 2, 3]);
    // The bare token, as Teams' player sends it.
    assert_eq!(
        server.requests_to(KEY)[0].header("authorization"),
        Some("key-token")
    );
    let (ctype, seg) = fetch(&st, "https://cdn.example/live/seg-1.ts", PREFIX)
        .await
        .unwrap();
    assert_eq!((ctype.as_str(), seg), ("video/mp2t", vec![0x47, 0, 1]));
    assert_eq!(
        server.requests_to("https://cdn.example/live/seg-1.ts")[0].header("authorization"),
        None
    );
    // Registering the same address again reuses its slot.
    assert_eq!(st.register(KEY.into(), PREFIX), format!("{PREFIX}/0.bin"));

    // Without a token, keys go bare too.
    let bare = state(ProxyAuth::Key(String::new()));
    fetch(&bare, KEY, PREFIX).await.unwrap();
    assert_eq!(server.requests_to(KEY)[1].header("authorization"), None);
}

#[tokio::test]
async fn upstream_failures_and_untyped_playlists() {
    let server = MockServer::start();
    server.on("GET", "https://cdn.example/gone.ts", |_| Reply::status(404));
    // No playlist content type or extension, but a playlist's first line.
    server.on("GET", "https://cdn.example/variant", |_| {
        Reply::bytes(200, "text/plain", b"#EXTM3U\nseg.ts\n".to_vec())
    });
    server.on("GET", "https://cdn.example/raw", |_| Reply {
        status: 200,
        headers: Vec::new(),
        body: vec![9, 9],
    });
    let st = state(ProxyAuth::Key("t".into()));
    let e = fetch(&st, "https://cdn.example/gone.ts", PREFIX)
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "HTTP 404 Not Found");
    let (ctype, body) = fetch(&st, "https://cdn.example/variant", PREFIX)
        .await
        .unwrap();
    assert_eq!(ctype, "application/vnd.apple.mpegurl");
    assert_eq!(
        String::from_utf8(body).unwrap(),
        format!("#EXTM3U\n{PREFIX}/0.ts\n")
    );
    // An answer with no content type is passed on as bytes.
    let (ctype, body) = fetch(&st, "https://cdn.example/raw", PREFIX).await.unwrap();
    assert_eq!(
        (ctype.as_str(), body),
        ("application/octet-stream", vec![9, 9])
    );
    // Not https: refused before sending.
    let e = fetch(&st, "ftp://cdn.example/x.ts", PREFIX)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("public https"), "{e}");
    assert!(server.requests_to("https://cdn.example/x.ts").is_empty());
}

#[tokio::test]
async fn a_files_stream_carries_the_sites_token_and_starts_at_its_first_segment() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "site-token", "expires_in": 3600 }),
    );
    let site = "https://t-my.sharepoint.com/_api/v2.1/drives/b/items/i/versions/current/streams";
    let playlist = format!("{site}/a.m3u8/content");
    server.on("GET", &playlist, |_| {
        Reply::bytes(
            200,
            "application/vnd.apple.mpegurl",
            b"#EXTM3U\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXTINF:10,\nx.0.0000/content\n#EXTINF:10,\nx.0.0001/content\n"
                .to_vec(),
        )
    });
    // The segments name no media type: their first bytes say MPEG-TS.
    server.on("GET", &format!("{site}/a.m3u8/x.0.0000/content"), |_| {
        Reply::bytes(200, "application/octet-stream", vec![0x47, 0x40, 0x11])
    });
    let st = state(ProxyAuth::Site("t-my.sharepoint.com".into()));
    let (_, body) = fetch(&st, &playlist, PREFIX).await.unwrap();
    let text = String::from_utf8(body).unwrap();
    // Served the first time: only up to its first segment, typed by its
    // bytes; the map keeps its own type.
    assert_eq!(
        text,
        format!("#EXTM3U\n#EXT-X-MAP:URI=\"{PREFIX}/0.mp4\"\n#EXTINF:10,\n{PREFIX}/1.ts\n")
    );
    let sent = server.requests_to(site);
    assert!(sent.iter().all(|r| {
        r.header("authorization")
            .is_some_and(|a| a.starts_with("Bearer ") && a.len() > 7)
    }));
    // The next reload has every segment.
    let (_, body) = fetch(&st, &playlist, PREFIX).await.unwrap();
    let text = String::from_utf8(body).unwrap();
    assert!(
        text.contains(&format!("{PREFIX}/1.ts\n#EXTINF:10,\n{PREFIX}/2.ts")),
        "{text}"
    );
    // The token never goes to another site.
    let e = fetch(&st, "https://other.sharepoint.com/x/content", PREFIX)
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Not the file's site");
}

/// A GET to the proxy over loopback: the status line.
async fn get(url: &str) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let u = url::Url::parse(url).unwrap();
    let mut s = tokio::net::TcpStream::connect((u.host_str().unwrap(), u.port().unwrap()))
        .await
        .unwrap();
    s.write_all(format!("GET {} HTTP/1.1\r\nHost: x\r\n\r\n", u.path()).as_bytes())
        .await
        .unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out.lines().next().unwrap_or_default().to_string()
}

#[tokio::test]
async fn the_loopback_proxy_serves_only_its_registered_public_addresses() {
    let choice = StreamChoice {
        player_type: "HttpLiveStreamingPlayer".into(),
        stream: None,
        alt_stream: Some(StreamDetail {
            // A private upstream: the proxy refuses it without connecting.
            urls: vec!["https://10.0.0.1/live/master.m3u8".into()],
            key_authorization_token: "t".into(),
            ..Default::default()
        }),
    };
    let proxy = StreamProxy::start(&choice).await.unwrap();
    let u = url::Url::parse(&proxy.url).unwrap();
    assert_eq!(u.host_str(), Some("127.0.0.1"), "{}", proxy.url);
    assert!(proxy.url.ends_with("/0.m3u8"), "{}", proxy.url);
    assert_eq!(get(&proxy.url).await, "HTTP/1.1 404 Not Found");
    // Another index, or a path without the secret.
    assert_eq!(
        get(&proxy.url.replace("/0.m3u8", "/7.ts")).await,
        "HTTP/1.1 404 Not Found"
    );
    let mut other = u.clone();
    other.set_path("/other/0.m3u8");
    assert_eq!(get(other.as_str()).await, "HTTP/1.1 404 Not Found");
    drop(proxy);

    let e = StreamProxy::start(&StreamChoice::default())
        .await
        .err()
        .unwrap();
    assert_eq!(e.to_string(), "The stream has no address");
    let e = StreamProxy::site("https://evil.example/a.m3u8")
        .await
        .err()
        .unwrap();
    assert_eq!(e.to_string(), "Not a file address");
    let site = StreamProxy::site("https://t.sharepoint.com/s/streams/a.m3u8/content")
        .await
        .unwrap();
    assert!(site.url.ends_with("/0.m3u8"), "{}", site.url);
}

#[test]
fn the_pick_falls_back_to_ams_and_reads_joins() {
    let hls = StreamDetail {
        urls: vec!["https://a/1.m3u8".into()],
        is_primary: true,
        delivery_pipeline_type: "MiddleLaneHttpLiveStreaming".into(),
        ..Default::default()
    };
    let ams = StreamDetail {
        urls: vec!["https://ams/1".into()],
        is_primary: true,
        delivery_pipeline_type: "AMS".into(),
        ..Default::default()
    };
    // HLS turned off: Azure Media Player.
    let c = choose(&[hls.clone(), ams.clone()], false, false);
    assert_eq!(c.player_type, "AzureMediaPlayer");
    assert_eq!(c.url(), Some("https://ams/1"));
    assert_eq!(c.alt_stream, None);
    // ULL asked for but not offered: HLS.
    assert_eq!(
        choose(std::slice::from_ref(&hls), true, true).player_type,
        "HttpLiveStreamingPlayer"
    );
    // Prod's settings pick HLS.
    assert_eq!(
        choose_as_teams(&[hls, ams]).player_type,
        "HttpLiveStreamingPlayer"
    );
    assert_eq!(StreamChoice::default().url(), None);
    assert_eq!(StreamChoice::default().detail_for("x"), None);

    // Pipelines by their roster names; others are AMS.
    assert_eq!(
        pipeline("Middle Lane HLS Network"),
        "MiddleLaneHttpLiveStreaming"
    );
    assert_eq!(
        pipeline("MiddleLaneUltraLowLatency"),
        "MiddleLaneUltraLowLatency"
    );
    assert_eq!(pipeline("Azure Media Services"), "AMS");
    let d = detail(&json!({ "urls": ["u", 5], "setCookieUrl": "c", "isPrimary": "yes" }));
    assert_eq!(d.urls, ["u"]);
    assert_eq!(d.set_cookie_url, "c");
    assert!(!d.is_primary);
    assert_eq!(d.delivery_pipeline_type, "AMS");

    // A join response names our endpoint under its roster.
    let join = json!({ "conversationResponse": { "roster": { "participants": {
        "8:orgid:me": { "endpoints": { "ep": { "stream": null, "streamLobby": {} } } }
    } } } });
    assert_eq!(self_streaming(&join, "8:orgid:me", "ep"), Some(true));
    assert_eq!(self_streaming(&join, "8:orgid:other", "ep"), None);
    assert_eq!(self_streaming(&join, "8:orgid:me", "other"), None);
    assert_eq!(self_streaming(&json!({}), "8:orgid:me", "ep"), None);
    let flat =
        json!({ "participants": { "8:orgid:me": { "endpoints": { "ep": { "stream": {} } } } } });
    assert_eq!(self_streaming(&flat, "8:orgid:me", "ep"), Some(false));
}

#[test]
fn public_addresses_exclude_every_reserved_range() {
    let ip = |s: &str| public_ip(s.parse().unwrap());
    assert!(ip("52.113.194.132"));
    assert!(ip("2606:4700::1111"));
    for s in [
        "255.255.255.255",
        "192.0.0.8",
        "198.18.0.1",
        "198.19.255.1",
        "240.0.0.1",
        "224.0.0.1",
        "192.0.2.1",
        "0.1.2.3",
        "ff02::1",
        "::",
        "2001:db8::1",
        "64:ff9b::1.2.3.4",
    ] {
        assert!(!ip(s), "{s}");
    }
    // Two redirects' rules: user info and an empty host are refused.
    let ok = |u: &str| upstream_allowed(&url::Url::parse(u).unwrap());
    assert!(!ok("https://:pw@cdn.example/x"));
    assert!(!ok("https://[2001:db8::1]/x"));
}
