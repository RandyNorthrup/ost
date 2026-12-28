// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Trouter's sessions over time: a dropped socket connected again, the
//! backoff between attempts, malformed frames, a push around a reconnect,
//! and the timers of a session (heartbeat and v4/c ping, the activity
//! report's acknowledgement, the unlock debounce, the registrations'
//! renewal, the hourly rotation), run with short [`Timing`]s against
//! scripted sockets. The tests assert what happens and in which order; a
//! wait is checked only where it can't be shorter than its timing (and,
//! for the backoff, against a bound far from the value it is told apart
//! from).

use super::*;
use futures::stream::SplitSink;
use std::sync::Mutex;
use std::time::Instant as StdInstant;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

type Sink = Arc<tokio::sync::Mutex<SplitSink<WsServer, Message>>>;
/// The frames the client sent, by socket (the first socket is 0).
type Log = UnboundedReceiver<(usize, String)>;
type Times = Arc<Mutex<Vec<StdInstant>>>;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Every test's limit: far beyond what any of them takes.
const LIMIT: Duration = Duration::from_secs(30);

/// Teams' timing with a short backoff, so a reconnect doesn't wait.
const QUICK: Timing = Timing {
    backoff_first: ms(20),
    backoff_cap: ms(40),
    after_stable: ms(20),
    ..Timing::TEAMS
};

const CALL_SURL: &str = "https://pub-ent-test-f.trouter.teams.microsoft.com:3443/v4/f/call/";

/// This process's Trouter endpoints and the endpoint state the sessions
/// read (locked, in a call), held for the test; a fresh endpoint state.
async fn exclusive() -> (
    tokio::sync::MutexGuard<'static, ()>,
    tokio::sync::MutexGuard<'static, ()>,
) {
    let endpoints = ENDPOINTS.lock().await;
    let state = crate::api::presence::TEST_STATE.lock().await;
    // (The real endpoint, even where a test before on this thread set none.)
    crate::trouter::test_endpoint::use_real();
    crate::api::presence::forget_published_endpoint();
    crate::api::presence::set_machine_locked(false);
    crate::api::presence::set_call_state(
        &crate::auth::token_hosts::http_client(),
        crate::api::presence::CallState::NotInCall,
    )
    .await;
    (endpoints, state)
}

/// A work account's socket.io Trouter, with its registrar, presence token
/// and endpoint.
fn work_trouter(server: &MockServer) {
    work_services(server);
    trouter(
        server,
        session::WORK_HOST,
        WORK_SOCKET,
        WORK_SURL,
        Some(REGISTRAR),
        "SID1",
    );
}

/// A personal account's calling Trouter (Teams' host) and its registrar.
fn personal_calling_trouter(server: &MockServer) {
    let mut config = signed_in_config();
    config.auth_flow = Some(crate::auth::TEAMS_LIVE_FLOW.into());
    server.sign_in_with(config);
    trouter(
        server,
        session::WORK_HOST,
        WORK_SOCKET,
        CALL_SURL,
        None,
        "CALLSID",
    );
}

/// Negotiates at `url`, each attempt's time kept: refused (503) unless
/// `answers(n)` for the attempt `n` (from 0), then as [`negotiated`].
fn counted_negotiate(
    server: &MockServer,
    url: &str,
    socketio: &str,
    surl: &str,
    registrar: Option<&str>,
    answers: impl Fn(usize) -> bool + Send + Sync + 'static,
) -> Times {
    let times: Times = Arc::default();
    let t = times.clone();
    let reply = negotiated(socketio, surl, registrar);
    server.on("GET", url, move |_| {
        let mut t = t.lock().unwrap();
        let n = t.len();
        t.push(StdInstant::now());
        if answers(n) {
            Reply::json(200, reply.clone())
        } else {
            Reply::text(503, "down")
        }
    });
    times
}

fn attempts(times: &Times) -> usize {
    times.lock().unwrap().len()
}

/// The waits between attempts.
fn gaps(times: &Times) -> Vec<Duration> {
    times
        .lock()
        .unwrap()
        .windows(2)
        .map(|w| w[1] - w[0])
        .collect()
}

/// Answers POSTs to `url` 201 when `ok(n)` for the `n`th (from 0), else
/// 500; their count.
fn counted_registrar(
    server: &MockServer,
    url: &str,
    ok: impl Fn(usize) -> bool + Send + Sync + 'static,
) -> Arc<AtomicUsize> {
    let count = Arc::new(AtomicUsize::new(0));
    let c = count.clone();
    server.on("POST", url, move |_| {
        if ok(c.fetch_add(1, Ordering::SeqCst)) {
            Reply::json(201, json!({}))
        } else {
            Reply::text(500, "no")
        }
    });
    count
}

