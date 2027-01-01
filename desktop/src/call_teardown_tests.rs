// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Every call of this process ended at exit (TASK-1153).

use super::*;
use std::sync::Arc;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::{MockServer, Reply};

/// The tests of the exit's wait, one at a time: what lands late is kept
/// once for the process. (The calls each waits for are its own,
/// `open_calls::count_here`.)
static EXIT_WAITS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn invitation(id: &str) -> IncomingCall {
    IncomingCall::parse(&format!(
        r#"{{"callNotification":{{"from":{{"id":"8:orgid:caller"}},"links":{{"attach":"https://x/{id}"}}}},"debugContent":{{"callId":"{id}","ecsEtag":"e"}}}}"#
    ))
    .expect("an invitation")
}

/// The text of `name` in `src`, up to `end` (its block's end).
fn body<'a>(src: &'a str, name: &str, end: &str) -> &'a str {
    let f = &src[src.find(name).unwrap_or_else(|| panic!("{name} is there"))..];
    &f[..f.find(end).unwrap_or_else(|| panic!("{name} ends"))]
}

/// Held calls all go, none comes back as the call shown; a call ringing
/// or waiting is dropped with nothing sent. (The calls a unit test can
/// build: held entries without their call objects, and invitations. A
/// placed or answered call's leave is in its own tests.)
#[test]
fn an_exit_takes_every_held_call_and_restores_none() {
    let mut slot = CallSlot {
        ringing: Some(invitation("ringing")),
        waiting: Some(invitation("waiting")),
        waiting_held: Some(call_waiting::Held::empty_for_tests()),
        held_more: vec![call_waiting::Held::empty_for_tests()],
        ..CallSlot::default()
    };
    let leaving = take_every_call(&mut slot);
    assert_eq!(leaving.held, 2, "both held calls");
    assert_eq!(leaving.dropped, 2, "ringing and waiting, dropped");
    assert_eq!(leaving.leaves(), 0, "nothing sent for an invitation");
    assert!(slot.waiting_held.is_none() && slot.held_more.is_empty());
    assert!(
        slot.active.is_none() && slot.outgoing.is_none(),
        "no held call comes back"
    );
    assert!(slot.ringing.is_none() && slot.waiting.is_none());
    assert!(!slot.has_call(), "nothing of a call is left");
    // An empty slot: nothing to leave or wait for.
    assert!(take_every_call(&mut CallSlot::default()).is_empty());
}

