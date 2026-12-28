// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The mock Trouter: Teams' push channel as OST's socket.io client meets it
//! (src/trouter), for the integration flows (docs/testing/coverage.md,
//! "Integration coverage").
//!
//! Its frames follow captured traffic, with synthetic ids and tokens:
//! - OST's own socket, dumped with OST_TROUTER_DUMP_DIR (the chat list
//!   agent's live run, testpc2 WSL, 2026-12-15 08:27–08:31 UTC; redacted to
//!   shapes): after `1::`, `trouter.connected` and one `trouter.message_loss`
//!   per tag ("", messaging, messagingsync, pinnedchannel, tps), each user
//!   activity report acked `6:::<n>+[]`, and pushes as `3:::` requests whose
//!   `trouter-request` header is `{id, src, port}` with Trouter-Timeout,
//!   Trouter-TimeoutMs and X-Trouter-Delivery-Control. A socket.io client
//!   gets no stored (mstore) notifications at a reconnect, even under the
//!   same endpoint id: `trouter.message_loss` instead.
//! - The negotiate reply's fields and the registrar's 202, from the live
//!   captures in docs/research/personal-accounts-protocol.md §7.9 and §9.3
//!   (`socketio`, `surl`, `url`, `ttl`, `ccid`, `connectparams`,
//!   `registrarUrl`); pushes to `<surl>messaging` carry the chat service's
//!   EventMessage (`type`, `resourceType`, `resourceLink`, `resource`).
//! - Heartbeats (`2::`) are echoed, as socket.io 0.9 servers do.
//!
//! A flow pushes a notification by writing a JSON file into
//! `<state>/push/` (`{"path": "messaging", "body": {…}}`; run.py's `push`
//! step): the open socket sends it as the next request, and the mock
//! appends what happened to `<state>/trouter.jsonl`: `{"socket": epid}` for
//! each socket, `{"pushed": name, "id": n}` and `{"confirmed": n, "status":
//! s}` when OST answers it. `{"lost": [tag, …]}` instead is another
//! `trouter.message_loss`, as after a break, confirmed by OST's
//! acknowledgement of it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use teams_cli::test_support::{MockServer, Reply, WsPeer, WsPoll};

/// Where the negotiate reply sends the socket (Teams' enterprise Trouter's
/// shape, a made-up region).
const SOCKET_HOST: &str = "pub-ent-mock-t.trouter.teams.microsoft.com";
/// Where pushes are addressed (`surl`): its path names the endpoint.
const SURL: &str = "https://pub-ent-mock-f.trouter.teams.microsoft.com:3443/v4/f/flowcheck-surl/";
/// The socket.io session the mock hands out.
const SESSION: &str = "flowchecksession";
/// The tags a connect reports lost, in the captured order.
const LOSS_TAGS: [&str; 5] = ["", "messaging", "messagingsync", "pinnedchannel", "tps"];
/// A flow's own report of lost pushes: its etag's start, its id after it.
const LOST_ETAG: &str = "flow-lost-";
/// A push's first request id (OST answers each by its id).
const FIRST_PUSH_ID: u64 = 1001;

/// The negotiate reply (`GET https://go.trouter.teams.microsoft.com/v4/a`).
fn negotiated() -> Value {
    json!({
        "socketio": format!("https://{SOCKET_HOST}:443/"),
        "surl": SURL,
        "url": SURL,
        "ttl": "3600",
        "ccid": "flowcheck-ccid",
        "connectparams": {
            "sr": "flowcheck-sr", "issuer": "flowcheck", "sp": "connect",
            "se": "1797400000000", "st": "1797300000000", "sig": "ost-mock-trouter-sig-not-a-real-signature",
        },
        "registrarUrl": "https://teams.microsoft.com/registrar/prod/V2/registrations",
    })
}

/// The routes and the socket handler, recording into `dir`.
pub fn install(server: &MockServer, dir: &Path) {
    server.json(
        "GET",
        "https://go.trouter.teams.microsoft.com/v4/a",
        200,
        negotiated(),
    );
    // (The session address names :443, as Teams' does; clients send the
    // host with or without it.)
    for host in [SOCKET_HOST.to_string(), format!("{SOCKET_HOST}:443")] {
        server.on("GET", &format!("https://{host}/socket.io/1/"), |_| {
            Reply::text(200, &format!("{SESSION}:180:180:websocket,xhr-polling"))
        });
        let dir = dir.to_path_buf();
        server.socket(
            &format!("wss://{host}/socket.io/1/websocket/{SESSION}"),
            move |peer| serve_socket(peer, &dir),
        );
    }
    server.json(
        "POST",
        "https://teams.microsoft.com/registrar/prod/V2/registrations",
        202,
        json!({}),
    );
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default()
}

fn record(dir: &Path, entry: Value) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("trouter.jsonl"))
    {
        // (One write, the newline last: run.py reads only whole lines.)
        let _ = f.write_all(format!("{entry}\n").as_bytes());
    }
}

