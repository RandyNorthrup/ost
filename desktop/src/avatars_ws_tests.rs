// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Avatars app's frame socket end to end: the camera's request goes
//! to the page, and the frame it draws comes back to the camera.

use super::*;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::{Error, Message};

/// The tests that connect take turns: one page at a time is served.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Connects as the app's page, once the page of the test before is gone.
async fn connect_page()
-> tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>> {
    let end = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        match crate::loopback_ws::connect_as(&socket(), PAGE_ORIGIN).await {
            Ok(ws) => break ws,
            Err(Error::Http(r)) if r.status() == 409 => {
                assert!(std::time::Instant::now() < end, "still taken");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(e) => panic!("{e}"),
        }
    }
}

#[tokio::test]
async fn only_the_secret_path_is_served() {
    let url = socket();
    assert!(url.starts_with("ws://127.0.0.1:"), "{url}");
    let (base, _) = url.rsplit_once('/').unwrap();
    match tokio_tungstenite::connect_async(format!("{base}/x")).await {
        Err(Error::Http(r)) => assert_eq!(r.status(), 404),
        other => panic!("{:?}", other.map(|_| ())),
    }
    assert_eq!(socket(), url);
    // Q25: only the host page's origin.
    crate::loopback_ws::assert_other_origins_refused(&url).await;
}

/// The camera asks for a frame at its size; the page gets the request,
/// sends a model the engine refuses (nothing loaded) and its drawn frame,
/// which the camera then takes.
#[tokio::test]
async fn requests_reach_the_page_and_drawn_frames_reach_the_camera() {
    let _turn = TURN.lock().await;
    let (w, h) = (6u32, 4u32);
    ost_vfx::avatar::set_active(true);
    assert!(ost_vfx::avatar::tick(w, h).is_none(), "nothing drawn yet");
    let mut ws = connect_page().await;
    // One connection at a time (Q25).
    assert_eq!(
        crate::loopback_ws::refused_with(&socket(), PAGE_ORIGIN).await,
        409
    );
    let req = loop {
        let m = tokio::time::timeout(Duration::from_secs(10), ws.next())
            .await
            .expect("a request within 10 s")
            .unwrap()
            .unwrap();
        if let Message::Binary(b) = m {
            break b.to_vec();
        }
    };
    assert_eq!(&req[0..4], &TO_DRAW.to_le_bytes());
    assert_eq!(&req[4..8], &w.to_le_bytes());
    assert_eq!(&req[8..12], &h.to_le_bytes());
    let seq = u64::from_le_bytes(req[12..20].try_into().unwrap());
    assert!(seq > 0);

    let mut model = MODEL.to_le_bytes().to_vec();
    model.extend_from_slice(b"not an onnx model");
    ws.send(Message::Binary(model.into())).await.unwrap();

    let n = ost_vfx::yuv420_len(w, h).unwrap();
    let mut drawn = DRAWN.to_le_bytes().to_vec();
    drawn.extend_from_slice(&w.to_le_bytes());
    drawn.extend_from_slice(&h.to_le_bytes());
    drawn.extend_from_slice(&seq.to_le_bytes());
    drawn.extend(std::iter::repeat_n(77u8, n));
    ws.send(Message::Binary(drawn.into())).await.unwrap();

    let end = std::time::Instant::now() + Duration::from_secs(10);
    let f = loop {
        if let Some(f) = ost_vfx::avatar::tick(w, h) {
            break f;
        }
        assert!(
            std::time::Instant::now() < end,
            "the drawn frame never came"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!((f.width, f.height), (w, h));
    assert_eq!(f.data, vec![77u8; n]);
    assert!(ost_vfx::avatar::drawing());
    // The bad model was taken in order before the frame, and refused.
    assert!(!ost_vfx::avatar::has_viseme_model());

    ost_vfx::avatar::set_active(false);
    let _ = ws.close(None).await;
}

/// A page that goes without a goodbye (it crashed) gets its connection
/// closed all the same, with the avatar off too: the sender kept its half
/// open and went round for nobody until the camera's next request.
#[tokio::test]
async fn a_page_gone_without_a_goodbye_has_its_connection_closed() {
    let _turn = TURN.lock().await;
    let mut ws = connect_page().await;
    // The page's side ends here; the other direction stays, to see OST's go.
    tokio::io::AsyncWriteExt::shutdown(ws.get_mut())
        .await
        .unwrap();
    let closed = async { while let Some(Ok(_)) = ws.next().await {} };
    assert!(
        tokio::time::timeout(Duration::from_secs(10), closed)
            .await
            .is_ok(),
        "the connection is still open"
    );
}

/// With the avatar off, asking for the camera's next request doesn't wait:
/// the server rests between two askings, or it takes more than a processor
/// core for as long as the page is there.
#[tokio::test]
async fn the_server_rests_while_the_avatar_is_off() {
    let _turn = TURN.lock().await;
    ost_vfx::avatar::set_active(false);
    let mut ws = connect_page().await;
    let asked = || ASKED.load(std::sync::atomic::Ordering::Relaxed);
    let before = asked();
    tokio::time::sleep(Duration::from_secs(1)).await;
    let n = asked() - before;
    // (Ten with the rest, thousands without.)
    assert!((1..=40).contains(&n), "asked {n} times in a second");
    let _ = ws.close(None).await;
}
