// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Suggested names: the file's ids from Graph, and a whole AugLoop
//! exchange against a local WebSocket server (docs/testing/coverage.md).

use std::cell::RefCell;

use super::*;
use crate::test_support::MockServer;
use crate::trouter::websocket::tests::{WsServer, local_server};

thread_local! {
    static AUGLOOP: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The local AugLoop this thread's test set up, if any (`suggest` connects
/// to it in place of the service).
pub(super) fn local_augloop() -> Option<String> {
    AUGLOOP.with(|a| a.borrow().clone())
}

const GRAPH: &str = "https://graph.microsoft.com/v1.0";

fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-augloop", "token_type": "Bearer", "expires_in": 3600}),
    );
}

fn file() -> FileInfo {
    FileInfo {
        file_name: "notes.txt".into(),
        site_id: "S".into(),
        web_id: "W".into(),
        list_id: "L".into(),
        unique_id: "1dd3".into(),
    }
}

/// One reply's annotation for query `q` with `body` (its chatResponse and
/// error).
fn annotation(q: &str, body: Value) -> Value {
    let mut b = body;
    b["queryId"] = json!(q);
    json!({"annotationType": ANNOTATION, "ops": [{"items": [{"body": b}]}]})
}

fn text(v: &Value) -> Message {
    Message::Text(v.to_string().into())
}