/// The query value `name` in a socket's address.
fn query(url: &str, name: &str) -> String {
    url.split_once('?')
        .map(|(_, q)| q)
        .unwrap_or_default()
        .split('&')
        .find_map(|kv| kv.strip_prefix(&format!("{name}=")))
        .unwrap_or_default()
        .to_string()
}

/// One socket, as Trouter serves it: the connect frames, then the client's
/// frames answered and the flow's pushes sent until it goes away.
fn serve_socket(mut peer: WsPeer, dir: &Path) {
    record(dir, json!({ "socket": query(&peer.url, "epid") }));
    peer.send_text("1::");
    let mut event = 1;
    peer.send_text(&format!(
        "5:{event}::{}",
        json!({"name": "trouter.connected", "args": [{"ttl": "3600", "dur": "1"}]})
    ));
    let etag = now_ms().to_string();
    for tag in LOSS_TAGS {
        event += 1;
        peer.send_text(&format!(
            "5:{event}::{}",
            json!({"name": "trouter.message_loss", "args": [{"droppedIndicators": [{"tag": tag, "etag": etag}]}]})
        ));
    }
    let pushes = dir.join("push");
    let mut next_id = FIRST_PUSH_ID;
    loop {
        match peer.poll() {
            WsPoll::Closed => return,
            WsPoll::Text(t) => answer(&mut peer, dir, &t),
            WsPoll::Idle => {}
        }
        for path in waiting(&pushes) {
            let Some(push) = std::fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            else {
                continue;
            };
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            let _ = std::fs::rename(&path, path.with_extension("sent"));
            if let Some(tags) = push["lost"].as_array() {
                event += 1;
                let etag = format!("{LOST_ETAG}{next_id}");
                let dropped: Vec<Value> = tags
                    .iter()
                    .map(|t| json!({ "tag": t, "etag": etag }))
                    .collect();
                peer.send_text(&format!(
                    "5:{event}::{}",
                    json!({"name": "trouter.message_loss", "args": [{"droppedIndicators": dropped}]})
                ));
            } else {
                peer.send_text(&format!("3:::{}", request(next_id, &push)));
            }
            record(dir, json!({ "pushed": name, "id": next_id }));
            next_id += 1;
        }
    }
}

/// The pushes waiting in `dir` (`*.json`), oldest name first.
fn waiting(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    found.sort();
    found
}

/// A push as Trouter sends it: an HTTP request to the endpoint's `surl`.
fn request(id: u64, push: &Value) -> Value {
    let path = push["path"].as_str().unwrap_or("messaging");
    let surl_path = SURL.split_once("/v4/").map(|(_, p)| p).unwrap_or_default();
    let mut headers = json!({
        "Accept": "application/json",
        "Content-Type": "application/json; charset=utf-8",
        "X-Microsoft-Skype-Chain-ID": format!("flowcheck-chain-{id}"),
        "X-Microsoft-Skype-Message-ID": format!("flowcheck-message-{id}"),
        "X-Trouter-Delivery-Control": "async; ttl=600",
        "MS-CV": format!("flowcheck.{id}"),
        "trouter-request": json!({"id": format!("flowcheck-{id}"), "src": "10.0.0.1", "port": 3443}).to_string(),
        "Trouter-TimeoutMs": "117547",
        "Trouter-Timeout": "117047",
    });
    if let (Some(extra), Some(h)) = (push["headers"].as_object(), headers.as_object_mut()) {
        for (k, v) in extra {
            h.insert(k.clone(), v.clone());
        }
    }
    json!({
        "id": id,
        "method": "POST",
        "url": format!("/v4/{surl_path}{path}"),
        "headers": headers,
        "body": push["body"].to_string(),
    })
}

/// The flow's report of lost pushes `event` acknowledges
/// (`trouter.processed_message_loss`), by its id.
fn lost_acknowledged(event: &str) -> Option<u64> {
    let (_, event) = event.split_once("::")?;
    let event: Value = serde_json::from_str(event).ok()?;
    if event["name"] != "trouter.processed_message_loss" {
        return None;
    }
    event
        .pointer("/args/0/droppedIndicators/0/etag")?
        .as_str()?
        .strip_prefix(LOST_ETAG)?
        .parse()
        .ok()
}

/// A client frame answered: a user activity report acked, a heartbeat
/// echoed, a push's delivery confirmation recorded.
fn answer(peer: &mut WsPeer, dir: &Path, text: &str) {
    if text == "2::" {
        peer.send_text("2::");
    } else if let Some(rest) = text.strip_prefix("5:") {
        // "5:<n>+::{…}": an event asking for its ack.
        if let Some((id, _)) = rest.split_once("+::") {
            peer.send_text(&format!("6:::{id}+[]"));
        }
        if let Some(id) = lost_acknowledged(rest) {
            record(dir, json!({ "confirmed": id, "status": 200 }));
        }
    } else if let Some(reply) = text
        .strip_prefix("3:::")
        .and_then(|r| serde_json::from_str::<Value>(r).ok())
        && let Some(id) = reply["id"].as_u64()
    {
        record(dir, json!({ "confirmed": id, "status": reply["status"] }));
    }
}
