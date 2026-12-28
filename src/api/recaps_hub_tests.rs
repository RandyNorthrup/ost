// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A custom summary from Copilot's hub (`custom_summary`) over the local
//! test server's WebSocket: the handshake, then the chat call; the
//! summary streamed in deltas (pings answered), cleaned of reference
//! links; the hub's refusals and errors; and the organization's refusal.

use super::*;
use crate::test_support::{MockServer, TENANT, WsPeer};
use std::sync::{Arc, Mutex};

const RS: char = '\u{1e}';

/// A hub that answers the handshake with `handshake`, then (once the chat
/// call comes) sends `frames`; what the client sent is kept in `seen`.
fn hub(handshake: &'static str, frames: Vec<String>) -> (MockServer, Arc<Mutex<Vec<String>>>) {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = seen.clone();
    server.websocket(move |mut peer: WsPeer| {
        let Some(hello) = peer.recv_text() else {
            return;
        };
        kept.lock().unwrap().push(hello);
        peer.send_text(&format!("{handshake}{RS}"));
        let Some(call) = peer.recv_text() else { return };
        kept.lock().unwrap().push(call);
        for f in &frames {
            peer.send_text(&format!("{f}{RS}"));
            // A ping is answered before anything else is sent.
            if f.contains("\"type\":6") {
                let Some(pong) = peer.recv_text() else { return };
                kept.lock().unwrap().push(pong);
            }
        }
        // The ping's answer, if one was asked for.
        while let Some(more) = peer.recv_text() {
            kept.lock().unwrap().push(more);
        }
    });
    (server, seen)
}

fn delta(text: &str) -> String {
    json!({"type": 1, "target": "update", "arguments": [{"streamingMode": "Delta", "writeAtCursor": text}]})
        .to_string()
}

async fn summarize() -> Result<String> {
    custom_summary(
        &RecapRef::default(),
        "SPO_x",
        "uid",
        "Summarize as notes",
        "en-US",
        "oid",
        TENANT,
    )
    .await
}

#[tokio::test]
async fn a_summary_streams_in_and_comes_back_clean() {
    let (_server, seen) = hub(
        "{}",
        vec![
            delta("Decisions[1](https://x.test/ref) were made"),
            json!({"type": 6}).to_string(),
            delta(" and noted."),
            json!({"type": 3, "invocationId": "0"}).to_string(),
        ],
    );
    let text = summarize().await.unwrap();
    assert_eq!(text, "Decisions were made and noted.");
    let seen = seen.lock().unwrap();
    assert_eq!(
        seen[0],
        format!("{{\"protocol\":\"json\",\"version\":1}}{RS}")
    );
    let call: Value = serde_json::from_str(seen[1].trim_end_matches(RS)).unwrap();
    assert_eq!(call["type"], 4);
    assert_eq!(call["target"], "chat");
    assert_eq!(call["invocationId"], "0");
    assert_eq!(seen[2], format!("{{\"type\":6}}{RS}"), "the ping answered");
}

#[tokio::test]
async fn a_full_update_replaces_what_streamed() {
    let (_server, _) = hub(
        "{}",
        vec![
            delta("draft"),
            json!({"type": 1, "target": "update", "arguments": [{"streamingMode": "Full",
                "messages": [{"author": "user", "text": "ask"}, {"author": "bot", "text": "Final notes"}]}]})
            .to_string(),
            json!({"type": 3}).to_string(),
        ],
    );
    assert_eq!(summarize().await.unwrap(), "Final notes");
}

#[tokio::test]
async fn the_hubs_refusals_and_errors_fail_the_summary() {
    let (_server, _) = hub(r#"{"error":"Handshake was canceled."}"#, vec![]);
    let e = summarize().await.unwrap_err();
    assert_eq!(e.to_string(), "Copilot's hub refused the connection");

    let (_server, _) = hub(
        "{}",
        vec![json!({"type": 3, "error": "throttled"}).to_string()],
    );
    let e = summarize().await.unwrap_err();
    assert_eq!(e.to_string(), "Copilot: throttled");

    let (_server, _) = hub(
        "{}",
        vec![
            json!({"type": 2, "item": {"result": {"error": "Disengaged", "value": "This meeting can't be summarized"}}})
                .to_string(),
            json!({"type": 3}).to_string(),
        ],
    );
    let e = summarize().await.unwrap_err();
    assert_eq!(e.to_string(), "Copilot: This meeting can't be summarized");

    let (_server, _) = hub("{}", vec![json!({"type": 3}).to_string()]);
    let e = summarize().await.unwrap_err();
    assert_eq!(e.to_string(), "No summary");
}

/// The connection ends in the middle of a summary: the part that came isn't
/// handed on as the whole.
#[tokio::test]
async fn a_summary_that_breaks_off_isnt_a_summary() {
    for part in [Some("Decisions were ma"), None] {
        let server = MockServer::start();
        server.sign_in();
        server.mint_tokens();
        server.websocket(move |mut peer: WsPeer| {
            peer.recv_text();
            peer.send_text(&format!("{{}}{RS}"));
            // (The chat call.)
            peer.recv_text();
            if let Some(part) = part {
                peer.send_text(&format!("{}{RS}", delta(part)));
            }
            peer.close_and_drain();
        });
        let e = summarize().await.unwrap_err();
        assert_eq!(
            e.to_string(),
            "Copilot didn't finish the summary",
            "{part:?}"
        );
    }
}

/// Where the organization turned Copilot off, its hub isn't asked at all.
/// (The policy is read once a process, so the test runs in one of its own.)
#[cfg(feature = "dev-hooks")]
#[test]
fn an_organization_without_copilot_asks_for_no_summary() {
    let policy = std::env::temp_dir().join(format!("ost-no-copilot-{}.json", std::process::id()));
    std::fs::write(&policy, r#"{"schemaVersion": 1, "copilot": false}"#).unwrap();
    let (_, module) = module_path!().split_once("::").unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--ignored", "--nocapture"])
        .arg(format!("{module}::no_summary_under_that_policy_child"))
        .env("OST_POLICY_FILE", &policy)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&policy);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("1 passed"),
        "the child test didn't run: {said}"
    );
}

#[cfg(feature = "dev-hooks")]
#[tokio::test]
#[ignore = "run by an_organization_without_copilot_asks_for_no_summary, in a child process"]
async fn no_summary_under_that_policy_child() {
    // A hub that would answer with one.
    let (_server, seen) = hub("{}", vec![delta("Notes"), json!({"type": 3}).to_string()]);
    let e = summarize().await.unwrap_err();
    assert_eq!(e.to_string(), "Copilot is turned off by your organization");
    assert!(seen.lock().unwrap().is_empty());
}