/// A stand-in AugLoop: it opens the session (after a heartbeat), takes
/// OneDrive's five setup messages, then sends what `script` makes of the
/// query id, and keeps every message it got.
async fn augloop<F>(script: F) -> tokio::sync::oneshot::Receiver<Vec<Value>>
where
    F: FnOnce(&str) -> Vec<Message> + Send + 'static,
{
    let (tx, rx) = tokio::sync::oneshot::channel();
    let url = local_server(move |mut ws: WsServer| async move {
        let mut got = Vec::new();
        got.extend(next_json(&mut ws).await);
        ws.send(Message::Text("~".into())).await.unwrap();
        ws.send(text(&json!({"sessionKey": "k"}))).await.unwrap();
        for _ in 0..5 {
            got.extend(next_json(&mut ws).await);
        }
        let q = got[1]["ops"][0]["items"][0]["body"]["queryId"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        for m in script(&q) {
            let _ = ws.send(m).await;
        }
        // What the client says after (its answers to "s" messages).
        while let Ok(Some(m)) =
            tokio::time::timeout(std::time::Duration::from_millis(500), next_json(&mut ws)).await
        {
            got.push(m);
        }
        let _ = tx.send(got);
    })
    .await;
    AUGLOOP.with(|a| *a.borrow_mut() = Some(url));
    rx
}

/// The next text message, as JSON (None once the socket ends).
async fn next_json(ws: &mut WsServer) -> Option<Value> {
    loop {
        match ws.next().await {
            Some(Ok(Message::Text(t))) => {
                return Some(serde_json::from_str::<Value>(t.as_str()).unwrap());
            }
            Some(Ok(_)) => continue,
            _ => return None,
        }
    }
}

fn piece(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

#[tokio::test]
async fn names_stream_in_and_the_last_answer_wins() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let done = "{\"type\":\"suggestion\",\"name\":\"A\"}\n{\"type\":\"suggestion\",\"name\":\"B\"}\n{\"type\":\"suggestion\",\"name\":\"C\"}\n{\"type\":\"suggestion\",\"name\":\"D\"}\n{\"type\":\"done\"}";
    let got = augloop(move |q| {
        let mut first = annotation(
            q,
            json!({"chatResponse": {"status": 13, "basinWrite": piece("{\"type\":\"suggestion\",\"name\":\"A\"}\n{\"ty")}}),
        );
        first["messageId"] = json!("s7");
        vec![
            text(&first),
            // Another query's answer, a heartbeat, a binary frame, an
            // annotation of another kind: all passed over.
            text(&annotation("other", json!({"chatResponse": {"status": 0}}))),
            Message::Text("~".into()),
            Message::Binary(vec![1, 2].into()),
            text(&json!({"annotationType": "Other", "messageId": "x1"})),
            text(&annotation(
                q,
                json!({"chatResponse": {"status": 0, "messages": [
                    {"author": "user", "messageType": "Chat", "text": "prompt"},
                    {"author": "bot", "messageType": "Chat", "text": done}
                ]}}),
            )),
        ]
    })
    .await;
    let seen = RefCell::new(Vec::new());
    let out = suggest(&file(), "https://h.sharepoint.com", "en-US", |n| {
        seen.borrow_mut().push(n)
    })
    .await
    .unwrap();
    assert_eq!(out, Ok(vec!["A".into(), "B".into(), "C".into()]));
    assert_eq!(*seen.borrow(), [vec!["A".to_string()]]);

    let sent = got.await.unwrap();
    let kinds: Vec<&str> = sent
        .iter()
        .map(|m| m["H_"]["T_"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        kinds,
        [
            "AugLoop_Session_Protocol_SessionInitMessage",
            "AugLoop_Session_Protocol_SyncMessage",
            "AugLoop_Session_Protocol_SyncMessage",
            "AugLoop_Session_Protocol_AnnotationActivationMessage",
            "AugLoop_Session_Protocol_TokenProvisionMessage",
            "AugLoop_Session_Protocol_SyncMessage",
            "AugLoop_Session_Protocol_Response",
        ]
    );
    assert_eq!(sent[0]["clientMetadata"]["uiLanguage"], "en-US");
    assert_eq!(sent[0]["clientMetadata"]["appName"], "odsp");
    let q = sent[1]["ops"][0]["items"][0]["body"]["queryId"]
        .as_str()
        .unwrap();
    assert_eq!(sent[1]["ops"][0], signal_op(q, &file()));
    assert_eq!(sent[2]["groupId"], "Seed");
    assert_eq!(sent[3]["annotationType"], ANNOTATION);
    assert!(!sent[4]["authToken"].as_str().unwrap().is_empty());
    assert_eq!(sent[5]["ops"][0], context_op(&file()));
    // Only the "s" message is answered.
    assert_eq!(sent[6]["messageId"], "s7");
    // Each message its own id and correlation.
    let ids: Vec<&str> = sent[..6]
        .iter()
        .map(|m| m["messageId"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["c1", "c2", "c3", "c4", "c5", "c6"]);
    assert!(sent[0]["cv"].as_str().unwrap().ends_with(".1"));
}

#[tokio::test]
async fn onedrives_error_codes_come_back() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let _got = augloop(|q| {
        vec![text(&annotation(
            q,
            json!({"error": {"code": 500}, "chatResponse": {"basinWrite": piece("{\"type\":\"error\",\"code\":\"Confidential\"}")}}),
        ))]
    })
    .await;
    let out = suggest(&file(), "https://h.sharepoint.com", "en-US", |_| {})
        .await
        .unwrap();
    assert_eq!(out, Err("Confidential".to_string()));
}

#[tokio::test]
async fn an_answer_without_names_or_an_end_is_generic() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    // The service ends with "done" alone.
    let _got = augloop(|q| {
        vec![text(&annotation(
            q,
            json!({"chatResponse": {"status": 0, "messagesToAddOrReplace": [{"author": "bot", "messageType": "Chat", "text": "{\"type\":\"done\"}"}]}}),
        ))]
    })
    .await;
    assert_eq!(
        suggest(&file(), "https://h.sharepoint.com", "en-US", |_| {})
            .await
            .unwrap(),
        Err("Generic".to_string())
    );
    // The service hangs up halfway.
    let _got = augloop(|q| {
        vec![
            text(&annotation(q, json!({"chatResponse": {"status": 13}}))),
            Message::Close(None),
        ]
    })
    .await;
    assert_eq!(
        suggest(&file(), "https://h.sharepoint.com", "en-US", |_| {})
            .await
            .unwrap(),
        Err("Generic".to_string())
    );
}

#[tokio::test]
async fn a_refused_or_closed_session_is_an_error() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let url = local_server(|mut ws: WsServer| async move {
        let _ = ws.next().await;
        let _ = ws
            .send(text(
                &json!({"H_": {"T_": "AugLoop_Session_Protocol_ErrorMessage"}}),
            ))
            .await;
    })
    .await;
    AUGLOOP.with(|a| *a.borrow_mut() = Some(url));
    assert_eq!(
        suggest(&file(), "https://h.sharepoint.com", "en-US", |_| {})
            .await
            .unwrap_err()
            .to_string(),
        "AugLoop refused the session"
    );
    let url = local_server(|mut ws: WsServer| async move {
        let _ = ws.next().await;
        let _ = ws.close(None).await;
    })
    .await;
    AUGLOOP.with(|a| *a.borrow_mut() = Some(url));
    let e = suggest(&file(), "https://h.sharepoint.com", "en-US", |_| {})
        .await
        .unwrap_err()
        .to_string();
    assert_eq!(e, "AugLoop closed");
    // An origin that can't be a header.
    assert!(
        suggest(&file(), "bad\norigin", "en-US", |_| {})
            .await
            .is_err()
    );
    // No requests went to any web service.
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn the_files_ids_and_label_come_from_graph() {
    let server = MockServer::start();
    let client = server.sign_in();
    let item = format!("{GRAPH}/drives/b!d/items/01I");
    server.on("GET", &item, |req| {
        match req.query("$select").as_deref() {
            Some("name,sharepointIds") => crate::test_support::Reply::json(
                200,
                json!({"name": "notes.txt", "sharepointIds": {"siteId": "S", "webId": "W", "listId": "L",
                    "listItemUniqueId": "1dd3", "siteUrl": "https://h.sharepoint.com/sites/T"}}),
            ),
            _ => crate::test_support::Reply::json(
                200,
                json!({"sensitivityLabel": {"protectionEnabled": true, "displayName": "Restricted"}}),
            ),
        }
    });
    let (info, origin, confidential) = file_info(&client, "b!d", "01I").await.unwrap();
    assert_eq!(info, file());
    assert_eq!(origin, "https://h.sharepoint.com");
    assert!(confidential);
    let asked = server.requests_to(&item);
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].header("authorization"), Some("Bearer test-graph"));
    assert_eq!(
        asked[1].query("$select").as_deref(),
        Some("sensitivityLabel")
    );

    // The label can't be read: not confidential; a site without a path is
    // its own origin.
    server.on("GET", &item, |req| {
        match req.query("$select").as_deref() {
            Some("name,sharepointIds") => crate::test_support::Reply::json(
                200,
                json!({"name": "n.txt", "sharepointIds": {"siteId": "S", "listItemUniqueId": "u", "siteUrl": "https://h"}}),
            ),
            _ => crate::test_support::Reply::status(403),
        }
    });
    let (_, origin, confidential) = file_info(&client, "b!d", "01I").await.unwrap();
    assert_eq!((origin.as_str(), confidential), ("https://h", false));

    // No SharePoint ids, or no item at all.
    server.json("GET", &item, 200, json!({"name": "n.txt"}));
    assert_eq!(
        file_info(&client, "b!d", "01I")
            .await
            .unwrap_err()
            .to_string(),
        "The file has no SharePoint ids"
    );
    server.json("GET", &item, 404, json!({}));
    assert!(file_info(&client, "b!d", "01I").await.is_err());
}

