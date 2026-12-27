// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What Trouter's sessions do when something around them fails or isn't
//! as expected: the presence service down, a registration refused after a
//! message loss, a socket that breaks as something is being sent, a lapsed
//! token, a shutdown between two sessions; and which pushes go where.
//!
//! Beside `mod_session_tests.rs`, with its scripted sockets.

use super::*;
use std::process::Command;
use tokio::sync::Notify;

const PRESENCE_ENDPOINT: &str = "https://presence.teams.microsoft.com/v1/me/endpoints/";
const REPORT_ACTIVITY: &str = "https://presence.teams.microsoft.com/v1/me/reportmyactivity/";
const LOGIN: &str = "https://login.microsoftonline.com/";
const AUTHZ: &str = "https://teams.microsoft.com/api/authsvc/v1.0/authz";
const NEGOTIATE: &str = "https://go.trouter.teams.microsoft.com/v4/a";

/// A message loss of one flow.
const LOSS: &str = r#"{"name":"trouter.message_loss","args":[{"droppedIndicators":[{"tag":"messaging","etag":"2026-12-26T08:00:00.1Z"}]}]}"#;

fn is_loss_ack(text: &str) -> bool {
    text.contains("trouter.processed_message_loss")
}

/// Lets the session (a part of the test's own task) take in what just
/// changed.
async fn settle() {
    for _ in 0..3 {
        tokio::task::yield_now().await;
    }
}

/// `d` of tokio's time, gone by at once.
async fn pass(d: Duration) {
    tokio::time::pause();
    tokio::time::advance(d).await;
    tokio::time::resume();
    settle().await;
}

/// Breaks the connection off (a reset: what is sent next on the other
/// side fails), after what was sent before.
fn break_off(ws: WsServer) {
    ws.get_ref().set_zero_linger().unwrap();
    drop(ws);
}

/// The message losses told since `rx` subscribed.
fn losses_told(rx: &mut Receiver<Event>) -> Vec<String> {
    let mut told = Vec::new();
    loop {
        match rx.try_recv() {
            Ok(e) if e.kind == EventKind::MessageLoss => told.push(e.json),
            Ok(_) | Err(TryRecvError::Lagged(_)) => {}
            Err(_) => return told,
        }
    }
}

/// Runs a session to its end, which an error is.
async fn session_error(t: &Timing) -> String {
    let ended = tokio::time::timeout(LIMIT, connect_and_run_inner(QUIET, t, &never))
        .await
        .expect("the session ends");
    format!("{:#}", ended_with(ended))
}

// ---- What a session does without ----

/// The presence service failing costs a session nothing else: its
/// endpoint, the hourly heartbeat (tried again the next time) and an
/// unlock's state publish are refused, and the socket goes on reporting
/// and taking pushes.
#[tokio::test]
async fn a_presence_service_that_fails_doesnt_end_the_session() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    server.on("PUT", PRESENCE_ENDPOINT, |_| Reply::text(500, "no"));
    let beats = counted_registrar(&server, REPORT_ACTIVITY, |n| n > 0);
    let m = marker();
    let (push, chat) = chat_push(5, &m);
    let bring = Arc::new(Notify::new());
    let brought = bring.clone();
    let mut log = scripted(&server, true, move |_, mut peer| {
        let (push, brought) = (push.clone(), brought.clone());
        async move {
            brought.notified().await;
            peer.send(push).await;
            while peer.frames.recv().await.is_some() {}
        }
    })
    .await;
    let t = Timing {
        presence_heartbeat: ms(50),
        unlock_debounce: ms(20),
        second_report: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let refused = |caller: &str| {
        server
            .requests_to(PRESENCE_ENDPOINT)
            .iter()
            .filter(|r| r.header("x-ms-client-caller") == Some(caller))
            .count()
    };
    let mut events = crate::event_hub::subscribe();
    let (stop, shutdown) = stopper();
    let mut kept = Vec::new();
    let driver = async {
        until("the heartbeat after the refused one", || {
            beats.load(Ordering::SeqCst) >= 2
        })
        .await;
        crate::api::presence::set_machine_locked(true);
        until("the lock's report", || {
            sent_by(&mut log, 0, &mut kept)
                .iter()
                .any(|f| is_report(f) && report_state(f) == "inactive")
        })
        .await;
        crate::api::presence::set_machine_locked(false);
        until("the unlock's state publish", || {
            refused("presence-sync-strategy:AppStateChanged") == 1
        })
        .await;
        bring.notify_one();
        until("the push's reply", || {
            sent_by(&mut log, 0, &mut kept).contains(&reply(5))
        })
        .await;
        stop.send(true).unwrap();
    };
    let (ended, ()) = tokio::time::timeout(LIMIT, async {
        tokio::join!(connect_and_run_inner(QUIET, &t, &shutdown), driver)
    })
    .await
    .expect("the push and the shutdown");
    assert!(matches!(ended, Ok(DisconnectReason::Shutdown)));

    assert_eq!(refused("presence-sync-strategy:TrouterStateChanged"), 1);
    assert_eq!(published(&mut events, EventKind::Chat, &m), [chat]);
    let epid = server.requests_to(NEGOTIATE)[0].query("epid").unwrap();
    let beat = &server.requests_to(REPORT_ACTIVITY)[1];
    assert_eq!(beat.json(), json!({"endpointId": epid, "isActive": true}));
    // One session throughout.
    assert_eq!(crate::test_support::websockets_opened().len(), 1);
}