/// Until `done`, looked at every 10 ms (for at most [`LIMIT`]).
async fn until(what: &str, mut done: impl FnMut() -> bool) {
    tokio::time::timeout(LIMIT, async {
        while !done() {
            tokio::time::sleep(ms(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
}

/// A shutdown that comes once `stop` says so.
fn stopper() -> (
    tokio::sync::watch::Sender<bool>,
    impl Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>,
) {
    let (tx, rx) = tokio::sync::watch::channel(false);
    let shutdown = move || {
        let mut rx = rx.clone();
        Box::pin(async move {
            let _ = rx.wait_for(|stop| *stop).await;
        }) as std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
    };
    (tx, shutdown)
}

/// The id of a `user.activity` report (`5:<id>+::{…}`).
fn report_id(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("5:")?;
    let (id, body) = rest.split_once("+::")?;
    body.contains("\"user.activity\"").then_some(id)
}

/// A report's state ("active" or "inactive").
fn report_state(text: &str) -> String {
    let body: serde_json::Value = serde_json::from_str(text.split_once("::").unwrap().1).unwrap();
    body["args"][0]["state"].as_str().unwrap().to_string()
}

fn is_report(text: &str) -> bool {
    report_id(text).is_some()
}

/// One socket of a scripted Trouter, from the server's side.
struct Peer {
    sink: Sink,
    frames: UnboundedReceiver<String>,
}

impl Peer {
    async fn send(&self, text: impl Into<String>) {
        let _ = self
            .sink
            .lock()
            .await
            .send(Message::text(text.into()))
            .await;
    }

    /// The next frame the client sends that `pick` takes (the others are
    /// passed over).
    async fn next(&mut self, pick: impl Fn(&str) -> bool) -> String {
        loop {
            let text = self.frames.recv().await.expect("the client went away");
            if pick(&text) {
                return text;
            }
        }
    }

    async fn close(&self) {
        let _ = self.sink.lock().await.close().await;
    }
}

/// A Trouter whose sockets each get the handshake (`1::`) and then
/// `script` with the socket's number (from 0). Every frame a client sends
/// is logged by socket, and its `user.activity` reports are acknowledged
/// (`6:::<id>+[]`) when `ack`.
async fn scripted<F, Fut>(server: &MockServer, ack: bool, script: F) -> Log
where
    F: Fn(usize, Peer) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let (log, log_rx) = unbounded_channel();
    let count = Arc::new(AtomicUsize::new(0));
    let script = Arc::new(script);
    ws_server(server, move |_path, ws| {
        let n = count.fetch_add(1, Ordering::SeqCst);
        let (log, script) = (log.clone(), script.clone());
        async move {
            let (sink, mut stream) = ws.split();
            let sink: Sink = Arc::new(tokio::sync::Mutex::new(sink));
            let _ = sink.lock().await.send(Message::text("1::")).await;
            let (mine, frames) = unbounded_channel();
            let acks = sink.clone();
            let reader = tokio::spawn(async move {
                while let Some(Ok(msg)) = stream.next().await {
                    let Message::Text(text) = msg else { continue };
                    let text = text.to_string();
                    if ack && let Some(id) = report_id(&text) {
                        let _ = acks
                            .lock()
                            .await
                            .send(Message::text(format!("6:::{id}+[]")))
                            .await;
                    }
                    let _ = log.send((n, text.clone()));
                    let _ = mine.send(text);
                }
            });
            (*script)(n, Peer { sink, frames }).await;
            let _ = reader.await;
        }
    })
    .await;
    log_rx
}

/// What socket `n` sent, as logged so far.
fn sent_by(log: &mut Log, n: usize, kept: &mut Vec<(usize, String)>) -> Vec<String> {
    while let Ok(f) = log.try_recv() {
        kept.push(f);
    }
    kept.iter()
        .filter(|(s, _)| *s == n)
        .map(|(_, t)| t.clone())
        .collect()
}

/// A chat push carrying `m`.
fn chat_push(id: i64, m: &str) -> (String, String) {
    let chat = json!({"resourceType": "NewMessage", "resource": {"content": m}}).to_string();
    (data(id, "/v4/f/abc/messaging", &chat), chat)
}

fn reply(id: i64) -> String {
    format!(r#"3:::{{"id":{id},"status":200}}"#)
}

/// The events of `kind` carrying `m` published since `rx` subscribed.
fn published(rx: &mut Receiver<Event>, kind: EventKind, m: &str) -> Vec<String> {
    marked(rx, m)
        .into_iter()
        .filter(|(k, _)| *k == kind)
        .map(|(_, j)| j)
        .collect()
}

// ---- Reconnects ----

/// A socket the server drops is connected again after the backoff, as a
/// new session (negotiated, registered, reported active again), and a
/// push on the new socket is confirmed and published.
#[tokio::test]
async fn a_dropped_socket_is_connected_again_and_its_pushes_handled() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let m = marker();
    let (push, chat) = chat_push(5, &m);
    let mut log = scripted(&server, true, move |n, mut peer| {
        let push = push.clone();
        async move {
            peer.next(is_report).await;
            if n == 0 {
                peer.close().await;
                return;
            }
            peer.send(push).await;
        }
    })
    .await;
    let mut events = crate::event_hub::subscribe();
    let (stop, shutdown) = stopper();
    let mut kept = Vec::new();
    let driver = async {
        while sent_by(&mut log, 1, &mut kept)
            .iter()
            .all(|f| *f != reply(5))
        {
            tokio::time::sleep(ms(10)).await;
        }
        stop.send(true).unwrap();
    };
    let (ended, ()) = tokio::time::timeout(LIMIT, async {
        tokio::join!(listen_with(QUIET, &QUICK, shutdown), driver)
    })
    .await
    .expect("the reconnect, the push and the shutdown");
    ended.unwrap();

    assert_eq!(
        server
            .requests_to("https://go.trouter.teams.microsoft.com/v4/a")
            .len(),
        2
    );
    assert_eq!(crate::test_support::websockets_opened().len(), 2);
    // Each session reported the user active and was registered.
    assert!(is_report(&sent_by(&mut log, 0, &mut kept)[0]));
    assert!(is_report(&sent_by(&mut log, 1, &mut kept)[0]));
    assert_eq!(server.requests_to(REGISTRAR).len(), 6);
    assert_eq!(published(&mut events, EventKind::Chat, &m), [chat]);
}

/// Sessions that fail are tried again after the backoff, doubled after
/// each failure up to its cap.
#[tokio::test]
async fn failed_sessions_wait_longer_each_time_up_to_the_cap() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let times = counted_negotiate(
        &server,
        "https://go.trouter.teams.microsoft.com/v4/a",
        WORK_SOCKET,
        WORK_SURL,
        Some(REGISTRAR),
        |_| false,
    );
    let t = Timing {
        backoff_first: ms(100),
        backoff_cap: ms(400),
        ..Timing::TEAMS
    };
    let watched = times.clone();
    let shutdown = move || {
        let watched = watched.clone();
        async move { until("six attempts", || attempts(&watched) >= 6).await }
    };
    tokio::time::timeout(LIMIT, listen_with(QUIET, &t, shutdown))
        .await
        .expect("shut down")
        .unwrap();

    let g = gaps(&times);
    assert_eq!(g.len(), 5, "{g:?}");
    // Doubled: 100, 200, 400 ms at least...
    assert!(g[0] >= ms(100), "{g:?}");
    assert!(g[1] >= ms(200), "{g:?}");
    assert!(g[2] >= ms(400), "{g:?}");
    // ...then held at 400: 800 ms for the two (not 800 and 1600 ms; the
    // 2200 leaves the rest for a slow machine).
    assert!(g[3] >= ms(400) && g[4] >= ms(400), "{g:?}");
    assert!(g[3] + g[4] < ms(2200), "{g:?}");
}

/// A session that lasted (here 1 s) starts the backoff again from its
/// first wait: the next failure waits that, not the long wait the
/// failures before it had reached. A short one doesn't.
#[tokio::test]
async fn a_stable_session_starts_the_backoff_again() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    // Failures, a short session (the third attempt), failures (waits 50
    // to 800 ms: the backoff is 1.6 s after them), a session that lasts
    // (the sixth), then failures again.
    let times = counted_negotiate(
        &server,
        "https://go.trouter.teams.microsoft.com/v4/a",
        WORK_SOCKET,
        WORK_SURL,
        Some(REGISTRAR),
        |n| n == 2 || n == 5,
    );
    let _log = scripted(&server, true, |n, mut peer| async move {
        peer.next(is_report).await;
        tokio::time::sleep(ms(if n == 0 { 150 } else { 1500 })).await;
        peer.close().await;
    })
    .await;
    let t = Timing {
        backoff_first: ms(50),
        backoff_cap: ms(1600),
        stable: ms(1000),
        after_stable: ms(20),
        ..Timing::TEAMS
    };
    let watched = times.clone();
    let shutdown = move || {
        let watched = watched.clone();
        async move { until("eight attempts", || attempts(&watched) >= 8).await }
    };
    tokio::time::timeout(LIMIT, listen_with(QUIET, &t, shutdown))
        .await
        .expect("shut down")
        .unwrap();

    let g = gaps(&times);
    assert_eq!(g.len(), 7, "{g:?}");
    // The short session didn't start the backoff again: 200 ms after it
    // (with its 150), then 400 and 800 (started again: 50 and 100).
    assert!(g[2] >= ms(350), "{g:?}");
    assert!(g[3] >= ms(400) && g[4] >= ms(800), "{g:?}");
    // The session lasted.
    assert!(g[5] >= ms(1500), "{g:?}");
    // The failure after it waited 50 ms, not 1.6 s (the 1500 leaves the
    // rest for a slow machine).
    assert!(g[6] >= ms(50), "{g:?}");
    assert!(g[6] < ms(1500), "{g:?}");
    assert_eq!(crate::test_support::websockets_opened().len(), 2);
}

/// A personal account's calling socket backs off as the chat socket does,
/// doubling (a short session too), and starts again from the first wait
/// after a session that lasted.
#[tokio::test]
async fn the_calling_socket_backs_off_and_starts_again_after_a_stable_session() {
    let _held = exclusive().await;
    let server = MockServer::start();
    personal_calling_trouter(&server);
    // (The chat socket fails throughout, at its own backoff.)
    server.on("GET", "https://go.trouter.skype.com/v4/a", |_| {
        Reply::text(503, "down")
    });
    server.json(
        "POST",
        registrar::PERSONAL_CALLING_REGISTRAR,
        201,
        json!({}),
    );
    let times = counted_negotiate(
        &server,
        "https://go.trouter.teams.microsoft.com/v4/a",
        WORK_SOCKET,
        CALL_SURL,
        None,
        |n| n == 2 || n == 4,
    );
    // The third attempt is a short session, which ends as a calling
    // session ends, Ok with its reason; the fifth lasts. (`n` counts the
    // sockets.)
    let _log = scripted(&server, true, |n, peer| async move {
        tokio::time::sleep(ms(if n == 0 { 150 } else { 1500 })).await;
        peer.close().await;
    })
    .await;
    let t = Timing {
        backoff_first: ms(50),
        backoff_cap: ms(1600),
        stable: ms(1000),
        ..Timing::TEAMS
    };
    let watched = times.clone();
    let shutdown = move || {
        let watched = watched.clone();
        async move { until("seven calling attempts", || attempts(&watched) >= 7).await }
    };
    tokio::time::timeout(LIMIT, listen_with(QUIET, &t, shutdown))
        .await
        .expect("shut down")
        .unwrap();

    let g = gaps(&times);
    assert_eq!(g.len(), 6, "{g:?}");
    // Doubling: 50, 100 ms; the short session didn't start it again: 200
    // ms after it (with its 150), then 400 (started again: 50 and 100).
    for (i, at_least) in [50, 100, 350, 400].into_iter().enumerate() {
        assert!(g[i] >= ms(at_least), "{g:?}");
    }
    // The session lasted; the waits after it are 50 ms, then 100. Not
    // started again they would be 800 and 1600: the 1500 leaves the rest
    // for a slow machine.
    assert!(g[4] >= ms(1500), "{g:?}");
    assert!(g[5] >= ms(100), "{g:?}");
    assert!(g[5] < ms(1500), "{g:?}");
    assert_eq!(
        server
            .requests_to(registrar::PERSONAL_CALLING_REGISTRAR)
            .len(),
        4
    );
}

// ---- What a session is sent ----

/// Frames that aren't what they say are passed over and the session goes
/// on: text that is no frame, a data frame that isn't JSON, one said to be
/// gzip that isn't (confirmed, as delivered, but not published), an event
/// that isn't JSON and one wrapped deeper than Teams wraps (acknowledged,
/// not published). A good push after them is confirmed and published once.
#[tokio::test]
async fn malformed_frames_are_passed_over_and_the_session_goes_on() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let m = marker();
    let (good, chat) = chat_push(14, &m);
    let bad_chat = json!({"resourceType": "NewMessage", "resource": {"content": m}}).to_string();
    let not_gzip = format!(
        "3:::{}",
        json!({"id": 11, "method": "POST", "url": "/v4/f/abc/messaging",
            "headers": {"X-Microsoft-Skype-Content-Encoding": "gzip"}, "body": bad_chat})
    );
    let mut nested = bad_chat.clone();
    for _ in 0..=MAX_WRAPPING {
        nested = json!({"gp": b64(&nested)}).to_string();
    }
    let frames = vec![
        format!("garbage {m}"),
        format!("3:::{{broken {m}"),
        not_gzip,
        format!("5:12::{{not json {m}"),
        format!("5:13::{nested}"),
        good,
    ];
    let mut log = scripted(&server, true, move |_, mut peer| {
        let frames = frames.clone();
        async move {
            peer.next(is_report).await;
            for f in frames {
                peer.send(f).await;
            }
            peer.next(|f| f == reply(14)).await;
            peer.close().await;
        }
    })
    .await;
    let mut events = crate::event_hub::subscribe();
    let ended = tokio::time::timeout(LIMIT, connect_and_run_inner(QUIET, &Timing::TEAMS, &never))
        .await
        .expect("the session ends");
    let err = ended_with(ended);
    assert!(
        format!("{err:#}").contains("WebSocket closed by server"),
        "{err:#}"
    );
    let mut kept = Vec::new();
    let answers: Vec<String> = sent_by(&mut log, 0, &mut kept)
        .into_iter()
        .filter(|f| !is_report(f))
        .collect();
    assert_eq!(
        answers,
        [reply(11), "6:12::".into(), "6:13::".into(), reply(14)]
    );
    assert_eq!(published(&mut events, EventKind::Chat, &m), [chat]);
}

/// A push confirmed on a socket that then drops, and delivered again on
/// the next socket, is published once per delivery and confirmed each
/// time; a push new on the next socket once. Trouter's side only: what
/// the app does with a push delivered twice is TASK-1135's. A message
/// loss on the new socket is told once per tag and acknowledged each time.
#[tokio::test]
async fn a_push_around_a_reconnect_is_published_once_per_delivery() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let (m_a, m_b) = (marker(), marker());
    let (push_a, chat_a) = chat_push(5, &m_a);
    let (push_b, chat_b) = chat_push(6, &m_b);
    let loss = r#"{"name":"trouter.message_loss","args":[{"droppedIndicators":[{"tag":"messaging","etag":"2026-12-24T08:00:00.1Z"}]}]}"#;
    let mut log = scripted(&server, true, move |n, mut peer| {
        let (push_a, push_b) = (push_a.clone(), push_b.clone());
        async move {
            peer.next(is_report).await;
            peer.send(push_a).await;
            peer.next(|f| f == reply(5)).await;
            if n == 0 {
                peer.close().await;
                return;
            }
            peer.send(push_b).await;
            peer.next(|f| f == reply(6)).await;
            for id in [7, 8] {
                peer.send(format!("5:{id}::{loss}")).await;
                peer.next(|f| f.contains("trouter.processed_message_loss"))
                    .await;
            }
        }
    })
    .await;
    let mut events = crate::event_hub::subscribe();
    let (stop, shutdown) = stopper();
    let mut kept = Vec::new();
    let driver = async {
        while sent_by(&mut log, 1, &mut kept)
            .iter()
            .filter(|f| f.contains("trouter.processed_message_loss"))
            .count()
            < 2
        {
            tokio::time::sleep(ms(10)).await;
        }
        stop.send(true).unwrap();
    };
    let (ended, ()) = tokio::time::timeout(LIMIT, async {
        tokio::join!(listen_with(QUIET, &QUICK, shutdown), driver)
    })
    .await
    .expect("both sessions and the shutdown");
    ended.unwrap();

    let mut confirmed = |n| {
        sent_by(&mut log, n, &mut kept)
            .into_iter()
            .filter(|f| f.starts_with("3:::"))
            .collect::<Vec<_>>()
    };
    assert_eq!(confirmed(0), [reply(5)]);
    assert_eq!(confirmed(1), [reply(5), reply(6)]);
    let mut all = Vec::new();
    while let Ok(e) = events.try_recv() {
        if e.json.contains(&m_a) || e.json.contains(&m_b) || e.kind == EventKind::MessageLoss {
            all.push((e.kind, e.json));
        }
    }
    assert_eq!(
        all,
        [
            (EventKind::Chat, chat_a.clone()),
            (EventKind::Chat, chat_a),
            (EventKind::Chat, chat_b),
            (
                EventKind::MessageLoss,
                r#"{"tags":["messaging"]}"#.to_string()
            ),
        ]
    );
}