#[test]
fn answers_are_read_as_onedrive_reads_them() {
    let mut t = String::new();
    // Another annotation, another query: nothing.
    assert_eq!(absorb(&json!({"annotationType": "x"}), "q", &mut t), None);
    assert_eq!(
        absorb(
            &annotation("other", json!({"chatResponse": {"status": 13}})),
            "q",
            &mut t
        ),
        None
    );
    // A status that is neither partial nor done ends it.
    assert_eq!(
        absorb(
            &annotation("q", json!({"chatResponse": {"status": 5}})),
            "q",
            &mut t
        ),
        Some(true)
    );
    // A whole answer without a bot message keeps what came so far.
    t = "kept".into();
    assert_eq!(
        absorb(
            &annotation("q", json!({"chatResponse": {"status": 0}})),
            "q",
            &mut t
        ),
        Some(true)
    );
    assert_eq!(t, "kept");
    // A basinWrite that isn't a JSON string is passed over.
    let mut t = String::new();
    assert_eq!(
        absorb(
            &annotation(
                "q",
                json!({"chatResponse": {"status": 13, "basinWrite": "not json"}})
            ),
            "q",
            &mut t
        ),
        Some(false)
    );
    assert!(t.is_empty());

    assert_eq!(parse("no newline yet", true), Ok(vec![]));
    assert_eq!(
        parse(
            "junk\n{bad json}\n{\"type\":\"suggestion\",\"name\":\"\"}\n{\"type\":\"suggestion\",\"name\":\"A\"}\n",
            true
        ),
        Ok(vec!["A".into()])
    );
    assert_eq!(
        parse("{\"type\":\"error\",\"code\":\"\"}", false),
        Err("Generic".into())
    );
    assert_eq!(parse("{\"type\":\"error\"}", false), Err("Generic".into()));
    assert!(!is_confidential(&json!({})));
    assert!(!is_confidential(
        &json!({"sensitivityLabel": {"protectionEnabled": true, "displayName": "General"}})
    ));
    assert!(offered_for("scan.TIF"));
    assert!(!offered_for(".bashrc"));
    let s = session_init("de-DE", "cv1", "c1");
    assert_eq!(
        (
            s["cv"].as_str(),
            s["messageId"].as_str(),
            s["protocolVersion"].as_i64()
        ),
        (Some("cv1"), Some("c1"), Some(2))
    );
    assert!(
        s["clientMetadata"]["sessionId"]
            .as_str()
            .unwrap()
            .starts_with("alproxy_")
    );
    assert_eq!(braced("{a}"), "{a}");
}