/// What a socket brings around a message loss: a report cut short, the
/// report twice, then a push; and what the client sent for them.
async fn session_with_losses(server: &MockServer) -> (Vec<String>, Vec<String>) {
    let m = marker();
    let (push, _) = chat_push(14, &m);
    let mut log = scripted(server, true, move |_, mut peer| {
        let push = push.clone();
        async move {
            peer.next(is_report).await;
            peer.send(format!("5:11::{}", &LOSS[..60])).await;
            for id in [12, 13] {
                peer.send(format!("5:{id}::{LOSS}")).await;
                peer.next(is_loss_ack).await;
            }
            peer.send(push).await;
            peer.next(|f| f == reply(14)).await;
            peer.close().await;
        }
    })
    .await;
    let mut events = crate::event_hub::subscribe();
    let err = session_error(&Timing::TEAMS).await;
    assert!(err.contains("WebSocket closed by server"), "{err}");
    let sent = sent_by(&mut log, 0, &mut Vec::new())
        .into_iter()
        .filter(|f| !is_report(f))
        .map(|f| {
            if is_loss_ack(&f) {
                "processed".into()
            } else {
                f
            }
        })
        .collect();
    (sent, losses_told(&mut events))
}

/// What every session sends for [`session_with_losses`]: each event's
/// socket.io ack, a loss it could read processed, the push confirmed.
fn loss_answers() -> Vec<String> {
    let mut want: Vec<String> = ["6:11::", "6:12::", "processed", "6:13::", "processed"]
        .map(str::to_string)
        .to_vec();
    want.push(reply(14));
    want
}

