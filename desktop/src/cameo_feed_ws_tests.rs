// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Cameo socket end to end: a client on 127.0.0.1 with the secret
//! path asks for a picture and gets it composed, as ppt_host.js does.

use super::*;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::{Error, Message};

type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn next_binary(ws: &mut Ws) -> Vec<u8> {
    loop {
        let m = tokio::time::timeout(Duration::from_secs(10), ws.next())
            .await
            .expect("a frame within 10 s")
            .expect("the socket stays open")
            .expect("a message");
        if let Message::Binary(b) = m {
            return b.to_vec();
        }
    }
}

async fn ask(ws: &mut Ws, key: &str, width: u32, height: u32) {
    let want = serde_json::json!({"key": key, "width": width, "height": height});
    ws.send(Message::Text(want.to_string().into()))
        .await
        .unwrap();
}

/// Only the secret path is served.
#[tokio::test]
async fn another_path_is_refused() {
    let url = socket();
    assert!(url.starts_with("ws://127.0.0.1:"), "{url}");
    let (base, secret) = url.rsplit_once('/').unwrap();
    assert_eq!(secret.len(), 32);
    match tokio_tungstenite::connect_async(format!("{base}/guess")).await {
        Err(Error::Http(r)) => assert_eq!(r.status(), 404),
        other => panic!("{:?}", other.map(|_| ())),
    }
    // The same address each time.
    assert_eq!(socket(), url);
    // Q25: only the slide-show page's origin.
    crate::loopback_ws::assert_other_origins_refused(&url).await;
}

/// The page asks for a stream at its slide view's size: it gets the newest
/// picture as BGRA after the size; a stream with no picture gets one blank
/// (0 × 0) frame.
#[tokio::test]
async fn the_page_gets_the_picture_it_asks_for() {
    let key = format!("cameo-ws-test-{}", std::process::id());
    // 2 × 2, opaque red (RGBA).
    teams_cli::calling::frames::publish(&key, 2, 2, [255, 0, 0, 255].repeat(4));
    let mut ws = crate::loopback_ws::connect_as(&socket(), PAGE_ORIGIN)
        .await
        .unwrap();
    // One connection at a time (Q25); refused connections don't free it.
    assert_eq!(
        crate::loopback_ws::refused_with(&socket(), PAGE_ORIGIN).await,
        409
    );
    crate::loopback_ws::assert_other_origins_refused(&socket()).await;
    assert_eq!(
        crate::loopback_ws::refused_with(&socket(), PAGE_ORIGIN).await,
        409
    );

    ask(&mut ws, &key, 4, 2).await;
    let f = next_binary(&mut ws).await;
    assert_eq!(&f[0..4], &4u32.to_le_bytes());
    assert_eq!(&f[4..8], &2u32.to_le_bytes());
    assert_eq!(f.len(), 8 + 4 * 2 * 4);
    // BGRA: red is 0, 0, 255.
    assert!(f[8..].chunks(4).all(|p| p == [0, 0, 255, 255]), "{f:?}");

    // A new picture of the same stream comes as it's published.
    teams_cli::calling::frames::publish(&key, 2, 2, [0, 0, 255, 255].repeat(4));
    let f = next_binary(&mut ws).await;
    assert!(f[8..].chunks(4).all(|p| p == [255, 0, 0, 255]), "{f:?}");

    ask(&mut ws, &format!("{key}-none"), 4, 2).await;
    assert_eq!(next_binary(&mut ws).await, vec![0u8; 8]);

    ws.close(None).await.unwrap();
    // Once it closed, the page may connect again.
    let end = std::time::Instant::now() + Duration::from_secs(10);
    while crate::loopback_ws::connect_as(&socket(), PAGE_ORIGIN)
        .await
        .is_err()
    {
        assert!(std::time::Instant::now() < end, "the slot is never freed");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
