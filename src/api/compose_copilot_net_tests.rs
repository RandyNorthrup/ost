// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Write with Copilot's AugLoop session, against the local test server.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use crate::test_support::{MockServer, WsPeer};

/// Every message the client sent, in order.
type Seen = Arc<Mutex<Vec<Value>>>;

fn rewrite(text: &str) -> Rewrite {
    Rewrite {
        user_text: format!("<p>{text}</p>"),
        tone: "casual".into(),
        length: String::new(),
        thread_id: "19:compose@thread.v2".into(),
        context_type: String::new(),
        tenant_id: crate::test_support::TENANT.into(),
    }
}

/// The session's opening as AugLoop answers it: a keep-alive, then the
/// session key; the seed, activation and token follow.
fn open(peer: &mut WsPeer, seen: &Seen) {
    let init = peer.recv_json().unwrap();
    seen.lock().unwrap().push(init);
    peer.send_text("~");
    peer.send_json(&json!({"H_": {"T_": "AugLoop_Session_Protocol_SessionInitResponse"}}));
    peer.send_json(&json!({"sessionKey": "key-1"}));
    for _ in 0..3 {
        let m = peer.recv_json().unwrap();
        seen.lock().unwrap().push(m);
    }
}

/// The next request's signal id (it's recorded too).
fn next_request(peer: &mut WsPeer, seen: &Seen) -> Option<String> {
    // (skipping keep-alives)
    let m = std::iter::from_fn(|| peer.recv_json()).find(|m| !m.is_null())?;
    let item = m["ops"][0]["items"][0]["id"].as_str()?.to_string();
    seen.lock().unwrap().push(m);
    Some(item)
}

fn answer(item: &str, mid: &str, body: Value) -> Value {
    json!({
        "annotationType": ANNOTATION,
        "messageId": mid,
        "ops": [{"parentPath": ["session", "doc", "teams_compose_copilot_streaming_n", "c", item],
                 "items": [{"id": "#A1", "body": body}]}],
    })
}

fn start(server: &MockServer) -> (Copilot, mpsc::UnboundedReceiver<Event>) {
    server.sign_in();
    server.mint_tokens();
    let (tx, rx) = mpsc::unbounded_channel();
    let copilot = Copilot::start(
        &tokio::runtime::Handle::current(),
        "en-US",
        "flight:1".into(),
        move |e| {
            let _ = tx.send(e);
        },
    );
    (copilot, rx)
}

async fn next(rx: &mut mpsc::UnboundedReceiver<Event>) -> Event {
    tokio::time::timeout(Duration::from_secs(20), rx.recv())
        .await
        .expect("an event in time")
        .expect("the session is running")
}