/// After a message loss the chat entry is registered again, once a
/// session; refused, the session goes on. A report that can't be read is
/// neither told nor processed.
#[tokio::test]
async fn a_refused_registration_after_a_message_loss_doesnt_end_the_session() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let posts = counted_registrar(&server, REGISTRAR, |n| n < 3);
    let (sent, told) = session_with_losses(&server).await;
    assert_eq!(sent, loss_answers());
    assert_eq!(told, [r#"{"tags":["messaging"]}"#]);
    let regs = requests(&server, REGISTRAR, 4).await;
    assert_eq!(
        regs[3].json()["clientDescription"]["templateKey"],
        "TeamsCDLWebWorker_1.9"
    );
    // (Once for the three reports.)
    assert_eq!(posts.load(Ordering::SeqCst), 4);
}

/// A session that named no registrar registers at the default one, and
/// has nowhere to register again at after a loss: the loss is told and
/// processed all the same.
#[tokio::test]
async fn a_message_loss_without_a_registrar_registers_nothing_again() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_services(&server);
    trouter(
        &server,
        session::WORK_HOST,
        WORK_SOCKET,
        WORK_SURL,
        None,
        "SID1",
    );
    let default_registrar = crate::api::better_together::REGISTRAR_URL;
    server.json("POST", default_registrar, 201, json!({}));
    let (sent, told) = session_with_losses(&server).await;
    assert_eq!(sent, loss_answers());
    assert_eq!(told, [r#"{"tags":["messaging"]}"#]);
    assert_eq!(server.requests_to(default_registrar).len(), 3);
}

/// A personal account's chat socket never registers the work client's
/// chat entry, whatever registrar its session names.
#[tokio::test]
async fn a_personal_accounts_message_loss_registers_no_work_entry() {
    let _held = exclusive().await;
    let server = MockServer::start();
    let mut config = signed_in_config();
    config.auth_flow = Some(crate::auth::TEAMS_LIVE_FLOW.into());
    server.sign_in_with(config);
    trouter(
        &server,
        session::PERSONAL_HOST,
        "https://pub-csm-test-t.trouter.skype.com",
        "https://pub-csm-test-f.trouter.skype.com:3443/v4/f/chat/",
        Some(REGISTRAR),
        "CHATSID",
    );
    server.json("POST", registrar::PERSONAL_REGISTRAR, 202, json!({}));
    server.json("POST", REGISTRAR, 201, json!({}));
    server.json(
        "PUT",
        "https://teams.live.com/ups/global/v1/me/endpoints/",
        200,
        json!({}),
    );
    let (sent, told) = session_with_losses(&server).await;
    assert_eq!(sent, loss_answers());
    assert_eq!(told, [r#"{"tags":["messaging"]}"#]);
    assert_eq!(server.requests_to(registrar::PERSONAL_REGISTRAR).len(), 2);
    assert!(server.requests_to(REGISTRAR).is_empty());
}

// ---- Acknowledgements ----

/// Only the report's own acknowledgement counts: others' (an id that
/// starts with the report's, the next one, one without an id) leave the
/// session waiting for it, and it ends without.
#[tokio::test]
async fn another_events_ack_isnt_the_reports() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let mut log = scripted(&server, false, |_, mut peer| async move {
        let id = peer.next(is_report).await;
        let id = report_id(&id).unwrap().to_string();
        for ack in [format!("{id}0+[]"), "2+[]".into(), "+[]".into()] {
            peer.send(format!("6:::{ack}")).await;
        }
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let t = Timing {
        ack: ms(300),
        read_idle: ms(3000),
        second_report: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let err = session_error(&t).await;
    assert!(err.contains("user.activity not acknowledged"), "{err}");
    let sent = sent_by(&mut log, 0, &mut Vec::new());
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(report_id(&sent[0]), Some("1"));
}

/// v4/c: an event that isn't about the connection leaves it up (a message
/// loss is told and processed as on socket.io), and a ping is answered
/// only by its own acknowledgement.
#[tokio::test]
async fn a_v4c_session_goes_on_until_a_ping_gets_no_ack_of_its_own() {
    let _held = exclusive().await;
    v4c::test_wire::set_v4c(true);
    let server = MockServer::start();
    work_services(&server);
    server.on("GET", CHECK, |_| Reply::text(200, "Trouter"));
    let mut log = scripted(&server, true, |_, mut peer| async move {
        v4c_connected(&mut peer, "cc-0657").await;
        peer.send(format!("5:12::{LOSS}")).await;
        peer.next(is_loss_ack).await;
        let ping = peer.next(|f| f.contains(r#"{"name":"ping"}"#)).await;
        let id = ping
            .strip_prefix("5:")
            .and_then(|r| r.split_once("+::"))
            .unwrap()
            .0
            .to_string();
        peer.send(format!("6:::{id}0+[]")).await;
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let t = Timing {
        ping: ms(200),
        pong: ms(300),
        v4c_read_idle: ms(3000),
        second_report: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let mut events = crate::event_hub::subscribe();
    let err = session_error(&t).await;
    v4c::test_wire::set_v4c(false);
    assert!(err.contains("ping not acknowledged"), "{err}");
    assert_eq!(
        losses_told(&mut events),
        [r#"{"tags":["messaging"]}"#.to_string()]
    );
    let sent = sent_by(&mut log, 0, &mut Vec::new());
    assert_eq!(sent.iter().filter(|f| is_loss_ack(f)).count(), 1);
    // (No second ping while the first waits.)
    let pings = sent.iter().filter(|f| f.contains(r#""ping""#)).count();
    assert_eq!(pings, 1, "{sent:?}");
}

/// An unlock undone before its debounce is over is never reported, though
/// the session had seen it: colleagues don't see someone active at a
/// locked machine. The unlock that lasts is.
#[tokio::test]
async fn a_machine_locked_again_within_the_debounce_stays_inactive() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let bring = Arc::new(Notify::new());
    let brought = bring.clone();
    let mut log = scripted(&server, true, move |_, mut peer| {
        let brought = brought.clone();
        async move {
            brought.notified().await;
            peer.send(chat_push(5, "after the debounce").0).await;
            while peer.frames.recv().await.is_some() {}
        }
    })
    .await;
    let t = Timing {
        second_report: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let (stop, shutdown) = stopper();
    let mut kept = Vec::new();
    let states = |sent: Vec<String>| -> Vec<String> {
        sent.iter()
            .filter(|f| is_report(f))
            .map(|f| report_state(f))
            .collect()
    };
    let driver = async {
        until("the first report", || {
            states(sent_by(&mut log, 0, &mut kept)).len() == 1
        })
        .await;
        crate::api::presence::set_machine_locked(true);
        until("the lock's report", || {
            states(sent_by(&mut log, 0, &mut kept)).len() == 2
        })
        .await;
        crate::api::presence::set_machine_locked(false);
        settle().await;
        crate::api::presence::set_machine_locked(true);
        settle().await;
        pass(t.unlock_debounce + ms(100)).await;
        // (A report would come before the push's reply.)
        bring.notify_one();
        until("the push's reply", || {
            sent_by(&mut log, 0, &mut kept).contains(&reply(5))
        })
        .await;
        assert_eq!(
            states(sent_by(&mut log, 0, &mut kept)),
            ["active", "inactive"],
            "reported at a locked machine"
        );
        crate::api::presence::set_machine_locked(false);
        settle().await;
        pass(t.unlock_debounce + ms(100)).await;
        until("the unlock's report", || {
            states(sent_by(&mut log, 0, &mut kept)).len() == 3
        })
        .await;
        stop.send(true).unwrap();
    };
    let (ended, ()) = tokio::time::timeout(LIMIT, async {
        tokio::join!(connect_and_run_inner(QUIET, &t, &shutdown), driver)
    })
    .await
    .expect("the reports and the shutdown");
    assert!(matches!(ended, Ok(DisconnectReason::Shutdown)));
    assert_eq!(
        states(sent_by(&mut log, 0, &mut kept)),
        ["active", "inactive", "active"]
    );
}

// ---- Sockets that break ----

/// A socket that broke while it was being registered ends its session at
/// its first report, not only when the report's acknowledgement is due;
/// its endpoint is withdrawn.
#[tokio::test]
async fn a_socket_broken_before_its_first_report_ends_the_session() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let (registering, mut asked) = unbounded_channel::<()>();
    let (broke, broken) = std::sync::mpsc::channel::<()>();
    let broken = Mutex::new(broken);
    server.on("POST", REGISTRAR, move |_| {
        // The first registration is answered once the socket is gone.
        if registering.send(()).is_ok() {
            let _ = broken.lock().unwrap().recv_timeout(LIMIT);
        }
        Reply::json(201, json!({}))
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    server.websocket_at(listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        ws.send(Message::text("1::")).await.unwrap();
        asked.recv().await.unwrap();
        // (The registrations after it aren't held up.)
        drop(asked);
        break_off(ws);
        broke.send(()).unwrap();
    });
    let t = Timing {
        ack: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let err = session_error(&t).await;
    assert!(err.contains("WebSocket"), "{err}");
    assert_eq!(server.requests_to(REGISTRAR).len(), 3);
    assert!(current_endpoint().is_none());
}

/// A message loss is told also when the socket breaks before it can be
/// acknowledged: the app reads the flows again, and Trouter, not told,
/// says it again on the next socket.
#[tokio::test]
async fn a_loss_is_told_though_its_acknowledgement_cant_go_out() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let (tx, mut seen) = unbounded_channel::<String>();
    ws_server(&server, move |_, mut ws| {
        let tx = tx.clone();
        async move {
            ws.send(Message::text("1::")).await.unwrap();
            let _ = tx.send(next_text(&mut ws).await);
            // (An event without an id: no socket.io ack goes out first.)
            ws.send(Message::text(format!("5:::{LOSS}"))).await.unwrap();
            break_off(ws);
        }
    })
    .await;
    let mut events = crate::event_hub::subscribe();
    let err = session_error(&Timing::TEAMS).await;
    assert!(err.contains("WebSocket"), "{err}");
    assert!(is_report(&seen.recv().await.unwrap()));
    assert_eq!(losses_told(&mut events), [r#"{"tags":["messaging"]}"#]);
}

/// A calling socket dropped without a close ends its session with the
/// error, its call endpoint withdrawn: no call names a callback nobody
/// listens on.
#[tokio::test]
async fn a_dropped_calling_socket_withdraws_its_endpoint() {
    let _held = exclusive().await;
    let server = MockServer::start();
    personal_calling_trouter(&server);
    server.json(
        "POST",
        registrar::PERSONAL_CALLING_REGISTRAR,
        201,
        json!({}),
    );
    let (tx, mut seen) = unbounded_channel();
    ws_server(&server, move |_, mut ws| {
        let tx = tx.clone();
        async move {
            ws.send(Message::text("1::")).await.unwrap();
            ws.send(Message::text(chat_push(3, "a push").0))
                .await
                .unwrap();
            // Confirmed: the session is up.
            assert_eq!(next_text(&mut ws).await, reply(3));
            let _ = tx.send(current_endpoint().map(|(surl, _)| surl));
            drop(ws);
        }
    })
    .await;
    let ended = tokio::time::timeout(LIMIT, calling_session(QUIET, &Timing::TEAMS, &never))
        .await
        .expect("the session ends");
    let Ok(DisconnectReason::Error(e)) = ended else {
        panic!("not an error to connect again after");
    };
    assert!(format!("{e:#}").contains("WebSocket recv error"), "{e:#}");
    assert_eq!(seen.recv().await.unwrap().as_deref(), Some(CALL_SURL));
    assert!(current_endpoint().is_none());
}

// ---- Between sessions ----

/// A session that lasted, then a shutdown while the next one waits
/// `after_stable`: how many sessions there were.
async fn shut_down_between_sessions(opts: ListenOptions) -> usize {
    let server = MockServer::start();
    work_trouter(&server);
    let end = Arc::new(Notify::new());
    let ended = end.clone();
    let _log = scripted(&server, true, move |_, mut peer| {
        let ended = ended.clone();
        async move {
            peer.next(is_report).await;
            ended.notified().await;
            peer.close().await;
        }
    })
    .await;
    // (Any session counts as one that lasted.)
    let t = Timing {
        stable: Duration::ZERO,
        after_stable: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let (stop, shutdown) = stopper();
    let driver = async {
        until("the session", || current_endpoint().is_some()).await;
        end.notify_one();
        until("its end", || current_endpoint().is_none()).await;
        stop.send(true).unwrap();
    };
    let (ended, ()) = tokio::time::timeout(LIMIT, async {
        tokio::join!(listen_with(opts, &t, shutdown), driver)
    })
    .await
    .expect("no wait for the next session");
    ended.unwrap();
    server.requests_to(NEGOTIATE).len()
}

/// A shutdown while a socket waits to connect again ends the wait, and no
/// other session starts.
#[tokio::test]
async fn a_shutdown_between_sessions_starts_no_other() {
    let _held = exclusive().await;
    assert_eq!(shut_down_between_sessions(QUIET).await, 1);
}

/// `reconnect_now` connects a socket waiting out its backoff (an hour
/// here) at once.
#[tokio::test]
async fn a_socket_in_its_backoff_connects_when_asked() {
    let _held = exclusive().await;
    let server = MockServer::start();
    work_trouter(&server);
    let times = counted_negotiate(
        &server,
        NEGOTIATE,
        WORK_SOCKET,
        WORK_SURL,
        Some(REGISTRAR),
        |n| n > 0,
    );
    let mut log = scripted(&server, true, |_, mut peer| async move {
        while peer.frames.recv().await.is_some() {}
    })
    .await;
    let t = Timing {
        backoff_first: Duration::from_secs(3600),
        backoff_cap: Duration::from_secs(3600),
        ..Timing::TEAMS
    };
    let (stop, shutdown) = stopper();
    let mut kept = Vec::new();
    let driver = async {
        until("the first attempt", || attempts(&times) == 1).await;
        // (Asked until it waits: only a wait under way is woken.)
        until("the second session's report", || {
            reconnect_now();
            sent_by(&mut log, 0, &mut kept).iter().any(|f| is_report(f))
        })
        .await;
        stop.send(true).unwrap();
    };
    let (ended, ()) = tokio::time::timeout(LIMIT, async {
        tokio::join!(listen_with(QUIET, &t, shutdown), driver)
    })
    .await
    .expect("the second session");
    ended.unwrap();
    // A connected socket isn't touched.
    assert_eq!(attempts(&times), 2);
}

// ---- Tokens ----

/// A lapsed Skype token is renewed, and the session connects with the new
/// one.
#[tokio::test]
async fn a_renewed_skype_token_is_the_one_that_connects() {
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    let mut config = signed_in_config();
    config.set_skype_token("lapsed".into(), Some(60));
    server.sign_in_with(config);
    server.json(
        "POST",
        LOGIN,
        200,
        json!({"access_token": "at", "refresh_token": "rt", "expires_in": 3599}),
    );
    server.json(
        "POST",
        AUTHZ,
        200,
        json!({"tokens": {"skypeToken": "renewed-0657", "expiresIn": 86399}, "region": "amer"}),
    );
    server.on("GET", NEGOTIATE, |_| Reply::text(503, "down"));
    session_error(&Timing::TEAMS).await;
    let asked = server.requests_to(NEGOTIATE);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].header("x-skypetoken"), Some("renewed-0657"));
}

/// A registration is renewed with the account's token as it is by then;
/// with the session's own when there's no live one and none can be had.
#[tokio::test]
async fn registrations_are_renewed_with_the_live_token_or_the_sessions() {
    let used = || async {
        let tokens = Arc::new(Mutex::new(Vec::new()));
        let seen = tokens.clone();
        renew_registration([Duration::ZERO; 3], "session".into(), move |token| {
            let seen = seen.clone();
            async move {
                seen.lock().unwrap().push(token);
                Ok(())
            }
        })
        .await
        .unwrap();
        tokens.lock().unwrap().clone()
    };
    let server = MockServer::start();
    server.sign_in();
    assert_eq!(used().await, ["test-skype"]);
    // Lapsed, with nothing to renew it with.
    let mut lapsed = Config::default();
    lapsed.set_skype_token("lapsed".into(), Some(60));
    server.sign_in_with(lapsed);
    assert_eq!(used().await, ["session"]);
    assert!(server.requests().is_empty());
    // Lapsed, and its renewal refused for now.
    let mut lapsed = signed_in_config();
    lapsed.set_skype_token("lapsed".into(), Some(60));
    server.sign_in_with(lapsed);
    server.on("POST", LOGIN, |_| {
        Reply::json(
            400,
            json!({"error": "temporarily_unavailable", "error_description": "try later"}),
        )
    });
    assert_eq!(used().await, ["session"]);
    assert!(!server.requests_to(LOGIN).is_empty());
}

// ---- Where pushes go ----

/// Presence pushes reach the app as presence (one without a body as
/// nothing); a command to the paired-devices address that belongs to a
/// room remote session is the room's, and acknowledged as the room does.
#[tokio::test]
async fn presence_and_room_remote_pushes_go_to_their_own() {
    let m = marker();
    let mut rx = crate::event_hub::subscribe();
    let presence = json!({"presence": [{"mri": "8:orgid:a", "m": m}]}).to_string();
    let remote = json!({"transportDetails": {"endpointType": "RemoteControl"},
        "command": "Lock", "registrationId": "room-1", "m": m});
    let bt_url = "/v4/f/abc/bettertogether/send";
    let session_url = "/v4/f/abc/bettertogether/session/s-1/receive";
    let plain = format!("not json {m}");
    let gzipped = json!({"id": 4, "url": session_url,
        "headers": {"X-Microsoft-Skype-Content-Encoding": "gzip"}, "body": gzip_b64(&plain)});
    for f in [
        data(1, "/v4/f/abc/unifiedPresenceService", &presence),
        format!(
            "3:::{}",
            json!({"id": 2, "url": format!("/v4/f/{m}/unifiedPresenceService")})
        ),
        data(3, bt_url, &remote.to_string()),
        format!("3:::{gzipped}"),
    ] {
        handle(&f).await;
    }
    let mut got = marked(&mut rx, &m);
    assert_eq!(got.remove(0), (EventKind::Presence, presence));
    let rooms: Vec<(EventKind, serde_json::Value)> = got
        .into_iter()
        .map(|(k, j)| (k, serde_json::from_str(&j).unwrap()))
        .collect();
    assert_eq!(
        rooms,
        [
            (
                EventKind::RoomRemote,
                json!({"url": bt_url, "body": remote})
            ),
            // (What isn't JSON as the text it is.)
            (
                EventKind::RoomRemote,
                json!({"url": session_url, "body": plain})
            ),
        ]
    );
    // An unpaired phone's Lock is turned down (300); a room's is taken.
    let own = parsed(&data(3, bt_url, &remote.to_string()));
    assert_eq!(sync_reply(&own), Some((200, "{}".into())));
}

/// A reply carries back only the headers Teams' does, and only their text.
#[test]
fn a_reply_carries_back_only_text_headers() {
    let d = parsed(
        &json!({"id": 1, "url": "/x", "body": "{}", "headers": {
            "MS-CV": 5,
            "trouter-request": {"id": "r-1"},
            "Trouter-Is-Broadcast": "true",
            "Authorization": "secret",
        }})
        .to_string(),
    );
    assert_eq!(
        d.reply_headers,
        [("trouter-is-broadcast".to_string(), "true".to_string())]
    );
}

/// An incoming call is answered by itself only when the CLI was asked to
/// (`--auto-answer`): otherwise it is told and nothing is sent. An answer
/// the service refuses is over with that.
#[tokio::test]
async fn a_call_is_answered_only_when_asked_to() {
    const ACCEPT: &str = "https://cc-uswe-01.cc.skype.com/cc/v1/accept";
    let server = MockServer::start();
    server.sign_in();
    crate::trouter::test_endpoint::set(Some((WORK_SURL.into(), "epid".into())));
    server.json("POST", ACCEPT, 200, json!({}));
    let m = marker();
    // (One names its call, the other doesn't.)
    let invitation = |debug: serde_json::Value| {
        json!({
            "callInvitation": {"callModalities": ["Audio"], "links": {"acceptance": ACCEPT}},
            "participants": {"from": {"id": "8:orgid:abc", "displayName": "Ada"}},
            "debugContent": debug, "m": m,
        })
        .to_string()
    };
    let named = invitation(json!({"callId": "call-0657"}));
    let nameless = invitation(json!({}));
    let on_socketio = format!(
        "5:5::{}",
        json!({"evt": 107, "gp": b64(&named), "to": "NGCallManagerWin"})
    );
    let as_data = data(6, "/v4/f/abc/NGCallManagerWin", &nameless);
    let http = crate::auth::token_hosts::http_client();
    let mut rx = crate::event_hub::subscribe();
    let mut both = async |auto_answer: bool| {
        let opts = ListenOptions {
            auto_answer,
            ..QUIET
        };
        for f in [&on_socketio, &as_data] {
            handle_frame(&websocket::Frame::new(f.clone()), &http, "tok", opts).await;
        }
        (
            published(&mut rx, EventKind::Call, &m),
            server.requests_to(ACCEPT),
        )
    };
    let told = [named.clone(), nameless.clone()];

    let (calls, sent) = both(false).await;
    assert_eq!(calls, told);
    assert!(sent.is_empty() && server.requests().is_empty());

    let (calls, sent) = both(true).await;
    assert_eq!(calls, told);
    assert_eq!(sent.len(), 2);
    for r in &sent {
        assert_eq!(r.header("x-skypetoken"), Some("tok"));
        assert_eq!(
            r.json()["callAcceptance"]["acceptedCallModalities"],
            json!(["Audio"])
        );
    }

    server.json("POST", ACCEPT, 500, json!({}));
    let (calls, sent) = both(true).await;
    assert_eq!(calls, told, "told whatever became of the answer");
    assert_eq!(sent.len(), 4, "not tried again");
    crate::trouter::test_endpoint::use_real();
}

// ---- In a process of their own ----

/// Runs the ignored test `name` of this file alone in a child process
/// with `env`; what it printed.
fn in_a_child(name: &str, env: &[(&str, &std::ffi::OsStr)]) -> String {
    let out = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("trouter::net_tests::session_tests::failures_tests::{name}"),
            "--ignored",
            "--nocapture",
        ])
        .envs(env.iter().copied())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{said}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        said.contains("1 passed"),
        "the child test didn't run: {said}"
    );
    said
}

/// `teams-cli trouter` says what it does and what it is sent, until
/// Ctrl+C ends it. The app prints nothing (its output goes to the system's
/// journal, and pushes carry messages), and what a developer build was
/// asked to dump goes to files only their owner reads.
#[test]
fn only_the_cli_prints_what_it_is_sent() {
    let dir = std::env::temp_dir().join(format!("ost-trouter-dump-{}", marker()));
    std::fs::create_dir(&dir).unwrap();
    let said = in_a_child("cli_child", &[("OST_TROUTER_DUMP_DIR", dir.as_os_str())]);
    // (Two runs: one ended while connected, one while it waited for its
    // next session.)
    for (line, times) in [
        (
            "Trouter connected. Listening for events... (Ctrl-C to stop)",
            2,
        ),
        ("[CHAT] Event: ", 1),
        ("said on the socket", 1),
        ("Shutting down...", 2),
    ] {
        assert_eq!(said.matches(line).count(), times, "{line}: {said}");
    }
    let dumps: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    // (Only a build with the developer hooks takes the variable.)
    if cfg!(feature = "dev-hooks") {
        use std::os::unix::fs::PermissionsExt;
        let pushes: Vec<_> = dumps
            .iter()
            .filter(|f| {
                std::fs::read_to_string(f)
                    .unwrap()
                    .contains("said on the socket")
            })
            .collect();
        assert_eq!(pushes.len(), 1, "{dumps:?}");
        for f in &dumps {
            let mode = std::fs::metadata(f).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{f:?}");
        }
    } else {
        assert!(dumps.is_empty(), "{dumps:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();

    // The app; its dump folder isn't there, which costs it nothing.
    let said = in_a_child("app_child", &[("OST_TROUTER_DUMP_DIR", dir.as_os_str())]);
    for word in ["said on the socket", "Trouter", "Shutting down", "Frame"] {
        assert!(!said.contains(word), "{word}: {said}");
    }
    assert!(!dir.exists());
}

/// A Trouter whose socket brings a chat push after the first report; the
/// frames the client sends.
async fn bringing_a_push(server: &MockServer) -> Log {
    work_trouter(server);
    scripted(server, true, |_, mut peer| async move {
        peer.next(is_report).await;
        peer.send(chat_push(5, "said on the socket").0).await;
        while peer.frames.recv().await.is_some() {}
    })
    .await
}

#[tokio::test]
#[ignore = "run by only_the_cli_prints_what_it_is_sent, in a child process"]
async fn cli_child() {
    let server = MockServer::start();
    let mut log = bringing_a_push(&server).await;
    // (Ctrl+C would end the process where nothing listens for it yet.)
    let _caught =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt()).unwrap();
    let mut kept = Vec::new();
    let ctrl_c = async {
        until("the push's reply", || {
            sent_by(&mut log, 0, &mut kept).contains(&reply(5))
        })
        .await;
        // (Pressed until it has ended the session, which drops this.)
        loop {
            let pressed = Command::new("sh")
                .args(["-c", "kill -INT \"$PPID\""])
                .status()
                .unwrap();
            assert!(pressed.success());
            tokio::time::sleep(ms(50)).await;
        }
    };
    tokio::time::timeout(LIMIT, async {
        tokio::select! {
            ended = connect_and_run(false) => ended.unwrap(),
            () = ctrl_c => {}
        }
    })
    .await
    .expect("Ctrl+C ends it");
    assert!(current_endpoint().is_none());

    // And while it waits for its next session.
    assert_eq!(shut_down_between_sessions(ListenOptions::CLI).await, 1);
}

#[tokio::test]
#[ignore = "run by only_the_cli_prints_what_it_is_sent, in a child process"]
async fn app_child() {
    let server = MockServer::start();
    let mut log = bringing_a_push(&server).await;
    let (stop, shutdown) = stopper();
    let mut kept = Vec::new();
    let driver = async {
        until("the push's reply", || {
            sent_by(&mut log, 0, &mut kept).contains(&reply(5))
        })
        .await;
        stop.send(true).unwrap();
    };
    let (ended, ()) = tokio::time::timeout(LIMIT, async {
        tokio::join!(listen(ListenOptions::EMBEDDED, shutdown), driver)
    })
    .await
    .expect("the push and the shutdown");
    ended.unwrap();
}

/// Without a token, or with a lapsed one, the app says how to sign in in
/// its own window, not which command to run.
#[test]
fn the_app_words_a_missing_sign_in_for_its_window() {
    in_a_child("app_wording_child", &[]);
}

#[tokio::test]
#[ignore = "run by the_app_words_a_missing_sign_in_for_its_window, in a child process"]
async fn app_wording_child() {
    // (For the process, with no way back: hence one of its own.)
    crate::api::client::use_desktop_wording();
    let server = MockServer::start();
    server.sign_in_with(Config::default());
    let none = session_error(&Timing::TEAMS).await;
    assert_eq!(none, "No skype token found. Sign in to OST first.");
    let mut lapsed = Config::default();
    lapsed.set_skype_token("old".into(), Some(60));
    server.sign_in_with(lapsed);
    let old = session_error(&Timing::TEAMS).await;
    assert_eq!(old, "Skype token expired. Sign in to OST again.");
    assert!(server.requests().is_empty());
}

/// Lost pushes are told by an event frame (type 5) only: the same words in
/// a frame of another type, or cut short before its JSON, name no flow, so
/// nothing is read again and nothing is acknowledged.
#[test]
fn only_an_event_frame_tells_of_lost_pushes() {
    assert_eq!(
        dropped_indicators(&format!("5:1::{LOSS}")),
        [(
            "messaging".to_string(),
            "2026-12-26T08:00:00.1Z".to_string()
        )]
    );
    for frame in [
        format!("3:1::{LOSS}"),
        format!("4:1::{LOSS}"),
        LOSS.to_string(),
        format!("5:1:{LOSS}"),
        "5:1::trouter.message_loss".to_string(),
        "5:".to_string(),
    ] {
        assert!(dropped_indicators(&frame).is_empty(), "{frame}");
    }
}