// ---- The session's timers ----

/// socket.io: the client's heartbeat (`2::`) goes out on its interval,
/// and a socket that brings in nothing for the read idle time is given up.
#[tokio::test]
async fn heartbeats_go_out_and_a_silent_socket_is_given_up() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let mut log = scripted(&server, true, |_, mut peer| async move {
        peer.next(is_report).await;
        // Nothing from here on.
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let t = Timing {
        heartbeat: ms(100),
        read_idle: ms(1000),
        ..Timing::TEAMS
    };
    let ended = tokio::time::timeout(LIMIT, connect_and_run_inner(QUIET, &t, &never))
        .await
        .expect("the session ends");
    let err = ended_with(ended);
    assert!(
        format!("{err:#}").contains("Trouter sent nothing for"),
        "{err:#}"
    );
    let mut kept = Vec::new();
    let sent = sent_by(&mut log, 0, &mut kept);
    assert!(is_report(&sent[0]), "{sent:?}");
    let beats = sent[1..].iter().filter(|f| *f == "2::").count();
    assert_eq!(beats, sent.len() - 1, "{sent:?}");
    assert!(beats >= 3, "{sent:?}");
}

/// The activity report goes out at connect and again after the second
/// report's wait; each must be acknowledged, and one that isn't ends the
/// session.
#[tokio::test]
async fn each_activity_report_must_be_acknowledged() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let mut log = scripted(&server, false, |_, mut peer| async move {
        let first = peer.next(is_report).await;
        peer.send(format!("6:::{}+[]", report_id(&first).unwrap()))
            .await;
        // The second: not acknowledged.
        peer.next(is_report).await;
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let t = Timing {
        second_report: ms(200),
        ack: ms(300),
        read_idle: ms(5000),
        ..Timing::TEAMS
    };
    let ended = tokio::time::timeout(LIMIT, connect_and_run_inner(QUIET, &t, &never))
        .await
        .expect("the session ends");
    let err = ended_with(ended);
    assert!(
        format!("{err:#}").contains("user.activity not acknowledged"),
        "{err:#}"
    );
    let mut kept = Vec::new();
    let reports: Vec<String> = sent_by(&mut log, 0, &mut kept)
        .into_iter()
        .filter(|f| is_report(f))
        .collect();
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert_eq!(report_id(&reports[0]), Some("1"));
    assert_eq!(report_id(&reports[1]), Some("2"));
    assert!(reports.iter().all(|r| report_state(r) == "active"));
}

/// Locking is reported at once; an unlock only once it has lasted the
/// debounce (one undone within it isn't reported at all), and then with
/// Teams' state publish to the presence service.
#[tokio::test]
async fn a_lock_is_reported_at_once_and_an_unlock_once_it_lasts() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let mut log = scripted(&server, true, |_, mut peer| async move {
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    // (No second report, sent 10 s after the first with the state then,
    // to stand in for the lock's.)
    let t = Timing {
        unlock_debounce: ms(300),
        second_report: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let (stop, shutdown) = stopper();
    let mut kept = Vec::new();
    let reports = |log: &mut Log, kept: &mut Vec<(usize, String)>| -> Vec<String> {
        sent_by(log, 0, kept)
            .into_iter()
            .filter(|f| is_report(f))
            .map(|f| report_state(&f))
            .collect()
    };
    let state_publishes = || {
        server
            .requests_to("https://presence.teams.microsoft.com/v1/me/endpoints/")
            .iter()
            .filter(|r| {
                r.header("x-ms-client-caller") == Some("presence-sync-strategy:AppStateChanged")
            })
            .count()
    };
    let driver = async {
        until("the first report", || {
            !reports(&mut log, &mut kept).is_empty()
        })
        .await;
        crate::api::presence::set_machine_locked(true);
        until("the lock's report", || {
            reports(&mut log, &mut kept).len() == 2
        })
        .await;
        // An unlock undone at once: nothing.
        crate::api::presence::set_machine_locked(false);
        crate::api::presence::set_machine_locked(true);
        tokio::time::sleep(ms(600)).await;
        assert_eq!(reports(&mut log, &mut kept), ["active", "inactive"]);
        assert_eq!(state_publishes(), 0);
        let unlocked = StdInstant::now();
        crate::api::presence::set_machine_locked(false);
        until("the unlock's report", || {
            reports(&mut log, &mut kept).len() == 3
        })
        .await;
        let waited = unlocked.elapsed();
        until("the state publish", || state_publishes() == 1).await;
        stop.send(true).unwrap();
        waited
    };
    let (ended, waited) = tokio::time::timeout(LIMIT, async {
        tokio::join!(connect_and_run_inner(QUIET, &t, &shutdown), driver)
    })
    .await
    .expect("the reports and the shutdown");
    assert!(matches!(ended, Ok(DisconnectReason::Shutdown)));
    assert!(waited >= ms(300), "{waited:?}");
    assert_eq!(
        reports(&mut log, &mut kept),
        ["active", "inactive", "active"]
    );
}

/// The registrations are renewed before their TTL runs out (each renewal
/// tried three times); when every try fails, with no call on, the session
/// ends.
#[tokio::test]
async fn registrations_are_renewed_and_a_failed_renewal_ends_the_session() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    // The session's three registrations and a renewal's three, then none.
    let posts = counted_registrar(&server, REGISTRAR, |n| n < 6);
    let _log = scripted(&server, true, |_, mut peer| async move {
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let t = Timing {
        work_ttl: ms(500),
        renew_before: ms(100),
        re_register_waits: [Duration::ZERO, ms(50), ms(50)],
        ..Timing::TEAMS
    };
    let ended = tokio::time::timeout(LIMIT, connect_and_run_inner(QUIET, &t, &never))
        .await
        .expect("the session ends");
    let err = ended_with(ended);
    assert!(
        format!("{err:#}").contains("Re-registration failed"),
        "{err:#}"
    );
    // 3 at connect, 3 renewed, then 3 tries of one registration.
    assert_eq!(posts.load(Ordering::SeqCst), 9);
}

/// During a call the session holds on: a renewal that failed every try is
/// tried again later instead of reconnecting, and the hourly rotation
/// waits; once the call is over the rotation replaces the session.
#[tokio::test]
async fn during_a_call_a_failed_renewal_is_retried_and_the_rotation_waits() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    // At connect, then the first renewal's three tries fail, then all go.
    let posts = counted_registrar(&server, REGISTRAR, |n| !(3..6).contains(&n));
    let _log = scripted(&server, true, |_, mut peer| async move {
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let http = crate::auth::token_hosts::http_client();
    crate::api::presence::set_call_state(&http, crate::api::presence::CallState::InCall).await;
    let t = Timing {
        work_ttl: ms(500),
        renew_before: ms(100),
        re_register_waits: [Duration::ZERO, ms(50), ms(50)],
        re_register_retry: ms(100),
        session_max_age: ms(300),
        rotation_retry: ms(100),
        ..Timing::TEAMS
    };
    let driver = async {
        // The retry's three registrations went through.
        until("the retried renewal", || posts.load(Ordering::SeqCst) >= 9).await;
        let ended_call = StdInstant::now();
        crate::api::presence::set_call_state(&http, crate::api::presence::CallState::NotInCall)
            .await;
        ended_call
    };
    let (ended, ended_call) = tokio::time::timeout(LIMIT, async {
        tokio::join!(
            async {
                let r = connect_and_run_inner(QUIET, &t, &never).await;
                (r, StdInstant::now())
            },
            driver
        )
    })
    .await
    .expect("the session ends");
    let (ended, at) = ended;
    // Not before the call was over.
    assert!(at >= ended_call);
    let err = match ended {
        Ok(DisconnectReason::Error(e)) | Err(e) => e,
        Ok(DisconnectReason::Shutdown) => panic!("shut down"),
    };
    assert!(
        format!("{err:#}").contains("Session max age reached"),
        "{err:#}"
    );
}

/// The calling socket's heartbeat goes out, its registrations are renewed
/// before their TTL, and a renewal that fails every try with no call on
/// ends its session.
#[tokio::test]
async fn the_calling_socket_heartbeats_and_renews_its_registrations() {
    let _held = exclusive().await;
    let server = MockServer::start();
    personal_calling_trouter(&server);
    // Its two registrations, a renewal's two, then none.
    let posts = counted_registrar(&server, registrar::PERSONAL_CALLING_REGISTRAR, |n| n < 4);
    let mut log = scripted(&server, true, |_, mut peer| async move {
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let t = Timing {
        heartbeat: ms(100),
        personal_ttl: ms(500),
        renew_before: ms(100),
        re_register_waits: [Duration::ZERO, ms(50), ms(50)],
        ..Timing::TEAMS
    };
    let ended = tokio::time::timeout(LIMIT, calling_session(QUIET, &t, &never))
        .await
        .expect("the session ends");
    // (The calling socket's session ends Ok with its reason.)
    let err = match ended {
        Ok(DisconnectReason::Error(e)) | Err(e) => e,
        Ok(DisconnectReason::Shutdown) => panic!("shut down"),
    };
    assert!(
        format!("{err:#}").contains("Calling re-registration failed"),
        "{err:#}"
    );
    assert_eq!(posts.load(Ordering::SeqCst), 7);
    let mut kept = Vec::new();
    let sent = sent_by(&mut log, 0, &mut kept);
    assert!(sent.iter().all(|f| f == "2::"), "{sent:?}");
    assert!(sent.len() >= 3, "{sent:?}");
}

/// During a call the calling socket holds on too: a failed renewal is
/// tried again later, and its rotation waits for the call to be over.
#[tokio::test]
async fn the_calling_socket_waits_for_the_call_before_rotating() {
    let _held = exclusive().await;
    let server = MockServer::start();
    personal_calling_trouter(&server);
    let posts = counted_registrar(&server, registrar::PERSONAL_CALLING_REGISTRAR, |n| {
        !(2..5).contains(&n)
    });
    let _log = scripted(&server, true, |_, mut peer| async move {
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let http = crate::auth::token_hosts::http_client();
    crate::api::presence::set_call_state(&http, crate::api::presence::CallState::InCall).await;
    let t = Timing {
        personal_ttl: ms(500),
        renew_before: ms(100),
        re_register_waits: [Duration::ZERO, ms(50), ms(50)],
        re_register_retry: ms(100),
        session_max_age: ms(300),
        rotation_retry: ms(100),
        ..Timing::TEAMS
    };
    let driver = async {
        until("the retried renewal", || posts.load(Ordering::SeqCst) >= 7).await;
        let ended_call = StdInstant::now();
        crate::api::presence::set_call_state(&http, crate::api::presence::CallState::NotInCall)
            .await;
        ended_call
    };
    let ((ended, at), ended_call) = tokio::time::timeout(LIMIT, async {
        tokio::join!(
            async {
                let r = calling_session(QUIET, &t, &never).await;
                (r, StdInstant::now())
            },
            driver
        )
    })
    .await
    .expect("the session ends");
    assert!(at >= ended_call);
    let err = match ended {
        Ok(DisconnectReason::Error(e)) | Err(e) => e,
        Ok(DisconnectReason::Shutdown) => panic!("shut down"),
    };
    assert!(
        format!("{err:#}").contains("Session max age reached"),
        "{err:#}"
    );
}

// ---- v4/c ----

/// A v4/c session's script after `user.authenticate`: `trouter.connected`
/// (the `ccid`), its `user.activity` report acknowledged by the server.
async fn v4c_connected(peer: &mut Peer, ccid: &str) -> String {
    let auth = peer.next(|f| f.contains("user.authenticate")).await;
    peer.send(trouter_connected(ccid)).await;
    peer.next(is_report).await;
    auth
}

/// v4/c: Teams' ping goes out on its interval and must be acknowledged; a
/// ping left unanswered ends the session.
#[tokio::test]
async fn a_v4c_ping_must_be_answered() {
    let _held = exclusive().await;
    v4c::test_wire::set_v4c(true);
    let server = MockServer::start();
    work_services(&server);
    server.on("GET", CHECK, |_| Reply::text(200, "Trouter"));
    let (tx, mut pings) = unbounded_channel::<String>();
    let _log = scripted(&server, true, move |_, mut peer| {
        let tx = tx.clone();
        async move {
            v4c_connected(&mut peer, "cc-1").await;
            for answered in [true, true, false] {
                let ping = peer.next(|f| f.contains(r#"{"name":"ping"}"#)).await;
                let id = ping
                    .strip_prefix("5:")
                    .and_then(|r| r.split_once("+::"))
                    .unwrap()
                    .0
                    .to_string();
                if answered {
                    peer.send(format!("6:::{id}+[]")).await;
                }
                let _ = tx.send(id);
            }
            while peer.frames.recv().await.is_some() {}
        }
    })
    .await;
    let t = Timing {
        ping: ms(100),
        pong: ms(300),
        ..Timing::TEAMS
    };
    let ended = tokio::time::timeout(LIMIT, connect_and_run_inner(QUIET, &t, &never))
        .await
        .expect("the session ends");
    v4c::test_wire::set_v4c(false);
    let err = ended_with(ended);
    assert!(
        format!("{err:#}").contains("ping not acknowledged"),
        "{err:#}"
    );
    let mut ids = Vec::new();
    while let Ok(id) = pings.try_recv() {
        ids.push(id.parse::<u32>().unwrap());
    }
    // Three pings, each with an id of its own.
    assert_eq!(ids.len(), 3, "{ids:?}");
    assert!(ids[0] < ids[1] && ids[1] < ids[2], "{ids:?}");
}

/// v4/c: the server's ask to reconnect ends the session; to this socket
/// (`target: self`) the saved connection parameters are kept for the next
/// one, elsewhere they're dropped. A "dup" disconnect ends it too, and a
/// second within ten seconds drops them.
#[tokio::test]
async fn v4c_reconnect_asks_and_disconnects_keep_or_drop_the_saved_parameters() {
    let _held = exclusive().await;
    v4c::test_wire::set_v4c(true);
    let server = MockServer::start();
    work_services(&server);
    server.on("GET", CHECK, |_| Reply::text(200, "Trouter"));
    let ends = [
        r#"5:::{"name":"trouter.reconnect","args":[{"target":"self"}]}"#,
        r#"5:::{"name":"trouter.reconnect","args":[{"target":"elsewhere"}]}"#,
        r#"0::{"reason":"dup"}"#,
        r#"0::{"reason":"dup"}"#,
        "",
    ];
    let (tx, mut auths) = unbounded_channel::<(usize, String)>();
    let _log = scripted(&server, true, move |n, mut peer| {
        let tx = tx.clone();
        async move {
            let auth = v4c_connected(&mut peer, &format!("cc-{n}")).await;
            let _ = tx.send((n, auth));
            match ends[n] {
                "" => peer.close().await,
                end => peer.send(end).await,
            }
            while peer.frames.recv().await.is_some() {}
        }
    })
    .await;
    let mut errors = Vec::new();
    for _ in 0..5 {
        let ended = tokio::time::timeout(LIMIT, connect_and_run_inner(QUIET, &QUICK, &never))
            .await
            .expect("the session ends");
        errors.push(format!("{:#}", ended_with(ended)));
    }
    v4c::test_wire::set_v4c(false);
    for (err, want) in errors.iter().zip([
        "Trouter asked for a reconnect",
        "Trouter asked for a reconnect",
        "Trouter closed the socket (dup)",
        "Trouter closed the socket (dup)",
        "WebSocket closed by server",
    ]) {
        assert!(err.contains(want), "{errors:?}");
    }
    let mut saved = Vec::new();
    while let Ok((n, auth)) = auths.try_recv() {
        let v: serde_json::Value =
            serde_json::from_str(auth.strip_prefix("5:::").unwrap()).unwrap();
        saved.push((n, v["args"][0].get("connectparams").is_some()));
    }
    assert_eq!(
        saved,
        [(0, false), (1, true), (2, false), (3, true), (4, false)]
    );
}

#[cfg(test)]
#[path = "mod_failures_tests.rs"]
mod failures_tests;
