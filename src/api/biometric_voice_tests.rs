//! A voice recording sent to the speech signature service over its
//! WebSocket (the local test server's): its configuration and phrase as
//! the Speech SDK sends them, the recording, and the service's verdict.

use super::*;
use crate::test_support::{MockServer, WsPeer};
use std::sync::{Arc, Mutex};

fn token() -> CognitionToken {
    CognitionToken {
        endpoint: "westus.stt.speech.microsoft.com/speech/signature".into(),
        azure_token: "azure-secret".into(),
        identifier: "ident-tenant".into(),
    }
}

/// A signature service that reads the configuration and the phrase, then
/// answers `event` (None: closes instead); what it read is kept.
fn service(event: Option<serde_json::Value>) -> (MockServer, Arc<Mutex<Vec<String>>>) {
    let server = MockServer::start();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = seen.clone();
    server.websocket(move |mut peer: WsPeer| {
        kept.lock().unwrap().push(peer.url.clone());
        for _ in 0..2 {
            let Some(t) = peer.recv_text() else { return };
            kept.lock().unwrap().push(t);
        }
        match &event {
            Some(e) => peer.send_text(&format!(
                "Path: speech.event\r\nContent-Type: application/json\r\n\r\n{e}"
            )),
            None => {
                // (after the recording is in: the client waits for its
                // verdict)
                std::thread::sleep(std::time::Duration::from_millis(500));
                return peer.close();
            }
        }
        while peer.recv_text().is_some() {}
    });
    (server, seen)
}

fn wav() -> Vec<u8> {
    let mut w = b"RIFF".to_vec();
    w.resize(44, 0);
    w.extend(std::iter::repeat_n(1u8, 7000));
    w
}

#[tokio::test]
async fn a_recording_comes_back_signed() {
    let signature = serde_json::json!({"Version": "3", "Data": "sig"});
    let (_server, seen) = service(Some(
        serde_json::json!({"Result": "Success", "Signature": signature}),
    ));
    let out = voice_signature(&token(), "en-US", &wav(), "the quick brown fox", 25.0)
        .await
        .unwrap();
    assert_eq!(out, VoiceOutcome::Signed(signature));
    let seen = seen.lock().unwrap();
    let url = &seen[0];
    assert!(
        url.starts_with("wss://westus.stt.speech.microsoft.com/speech/signature?"),
        "{url}"
    );
    assert!(url.contains("language=en-US"), "{url}");
    assert!(url.contains("customid=ident-tenant"), "{url}");
    assert!(
        url.contains("azure-secret"),
        "the token goes in the address"
    );
    assert!(
        seen[1].starts_with("Path: speech.config\r\n"),
        "{}",
        seen[1]
    );
    assert!(seen[1].contains("\"recognition\":\"conversation\""));
    assert!(
        seen[2].starts_with("Path: speech.context\r\n"),
        "{}",
        seen[2]
    );
    assert!(seen[2].contains("the quick brown fox"));
}

#[tokio::test]
async fn a_refusal_and_a_closed_service() {
    let (_server, _) = service(Some(serde_json::json!({"Result": "Fail",
        "Error": "NotEnoughWords", "ErrorDetails": "word error rate 40.5"})));
    assert_eq!(
        voice_signature(&token(), "en-US", &wav(), "x", 25.0)
            .await
            .unwrap(),
        VoiceOutcome::Refused("HighErrorRate".into())
    );
    let (_server, _) = service(None);
    let e = voice_signature(&token(), "en-US", &wav(), "x", 25.0)
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "CTSConnectionError");
}