#[tokio::test]
async fn streams_rewrites_over_one_session() {
    let server = MockServer::start();
    let seen: Seen = Arc::default();
    let log = seen.clone();
    server.websocket(move |mut peer| {
        log.lock().unwrap().push(json!({
            "url": peer.url,
            "origin": peer.header("origin"),
        }));
        open(&mut peer, &log);
        // First: two pieces, then the whole answer (with a script that
        // mustn't reach the draft).
        let one = next_request(&mut peer, &log).unwrap();
        peer.send_json(&answer(
            &one,
            "s1",
            json!({"answerPart": "<p>Hey ", "isCompleted": false}),
        ));
        let ack = peer.recv_json().unwrap();
        log.lock().unwrap().push(ack);
        peer.send_json(&answer(
            &one,
            "s2",
            json!({"answerPart": "", "isCompleted": false}),
        ));
        let _ = peer.recv_json();
        // (a result for another annotation, and for a signal nobody asked)
        peer.send_json(&json!({"annotationType": "AugLoop_Text_Critique", "ops": []}));
        peer.send_json(&answer("someone-else", "c9", json!({"answerPart": "x"})));
        peer.send_json(&answer(
            &one,
            "c10",
            json!({"status": 0, "isCompleted": true,
            "answer": "<p>Hey <script>alert(1)</script>team.</p>"}),
        ));
        // Second: the answer comes only in pieces.
        let two = next_request(&mut peer, &log).unwrap();
        peer.send_json(&answer(&two, "c11", json!({"answerPart": "<p>Short.</p>"})));
        peer.send_json(&answer(
            &two,
            "c12",
            json!({"isCompleted": true, "answer": ""}),
        ));
        // Third: Copilot declines.
        let three = next_request(&mut peer, &log).unwrap();
        peer.send_json(&answer(
            &three,
            "c13",
            json!({"isCompleted": true, "status": 7, "answer": "x"}),
        ));
        // Fourth: nothing comes back before the socket closes.
        next_request(&mut peer, &log).unwrap();
        peer.close();
    });
    let (copilot, mut rx) = start(&server);

    copilot.rewrite("r1", rewrite("hey team"));
    assert_eq!(
        next(&mut rx).await,
        Event::Partial {
            request: "r1".into(),
            // Sanitized like the final answer.
            html: crate::html_safe::sanitize("<p>Hey ")
        }
    );
    let Event::Done { request, html } = next(&mut rx).await else {
        panic!("not done")
    };
    assert_eq!(request, "r1");
    assert!(html.contains("Hey") && html.contains("team."), "{html}");
    assert!(
        !html.contains("script") && !html.contains("alert"),
        "{html}"
    );

    copilot.rewrite("r2", rewrite("short"));
    assert!(matches!(next(&mut rx).await, Event::Partial { request, .. } if request == "r2"));
    let Event::Done { request, html } = next(&mut rx).await else {
        panic!("not done")
    };
    assert_eq!(request, "r2");
    assert!(html.contains("Short."), "{html}");

    copilot.rewrite("r3", rewrite("no"));
    assert_eq!(
        next(&mut rx).await,
        Event::Failed {
            request: "r3".into(),
            error: "Copilot status 7".into()
        }
    );

    copilot.rewrite("r4", rewrite("closing"));
    assert_eq!(
        next(&mut rx).await,
        Event::Failed {
            request: "r4".into(),
            error: "The Copilot session closed".into()
        }
    );

    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen[0]["url"], "wss://augloop.office.com/");
    assert_eq!(seen[0]["origin"], "https://teams.microsoft.com");
    let init = &seen[1];
    assert_eq!(
        init["H_"]["T_"],
        "AugLoop_Session_Protocol_SessionInitMessage"
    );
    assert_eq!(init["clientMetadata"]["appName"], "Teams");
    assert_eq!(init["clientMetadata"]["uiLanguage"], "en-us");
    assert_eq!(init["clientMetadata"]["flights"], "flight:1");
    assert_eq!(init["messageId"], "c1");
    let cv = init["cv"].as_str().unwrap();
    assert!(cv.starts_with("ost") && cv.ends_with(".1"), "{cv}");
    let seed = &seen[2];
    assert_eq!(seed["groupId"], "Seed");
    assert_eq!(seed["seq"], 0);
    assert_eq!(seed["ops"][0]["items"][0]["id"], "doc");
    let activate = &seen[3];
    assert_eq!(activate["annotationType"], ANNOTATION);
    let token = &seen[4];
    // (the minted AugLoop token: kept process-wide, so any test's)
    assert!(token["authToken"].as_str().is_some_and(|t| !t.is_empty()));
    assert_eq!(
        token["H_"]["T_"],
        "AugLoop_Session_Protocol_TokenProvisionMessage"
    );
    // The requests: Teams' context ids (C1, then steps of three) and seqs.
    let first = &seen[5];
    assert_eq!(first["seq"], 1);
    assert_eq!(first["ops"][0]["items"][0]["contextId"], "C1");
    let body = &first["ops"][0]["items"][0]["body"];
    assert_eq!(body["userText"], "<p>hey team</p>");
    assert_eq!(body["tone"], "casual");
    assert_eq!(body["length"], "medium");
    assert_eq!(body["requestContext"]["contextType"], "Chat");
    // The service's message was acknowledged by its id.
    assert_eq!(
        seen[6],
        json!({"H_": {"T_": "AugLoop_Session_Protocol_Response", "B_": []}, "messageId": "s1"})
    );
    assert_eq!(seen[7]["ops"][0]["items"][0]["contextId"], "C4");
    assert_eq!(seen[7]["seq"], 2);
    assert_eq!(seen[8]["ops"][0]["items"][0]["contextId"], "C7");
    assert_eq!(seen[9]["ops"][0]["items"][0]["contextId"], "C10");
}

#[tokio::test]
async fn a_refused_session_fails_the_waiting_requests() {
    let server = MockServer::start();
    server.websocket(|mut peer| {
        let _ = peer.recv_json();
        peer.send_json(&json!({"H_": {"T_": "AugLoop_Session_Protocol_ErrorMessage"}}));
        let _ = peer.recv_text();
    });
    let (copilot, mut rx) = start(&server);
    copilot.rewrite("a", rewrite("one"));
    let Event::Failed { request, error } = next(&mut rx).await else {
        panic!("not failed")
    };
    assert_eq!(request, "a");
    assert!(error.contains("refused"), "{error}");
}

#[tokio::test]
async fn a_session_closed_before_its_key_fails_and_the_next_request_retries() {
    let server = MockServer::start();
    let tries = Arc::new(Mutex::new(0));
    let count = tries.clone();
    server.websocket(move |mut peer| {
        *count.lock().unwrap() += 1;
        let _ = peer.recv_json();
        peer.close();
    });
    let (copilot, mut rx) = start(&server);
    copilot.rewrite("a", rewrite("one"));
    assert!(matches!(next(&mut rx).await, Event::Failed { request, .. } if request == "a"));
    copilot.rewrite("b", rewrite("two"));
    assert!(matches!(next(&mut rx).await, Event::Failed { request, .. } if request == "b"));
    assert_eq!(*tries.lock().unwrap(), 2);
}

#[test]
fn flights_keep_non_text_values_and_skip_nameless_ones() {
    let s = json!({"runtimeFlights": [{"name": "A", "value": true}, {"value": "x"}]});
    assert_eq!(
        flights(&s),
        "A:true;automate-audience:Production;_acceptsClaimsChallengeMessages;_acceptsSeedingStatusChangeMessages"
    );
    assert!(flights(&json!({})).starts_with("automate-audience:Production"));
}

#[test]
fn streaming_text_without_tags_is_unchanged() {
    assert_eq!(streaming_text("plain"), "plain");
    assert_eq!(streaming_text("a > b"), "a > b");
}