/// Every field of the call slot that holds a call, an invitation or what
/// withdraws one is taken at exit: a new one fails here until it is.
#[test]
fn every_call_the_slot_holds_is_taken_at_exit() {
    let backend = include_str!("backend.rs");
    let fields = body(backend, "\nstruct CallSlot {", "\n}\n");
    let take = body(
        include_str!("call_teardown.rs"),
        "pub(super) fn take_every_call(",
        "\n}\n",
    );
    let holds_a_call = [
        "OutgoingCall",
        "ActiveCall",
        "IncomingCall",
        "Held",
        "KeptConversation",
        "Preheat",
        "oneshot::Sender",
        "ScreenCapture",
    ];
    let mut seen = 0;
    for line in fields.lines() {
        let line = line.trim();
        let Some((name, ty)) = line.split_once(": ") else {
            continue;
        };
        if name.starts_with("//") || !holds_a_call.iter().any(|t| ty.contains(t)) {
            continue;
        }
        // (A type split over lines: its first line names the field.)
        seen += 1;
        let taken = match name {
            "waiting_held" | "held_more" => take.contains("call_waiting::take_all_held(slot)"),
            _ => take.contains(&format!("slot.{name}")),
        };
        assert!(taken, "{name} ({ty}) is taken at exit");
    }
    assert!(seen >= 12, "the slot's call fields were read: {seen}");
    // Nothing comes back, nothing is declined: the module's code, its
    // comments aside (they say why nothing is declined).
    let code: String = include_str!("call_teardown.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!code.contains("restore("), "no held call restored");
    assert!(!code.contains("decline"), "no invitation declined");
}

/// Our devices go before anything is left: control of our screen and a
/// pending share at once, each call's microphone, camera and share as it
/// is taken; the leaves go only after everything is taken.
#[test]
fn our_devices_go_before_the_first_leave() {
    let module = include_str!("call_teardown.rs");
    let take = body(module, "pub(super) fn take_every_call(", "\n}\n");
    let control = take.find("set_control_granted(false)").expect("control");
    let share = take.find("slot.share_pending = None").expect("share");
    let first = take.find("push_placed(").expect("the first call");
    assert!(control < first && share < first);
    let push = body(module, "fn push_placed(", "\n}\n");
    assert!(push.find("devices_off_placed(") < push.find("out.placed.push("));
    for off in ["fn devices_off_placed(", "fn devices_off_answered("] {
        let f = body(module, off, "\n}\n");
        for what in ["set_muted(true)", "set_camera(false, None)", "stop_share()"] {
            assert!(f.contains(what), "{off}: {what}");
        }
    }
    let answered = &take[take.find("slot.active.take()").unwrap()..];
    assert!(answered.find("devices_off_answered(") < answered.find("out.answered.push("));
    // Taken under the slot's lock, then left without it.
    let exit = body(module, "pub(crate) fn end_every_call_at_exit()", "\n}\n");
    assert!(exit.find("take_every_call(") < exit.find("leave_everything(leaving)"));
    // Each answered call by its own leave, which loads its own account's
    // token (TASK-1172), whoever signed in: none is loaded here.
    let all = body(module, "async fn leave_all(", "\n}\n");
    let answered = &all[all
        .find("in leaving.answered {")
        .expect("the answered calls")..];
    let answered = &answered[..answered
        .find("in leaving.kept {")
        .expect("the kept meetings")];
    assert!(answered.contains("call.leave().await"));
    assert!(!all.contains("CallAuth::load("));
}

/// The wait ends once every leave is answered, and at the latest after
/// LEAVES_WITHIN.
#[tokio::test]
async fn the_exit_waits_for_its_leaves_at_most_three_seconds() {
    assert_eq!(LEAVES_WITHIN, std::time::Duration::from_secs(3));
    let start = std::time::Instant::now();
    assert!(within(async {}, LEAVES_WITHIN).await, "answered");
    assert!(
        start.elapsed() < std::time::Duration::from_secs(1),
        "at once"
    );
    let slow = tokio::time::sleep(std::time::Duration::from_secs(5));
    assert!(
        !within(slow, std::time::Duration::from_millis(20)).await,
        "the limit ends it"
    );
    let exit = body(
        include_str!("call_teardown.rs"),
        "pub(crate) fn end_every_call_at_exit()",
        "\n}\n",
    );
    assert!(exit.contains("LEAVES_WITHIN"));
    let none = exit
        .find("if open == 0 {\n                return;")
        .unwrap();
    assert!(exit.contains("let open = *open_calls::count().borrow();"));
    assert!(
        exit.find("take_every_call(").unwrap() < none
            && none < exit.find("leave_everything(").unwrap(),
        "no call left to end: no wait"
    );
}

/// Every way out ends at the event loop's return, where every call ends
/// before anything else goes; none ends the process on its own.
#[test]
fn every_exit_ends_its_calls_at_the_event_loops_return() {
    let main = include_str!("main.rs");
    let exec = main.find("app.exec()").expect("the event loop");
    let end = main
        .find("backend::end_every_call_at_exit();")
        .expect("every call ended");
    let restart = main.find("restart_command(exe").expect("the restart");
    let web = main.rfind("ost_quit_web_begin(").expect("the web views");
    assert!(exec < end && end < restart && end < web);
    // Straight after the loop: nothing but its comment between.
    let between = &main[exec..end];
    let between = &between[between.find('\n').unwrap()..];
    assert!(
        between
            .lines()
            .all(|l| l.trim().is_empty() || l.trim().starts_with("//")),
        "{between}"
    );
    assert_eq!(main.matches("end_every_call_at_exit").count(), 1);
    // Quit and the restarts quit the event loop (Qt's exit), never the
    // process.
    let native = include_str!("native.cpp");
    let quit = body(native, "extern \"C\" void ost_quit_application()", "\n}\n");
    assert!(quit.contains("QGuiApplication::exit(0)"));
    let signals = body(native, "extern \"C\" bool ost_quit_on_signals()", "\n}\n");
    assert!(signals.contains("QGuiApplication::exit(0)"), "a signal");
    let qml = include_str!("../qml/Main.qml");
    assert!(qml.contains("function onTrayQuit() { window.reallyQuit = true; Qt.quit() }"));
    for (name, src) in [
        ("backend_qobject.rs", include_str!("backend_qobject.rs")),
        ("backend.rs", include_str!("backend.rs")),
    ] {
        assert!(!src.contains("process::exit("), "{name} exits by itself");
        assert!(!src.contains("libc::_exit("), "{name} exits by itself");
    }
    let qobject = include_str!("backend_qobject.rs");
    for restart in [
        "restarting (Refresh license and restart)",
        "another account signed in: restarting",
    ] {
        let at = qobject.find(restart).unwrap_or_else(|| panic!("{restart}"));
        assert!(
            qobject[at..].find("quit_application()") < qobject[at..].find("\n    }\n"),
            "{restart} quits the event loop"
        );
    }
}

/// A call being placed as OST quits: the exit sends its cancel and waits
/// for the placing task to get it out to the service, within the limit.
/// (The task here stands in for a placement's: told to go, it sends its
/// cancel a moment later; the real ones hold the same guard.)
#[tokio::test]
async fn an_exit_waits_for_a_placements_cancel_to_reach_the_service() {
    const CANCEL: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/exit-test/cancel";
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let server = MockServer::start();
    server.json("POST", CANCEL, 200, serde_json::json!({}));
    let (cancel, told) = tokio::sync::oneshot::channel::<()>();
    let placing = running();
    tokio::spawn(async move {
        let _placing = placing;
        let _ = told.await;
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        let _ = teams_cli::auth::token_hosts::http_client()
            .post(CANCEL)
            .send()
            .await;
    });
    // (As take_every_call sends the cancel it takes.)
    assert!(cancel.send(()).is_ok());
    assert!(
        within(leave_everything(Leaving::default()), LEAVES_WITHIN).await,
        "within the limit"
    );
    assert_eq!(
        server.requests_to(CANCEL).len(),
        1,
        "the cancel reached the service before the exit's wait ended"
    );
}

/// What lands in the slot after the exit took it is left too: the slot's
/// guard takes it out as it is let go, and the exit's wait leaves it.
#[tokio::test]
async fn a_call_landing_after_the_exit_took_the_slot_is_left_too() {
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let backend = include_str!("backend.rs");
    let guard = body(backend, "impl Drop for CallSlotGuard<'_> {", "\n}\n");
    let check = guard
        .find("if call_teardown::leaving() {")
        .expect("the guard asks");
    let take = guard
        .find("call_teardown::take_late(&mut self.0);")
        .expect("and takes it out");
    let publish = guard.find("publish_call_ids(").expect("before it's shown");
    assert!(check < take && take < publish);
    // The exit says it's leaving under the slot's lock, before it takes
    // the slot: a task storing a call after that sees it.
    let module = include_str!("call_teardown.rs");
    let exit = body(module, "pub(crate) fn end_every_call_at_exit()", "\n}\n");
    let lock = exit.find("call_slot().lock().await").unwrap();
    let flag = exit.find("LEAVING.store(true").expect("the flag");
    let taken = exit.find("take_every_call(&mut guard)").unwrap();
    assert!(lock < flag && flag < taken);
    let late_take = body(module, "pub(super) fn take_late(", "\n}\n");
    assert!(late_take.contains("take_every_call(slot)") && late_take.contains("late().push("));
    // A late call is left by the exit's wait, which drains what landed.
    late().push(Leaving::default());
    assert!(within(leave_what_lands_late(), LEAVES_WITHIN).await);
    assert!(late().is_empty(), "what landed was left");
}

/// Until a request to `link` has reached the service.
async fn sent(server: &MockServer, link: &str) {
    while server.requests_to(link).is_empty() {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

/// Two calls land one after the other as OST quits, and the first one's
/// hang-up isn't answered: the second's leave goes out all the same, within
/// the limit, and the exit still waits for the first (Codex on #1170).
#[tokio::test]
async fn a_late_calls_leave_waits_for_no_other_leaves_answer() {
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let server = MockServer::start();
    let (first, second) = (test_call::leg("callLeg"), test_call::l("leave"));
    // Answered only once the test says so.
    let (answer, told) = std::sync::mpsc::channel::<()>();
    let told = std::sync::Mutex::new(told);
    server.on("DELETE", &first, move |_| {
        let _ = told.lock().unwrap().recv();
        Reply::json(200, serde_json::json!({}))
    });
    server.json("POST", &second, 200, serde_json::json!({}));
    take_late(&mut CallSlot {
        outgoing: Some(test_call::call()),
        ..CallSlot::default()
    });
    let exit = within(leave_everything(Leaving::default()), LEAVES_WITHIN);
    tokio::pin!(exit);
    let both_sent = async {
        sent(&server, &first).await;
        take_late(&mut CallSlot {
            preheat: Some(preheat("exit-test-late", Some(test_call::call()))),
            ..CallSlot::default()
        });
        sent(&server, &second).await;
    };
    tokio::select! {
        _ = &mut exit => {
            // (Kept once for the process: not for the next test to leave.)
            late().clear();
            panic!("the exit ended before the second call's leave was sent");
        }
        () = both_sent => {}
    }
    let early = tokio::time::timeout(std::time::Duration::from_millis(100), &mut exit).await;
    assert!(early.is_err(), "the exit waits for the first one's answer");
    answer.send(()).expect("the first hang-up is waiting");
    assert!(exit.await, "within the limit");
    assert!(late().is_empty(), "nothing is left to leave");
}

/// Every placement and answer is waited for: each task holds the exit's
/// guard until it has finished, its cancel or hang-up included.
#[test]
fn every_placement_and_answer_holds_the_exits_guard() {
    let calling = include_str!("backend_calling.rs");
    assert_eq!(
        calling
            .matches("let running = call_teardown::running();")
            .count(),
        5,
        "the answer, the three placements and the consult's"
    );
    assert_eq!(calling.matches("let _running = running;").count(), 5);
    let mut from = 0;
    while let Some(at) = calling[from..].find("let running = call_teardown::running();") {
        let at = from + at;
        let next = &calling[at..];
        let spawn = next.find("runtime().spawn(async move {").unwrap();
        let held = next.find("let _running = running;").unwrap();
        assert!(spawn < held, "moved into its task");
        assert!(
            !next[..spawn].contains("\n    }\n"),
            "spawned right after: {}",
            &next[..spawn]
        );
        from = at + 1;
    }
    // Each set where a placement or answer keeps its cancel.
    // (The consult keeps its own in the slot.)
    assert_eq!(
        calling.matches("set_cancel_placing(").count() + 1,
        calling
            .matches("let running = call_teardown::running();")
            .count()
            + calling
                .matches("let answering = set_cancel_placing(leave);")
                .count(),
        "every task that keeps a cancel holds the guard"
    );
}

/// Leave, End consult or a hand-over just before Quit: the call is out of
/// the slot already, in the task that hangs it up, and the exit waits
/// until that is answered (Codex on #1170, the consult).
#[tokio::test]
async fn an_exit_waits_for_a_call_a_task_is_leaving() {
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let server = MockServer::start();
    let leg = test_call::leg("callLeg");
    let answered = Arc::new(AtomicBool::new(false));
    let done = answered.clone();
    server.on("DELETE", &leg, move |_| {
        std::thread::sleep(std::time::Duration::from_millis(200));
        done.store(true, Ordering::SeqCst);
        Reply::json(200, serde_json::json!({}))
    });
    leave_dropped(Dropped {
        active: None,
        outgoing: Some(test_call::call()),
    });
    // The exit finds the slot empty.
    let leaving = take_every_call(&mut CallSlot::default());
    assert!(leaving.is_empty());
    assert_eq!(*open_calls::count().borrow(), 1, "the call being left");
    assert!(
        within(leave_everything(leaving), LEAVES_WITHIN).await,
        "within the limit"
    );
    assert_eq!(server.requests_to(&leg).len(), 1);
    assert!(
        answered.load(Ordering::SeqCst),
        "the exit went on before the hang-up was answered"
    );
}

/// Leave room just before Quit, the room slow to answer: the main meeting
/// that comes back once it has is still in the slot, so the exit leaves it
/// within the limit, and the room's hang-up is waited for too (TASK-1361).
#[tokio::test]
async fn an_exit_leaves_the_meeting_that_waits_for_a_slow_room() {
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let server = MockServer::start();
    let (room_leg, main_leg) = (test_call::leg("callLeg2"), test_call::leg("callLeg"));
    // Answered only once the test says so.
    let (answer, told) = std::sync::mpsc::channel::<()>();
    let told = std::sync::Mutex::new(told);
    server.on("DELETE", &room_leg, move |_| {
        let _ = told.lock().unwrap().recv();
        Reply::json(200, serde_json::json!({}))
    });
    server.json("DELETE", &main_leg, 200, serde_json::json!({}));
    let mut slot = Box::<CallSlot>::default();
    slot.outgoing = Some(test_call::call());
    // (The room's leg, told apart from the main meeting's.)
    let moved = serde_json::json!({
        "callAgentPath": "call/mediaAcknowledgement/",
        "body": { "links": { "callLeg": room_leg } },
    })
    .to_string();
    let links = teams_cli::calling::outgoing::leg_retarget(&moved).expect("a moved leg");
    let _ = call_handover_logic::leg_moved(&mut slot, links, &moved);
    slot.held_main = Some((test_call::call(), QString::default(), QString::default()));

    let (room, main) = call_handover_logic::leave_from_room(&mut slot, true);
    assert!(room.is_some() && main.is_none());
    let back_to = slot.way_back.clone().expect("the main meeting comes back");
    let leaving_room = tokio::spawn(call_handover_logic::leave_room_call(room));
    tokio::time::timeout(LEAVES_WITHIN, sent(&server, &room_leg))
        .await
        .expect("the room's hang-up went out");
    let exit = within(leave_everything(take_every_call(&mut slot)), LEAVES_WITHIN);
    tokio::pin!(exit);
    tokio::select! {
        _ = &mut exit => panic!("the exit ended without the main meeting's leave"),
        () = sent(&server, &main_leg) => {}
    }
    let early = tokio::time::timeout(std::time::Duration::from_millis(100), &mut exit).await;
    assert!(early.is_err(), "the exit waits for the room's answer too");
    answer.send(()).expect("the room's hang-up is waiting");
    assert!(exit.await, "within the limit");
    leaving_room.await.expect("the room is left");
    assert!(
        call_handover_logic::comes_back(&mut slot, &back_to).is_none(),
        "nothing comes back as OST quits"
    );
}

/// Leave, or an exit, as a placed call connects, too late for its cancel to
/// be heard: the call isn't kept but left, the exit waits for that, and it
/// ends as one that was cancelled in time, as does a start that failed by
/// then. A call nobody left is kept, and its failure stays what it was.
#[tokio::test]
async fn a_call_left_as_it_connects_is_hung_up() {
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let server = MockServer::start();
    let leg = test_call::leg("callLeg");
    server.on("DELETE", &leg, |_| Reply::json(200, serde_json::json!({})));
    assert!(unless_left(Ok(test_call::call()), true).is_ok());
    let ended = |start, wanted| unless_left(start, wanted).err().unwrap().to_string();
    let busy = || Err(anyhow::anyhow!("busy"));
    assert_eq!(ended(busy(), true), "busy");
    assert_eq!(ended(busy(), false), "Call cancelled");
    assert_eq!(ended(Ok(test_call::call()), false), "Call cancelled");
    let leaving = take_every_call(&mut CallSlot::default());
    assert!(
        within(leave_everything(leaving), LEAVES_WITHIN).await,
        "within the limit"
    );
    assert_eq!(server.requests_to(&leg).len(), 1, "only the call left");
}

/// Two calls ring at once and both are declined just before Quit
/// (TASK-1138): both are out of the slot, each in its own task, the second
/// as the ringing one it had become; the exit drops neither and waits until
/// the service answered both.
#[tokio::test]
async fn an_exit_waits_for_both_calls_declined_at_once() {
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let server = MockServer::start();
    server.sign_in();
    let link = |id: &str| format!("https://api.flightproxy.teams.microsoft.com/exit-test/{id}");
    let rung = |id: &str| {
        let links = serde_json::json!({"attach": link("attach"), "reject": link(id)});
        IncomingCall::parse(
            &serde_json::json!({
                "callNotification": {"from": {"id": "8:orgid:caller"}, "links": links},
                "debugContent": {"callId": id, "ecsEtag": "e"},
            })
            .to_string(),
        )
        .expect("an invitation")
    };
    let answered = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for (id, ms) in [("first", 100), ("second", 300)] {
        let done = answered.clone();
        server.on("DELETE", &link(id), move |_| {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            done.fetch_add(1, Ordering::SeqCst);
            Reply::json(200, serde_json::json!({}))
        });
    }
    let mut slot = CallSlot {
        ringing: Some(rung("first")),
        waiting: Some(rung("second")),
        ..CallSlot::default()
    };
    let first = slot.take_rung(|_| true).expect("the first");
    slot.ringing = slot.waiting.take();
    let clicked = slot.ringing.as_ref().unwrap().invite_key();
    let (second, _) = call_waiting::take_clicked(&mut slot, clicked).expect("the second");
    for call in [first, second] {
        // (As decline_call and decline_waiting_call do: the test below.)
        let declining = running();
        tokio::spawn(async move {
            let _declining = declining;
            call_waiting::send_decline(&call).await;
        });
    }
    let leaving = take_every_call(&mut slot);
    assert_eq!((leaving.leaves(), leaving.dropped), (0, 0), "taken already");
    assert_eq!(*open_calls::count().borrow(), 2, "both being declined");
    assert!(
        within(leave_everything(leaving), LEAVES_WITHIN).await,
        "within the limit"
    );
    assert_eq!(
        answered.load(Ordering::SeqCst),
        2,
        "the exit went on before both declines were answered"
    );
}

/// Where a call isn't there to count itself for a moment, its task holds
/// the exit's guard (Codex on #1170): a consult or a transfer to someone
/// from before its call is placed, the main meeting between its leave and
/// its conversation kept, a decline until it is answered. The transfer's
/// call can be withdrawn by the exit like the others.
#[test]
fn the_moments_without_a_call_hold_the_exits_guard() {
    let calling = include_str!("backend_calling.rs");
    let first = |src: &str, name: &str, end: &str, held: &str| {
        let f = body(src, name, end);
        let lines = &f[f.find(" {\n").unwrap() + 3..];
        let first = lines.lines().map(str::trim).find(|l| !l.starts_with("//"));
        assert_eq!(first, Some(held), "{name}");
    };
    let held = "let _running = call_teardown::running();";
    let backend = include_str!("backend.rs");
    first(backend, "async fn leave_and_keep_main(", "\n}\n", held);
    first(calling, "async fn take_transfer(", "\n}\n", held);
    let waiting = include_str!("call_waiting.rs");
    for (src, name) in [
        (calling, "pub fn decline_call("),
        (waiting, "pub fn decline_waiting_call("),
    ] {
        let f = body(src, name, "\n    }\n");
        let guard = f.find("let declining = call_teardown::running();").unwrap();
        let spawn = f.find("runtime().spawn(async move {").unwrap();
        assert!(guard < spawn, "{name}");
        let task = f[spawn..].lines().nth(1).unwrap().trim();
        assert_eq!(task, "let _declining = declining;", "{name}");
        // Sent in that task, never handed on to the window's event loop,
        // which may have ended (TASK-1138).
        assert!(f[spawn..].contains("send_decline(&call).await;"), "{name}");
        assert!(!f[spawn..].contains("decline_call()"), "{name}");
    }
    // No other place declines a call.
    let sources = [backend, calling, waiting];
    let all = |what: &str| -> usize { sources.iter().map(|s| s.matches(what).count()).sum() };
    assert_eq!(all("send_decline(&call)"), 2);
    assert_eq!(all(".decline("), 1, "send_decline's own");
    let consult = body(calling, "pub fn consult_call(", "\n    }\n");
    let guard = consult.find("let running = call_teardown::running();");
    assert!(guard.unwrap() < consult.find("runtime().spawn(").unwrap());
    // A transfer being placed is withdrawn with its call (`Placing`), as
    // the exit takes the slot's calls.
    let exit = body(
        include_str!("call_teardown.rs"),
        "pub(crate) fn end_every_call_at_exit()",
        "\n}\n",
    );
    let off = exit.find("call_transfer::call_off();").unwrap();
    assert!(exit.find("call_slot().lock().await;").unwrap() < off);
    assert!(off < exit.find("take_every_call(&mut guard)").unwrap());
}

/// The exit withdraws a consult still being placed. (A transfer:
/// `call_transfer::call_off`, call_transfer_logic_tests.rs.)
#[tokio::test]
async fn an_exit_withdraws_a_consult_being_placed() {
    let (consult, told) = tokio::sync::oneshot::channel();
    let mut slot = CallSlot {
        cancel_consult: Some(consult),
        ..CallSlot::default()
    };
    assert!(take_every_call(&mut slot).is_empty());
    assert!(slot.cancel_consult.is_none());
    assert_eq!(told.await, Ok(()), "told to go, not dropped");
}

/// The pre-join's call as it stands in the slot once it is placed.
fn preheat(tag: &str, call: Option<OutgoingCall>) -> Preheat {
    Preheat {
        url: String::new(),
        tag: tag.into(),
        call,
        cancel: None,
        stop: Default::default(),
        breakout: None,
        joining: false,
        early: Vec::new(),
    }
}

/// The pre-join's minute over: its call is taken out of the slot
/// (prejoin_call_logic's take_expired) and left by a task. It counts itself
/// all the way, so an exit between those steps waits for the leave too.
#[tokio::test]
async fn an_exit_waits_for_a_preheated_call_whose_minute_is_over() {
    const TAG: &str = "exit-test-expired";
    let _turn = EXIT_WAITS.lock().await;
    let _here = open_calls::count_here();
    let server = MockServer::start();
    let link = test_call::l("leave");
    let answered = Arc::new(AtomicBool::new(false));
    let done = answered.clone();
    server.on("POST", &link, move |_| {
        std::thread::sleep(std::time::Duration::from_millis(200));
        done.store(true, Ordering::SeqCst);
        Reply::json(200, serde_json::json!({}))
    });
    let mut slot = CallSlot {
        preheat: Some(preheat(TAG, Some(test_call::call()))),
        ..CallSlot::default()
    };
    let expired = prejoin_call_logic::take_expired(&mut slot, true, TAG);
    // Out of the slot, not yet with the task that leaves it: the exit finds
    // the slot empty.
    assert!(take_every_call(&mut slot).is_empty());
    let exit = within(leave_everything(Leaving::default()), LEAVES_WITHIN);
    tokio::pin!(exit);
    let mut asked = std::task::Context::from_waker(std::task::Waker::noop());
    assert!(
        exit.as_mut().poll(&mut asked).is_pending(),
        "the exit went on while the call was in neither place"
    );
    dispose_preheat(&mut slot, expired.expect("the pre-join's own call"));
    assert!(exit.await, "within the limit");
    assert_eq!(server.requests_to(&link).len(), 1);
    assert!(
        answered.load(Ordering::SeqCst),
        "the exit went on before the leave was answered"
    );
}

/// The pre-join's call is one the exit waits for too (Codex on #1170):
/// while it is being placed (until it is in the slot or its cancel is
/// out), while it is left, and while Join now takes it over; and no moment
/// between, where the exit would find it nowhere.
#[test]
fn the_pre_joins_call_holds_the_exits_guard() {
    let backend = include_str!("backend.rs");
    let calling = include_str!("backend_calling.rs");
    // Placed: held from before the slot knows of it, let go once, after
    // its call was stored and the slot let go.
    let place = body(backend, "async fn preheat_for_prejoin(", "\n}\n");
    let at = |s: &str| {
        assert_eq!(place.matches(s).count(), 1, "{s}");
        place.find(s).unwrap()
    };
    let held = at("let mut placing = Some(call_teardown::running());");
    assert!(held < at("request.replace_preheat(&mut slot, Some(preheat))"));
    let gone = at("drop(placing.take());");
    assert!(at("p.call = Some(call);") < gone);
    assert!(at("\"leaving the withdrawn preheated call: {}\"") < gone);
    assert!(place[..gone].trim_end().ends_with("drop(slot);"));
    // Taken over or left by Join now: each task holds it from its start.
    let picked = body(
        calling,
        "    pub(super) fn join_meeting_picked(",
        "\n    }\n",
    );
    let tasks: Vec<&str> = picked
        .split("runtime().spawn(async move {")
        .skip(1)
        .collect();
    assert_eq!(tasks.len(), 3, "left twice, joined once");
    for task in tasks {
        let first = task.trim_start().lines().next().unwrap_or_default();
        assert!(
            ["let _leaving = leaving;", "let _joining = joining;"].contains(&first),
            "{first}"
        );
    }
    assert_eq!(picked.matches("= call_teardown::running();").count(), 3);
    // Taken out of the slot to be left: the leave is counted before the
    // slot is let go.
    let mut left = 0;
    for src in [backend, calling] {
        assert!(!src.contains("lock().await.preheat.take()"));
        for after in src.split("slot.preheat.take()").skip(1) {
            let Some(leave) = after.find("dispose_preheat(") else {
                continue;
            };
            assert!(
                !after[..leave].contains("drop(slot)"),
                "{}",
                &after[..leave]
            );
            left += 1;
        }
    }
    assert!(left >= 5, "the places that leave it were read: {left}");
    // Its minute over, it is taken out by prejoin_call_logic's take_expired:
    // left in the same hold of the slot too (neither let go nor in a block
    // of its own that ends before the leave).
    let logic = include_str!("prejoin_call_logic.rs");
    assert_eq!(logic.matches("preheat.take()").count(), 1);
    let expired = &place[at("prejoin_call_logic::take_expired(")..];
    let expired = &expired[..expired.find("dispose_preheat(").unwrap()];
    assert!(
        !expired.contains("drop(slot)") && !expired.contains("};"),
        "{expired}"
    );
}
