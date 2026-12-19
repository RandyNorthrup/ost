// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An event's highlights generated over AugLoop (`generate`), against a
//! stand-in AugLoop on the local test server's WebSocket: the progress
//! steps kept in order, the result's success or error code, and a session
//! that ends without an answer.

use super::*;
use crate::test_support::{MockServer, WsPeer};
use std::sync::{Arc, Mutex};

const PROGRESS: &str = "AugLoop_TeamsEventHighlights_TeamsEventHighlightsProgressAnnotation";
const RESULT: &str = "AugLoop_TeamsEventHighlights_TeamsEventHighlightsAnnotation";

/// A stand-in AugLoop: the session key for the client's SessionInit, then
/// (after its two activations, the seed, the token and the signal) each
/// of `bodies` as a result; `None` closes the socket.
fn augloop(server: &MockServer, bodies: Vec<Option<Value>>) -> Arc<Mutex<Vec<Value>>> {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let kept = sent.clone();
    server.websocket(move |mut peer: WsPeer| {
        let Some(init) = peer.recv_json() else { return };
        kept.lock().unwrap().push(init);
        peer.send_json(&json!({"sessionKey": "key-1"}));
        for _ in 0..5 {
            let Some(m) = peer.recv_json() else { return };
            kept.lock().unwrap().push(m);
        }
        for b in &bodies {
            match b {
                Some(body) => {
                    peer.send_json(&json!({"ops": [{"items": [{"id": "r", "body": body}]}]}))
                }
                None => return peer.close(),
            }
        }
        while peer.recv_text().is_some() {}
    });
    sent
}

#[tokio::test]
async fn highlights_report_their_steps_and_result() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let sent = augloop(
        &server,
        vec![
            Some(json!({"H_": {"T_": PROGRESS}, "step": "Transcribing"})),
            Some(json!({"H_": {"T_": "Something_Else"}})),
            Some(json!({"H_": {"T_": PROGRESS}})),
            Some(json!({"H_": {"T_": PROGRESS}, "step": "Clipping"})),
            Some(json!({"H_": {"T_": RESULT}, "succeeded": true})),
        ],
    );
    let g = generate(json!({"eventId": "e1"}), "en-US").await.unwrap();
    assert_eq!(g.steps, vec!["Transcribing", "Clipping"]);
    assert!(g.succeeded);
    assert!(g.error_code.is_empty());
    let sent = sent.lock().unwrap();
    let activations: Vec<&str> = sent[1..3]
        .iter()
        .filter_map(|m| m["annotationType"].as_str())
        .collect();
    assert_eq!(activations, [PROGRESS, RESULT]);
    assert_eq!(
        sent[5]["ops"][0]["items"][0]["body"],
        json!({"eventId": "e1"})
    );
    assert!(
        sent[5]["ops"][0]["parentPath"][2]
            .as_str()
            .is_some_and(|p| p.starts_with("teams_event_highlights_")),
        "{}",
        sent[5]
    );
}

#[tokio::test]
async fn a_failed_generation_and_no_answer() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    augloop(
        &server,
        vec![Some(
            json!({"H_": {"T_": RESULT}, "succeeded": false, "errorCode": "NoRecording"}),
        )],
    );
    let g = generate(json!({}), "en-US").await.unwrap();
    assert!(!g.succeeded);
    assert_eq!(g.error_code, "NoRecording");
    assert!(g.steps.is_empty());

    augloop(&server, vec![None]);
    let e = generate(json!({}), "en-US").await.unwrap_err();
    assert_eq!(e.to_string(), "AugLoop didn't answer the highlights");
}
