// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Hold was pressed and the call couldn't be put on hold (TASK-1457): it
//! goes on, but who pressed Hold is neither heard nor seen until they turn
//! it on again. A placed call in these tests has no media, and its mute is
//! the window's; an answered one keeps its mic's own flags.

use super::*;
use camera_switch::Start;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::{MockServer, Reply};

/// The call slot, the hold's turn and the window's mute are the process's.
fn alone() -> [std::sync::MutexGuard<'static, ()>; 2] {
    let alone = [&CALL_SLOT_TESTS, &join_audio_tests::SHARED]
        .map(|one| one.lock().unwrap_or_else(|e| e.into_inner()));
    window_shows_muted(false);
    alone
}

fn run<T>(test: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(test)
}

fn signed_in() -> MockServer {
    let server = MockServer::start();
    server.sign_in();
    server
}

async fn shown(slot: CallSlot) {
    *call_slot().lock().await = slot;
}

/// A call you placed.
fn placed() -> CallSlot {
    CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    }
}

/// A call you answered, which has no link to hold it by.
fn answered() -> CallSlot {
    CallSlot {
        active: Some(ActiveCall::invited_for_tests(json!({ "links": {} }), None)),
        ..Default::default()
    }
}

/// The answered call's mic: (muted, held).
async fn mic() -> (bool, bool) {
    let slot = call_slot().lock().await;
    let call = slot.active.as_ref().expect("the answered call");
    (call.mic_muted_for_tests(), call.mic_held_for_tests())
}

fn window_muted() -> bool {
    WINDOW_MUTED.load(Ordering::SeqCst)
}

fn hold_answers(server: &MockServer, status: u16, resume: Option<String>) {
    let links = resume.map_or(json!({}), |link| json!({ "resume": link }));
    let reply = json!({ "holdResponse": { "links": links } });
    server.json("POST", &test_call::leg("hold"), status, reply);
}

/// A function of backend.rs, or what's asked for of another source.
fn of(start: &str) -> &'static str {
    within(include_str!("backend.rs"), start, "\n}\n")
}

fn within(src: &'static str, start: &str, end: &str) -> &'static str {
    let at = src.find(start).unwrap_or_else(|| panic!("no {start}"));
    &src[at..at + src[at..].find(end).unwrap()]
}

fn in_order(text: &str, steps: &[&str]) {
    let mut at = 0;
    for step in steps {
        let found = text[at..]
            .find(step)
            .unwrap_or_else(|| panic!("{step}: missing, or too early"));
        at += found + step.len();
    }
}

/// Refused, answered without a way to resume it or with a foreign one: the
/// call is muted, and an unmute asked before that opens nothing any more.
#[test]
fn a_hold_that_fails_or_is_unclear_leaves_you_muted() {
    let _alone = alone();
    let foreign = Some("https://evil.example/r".to_string());
    for (status, resume) in [(503, None), (403, None), (200, None), (200, foreign)] {
        let server = signed_in();
        hold_answers(&server, status, resume.clone());
        window_shows_muted(false);
        let asked = MUTE_TURNS.load(Ordering::SeqCst);
        let held = run(async {
            shown(placed()).await;
            let held = set_first_held_in(None, true).await;
            shown(CallSlot::default()).await;
            held
        });
        assert!(held.is_err(), "{status} {resume:?}");
        assert!(window_muted(), "{status} {resume:?}: the mic is open");
        let now = MUTE_TURNS.load(Ordering::SeqCst);
        assert!(
            !mute_turn_stands(asked, now),
            "an older unmute still opens it"
        );
    }
}

/// The mic is muted, then the hold let go: the call goes on, unheard.
#[test]
fn an_answered_call_that_cant_be_held_goes_on_muted() {
    let _alone = alone();
    let _server = signed_in();
    run(async {
        shown(answered()).await;
        assert_eq!(mic().await, (false, false));
        assert!(set_first_held_in(None, true).await.is_err());
        assert_eq!(mic().await, (true, false));
        shown(CallSlot::default()).await;
    });
    assert!(window_muted());
    in_order(
        of("\nfn let_go_shut("),
        &["call.set_muted(true);", "call.set_held(false);"],
    );
}

/// A hold that goes through leaves the mic as it was, also when it's taken
/// back.
#[test]
fn a_hold_taken_back_leaves_the_mic_as_it_was() {
    let _alone = alone();
    let server = signed_in();
    hold_answers(&server, 200, Some(test_call::leg("resume")));
    server.json("POST", &test_call::leg("resume"), 200, json!({}));
    for muted in [false, true] {
        window_shows_muted(muted);
        run(async {
            shown(placed()).await;
            set_first_held_in(None, true).await.unwrap();
            assert_eq!(window_muted(), muted, "held");
            set_first_held_in(None, false).await.unwrap();
            shown(CallSlot::default()).await;
        });
        assert_eq!(window_muted(), muted, "resumed");
    }
    assert_eq!(server.requests_to(&test_call::leg("resume")).len(), 2);
}

/// Hold, then Resume while the hold is still out, and the hold fails: the
/// Resume has nothing to take back and is done. It failed before, and the
/// window went back to "on hold" with the mic open.
#[test]
fn a_resume_pressed_before_the_hold_failed_is_done() {
    use std::time::Duration;
    let _alone = alone();
    let server = signed_in();
    let (answer, out) = std::sync::mpsc::channel::<()>();
    let out = std::sync::Mutex::new(out);
    server.on("POST", &test_call::leg("hold"), move |_| {
        let _ = out.lock().unwrap().recv_timeout(Duration::from_secs(20));
        Reply::json(503, json!({}))
    });
    let (held, resumed) = run(async {
        shown(placed()).await;
        let resume = async {
            while server.requests_to(&test_call::leg("hold")).is_empty() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            let _ = answer.send(());
            set_first_held_in(None, false).await
        };
        let both = tokio::join!(set_first_held_in(None, true), resume);
        shown(CallSlot::default()).await;
        both
    });
    assert!(held.is_err());
    resumed.expect("the window shows the call on hold again");
    assert!(window_muted(), "the mic is open");
}

/// The hold for another call (a waiting one accepted, a held one resumed):
/// failed, the media stays held until it's known whether the window turns
/// to that call. Only if it doesn't is the call let go, muted.
#[test]
fn a_hold_for_another_call_lets_go_only_when_the_switch_is_off() {
    let _alone = alone();
    let _server = signed_in();
    run(async {
        for switched in [false, true] {
            window_shows_muted(false);
            shown(answered()).await;
            let failed = hold_or_resume(None, true).await.unwrap_err();
            assert_eq!(mic().await, (false, true), "it stays held meanwhile");
            assert!(!window_muted());
            assert!(HOLD_PRESS.try_lock().is_err(), "another press came between");
            if switched {
                drop(failed);
                assert_eq!(mic().await, (false, true));
            } else {
                failed.put_back().await;
                assert_eq!(mic().await, (true, false));
            }
            assert_eq!(window_muted(), !switched);
            assert!(
                HOLD_PRESS.try_lock().is_ok(),
                "the next press waits for ever"
            );
        }
        shown(CallSlot::default()).await;
    });
    let waiting = include_str!("call_waiting.rs");
    for switch in [
        "    pub fn accept_waiting_call(",
        "    pub fn resume_held_call(",
    ] {
        let switch = within(waiting, switch, "\n    }\n");
        in_order(
            switch,
            &[
                "Some(hold_or_resume(",
                "undo_hold = |",
                "runtime().spawn(failed.put_back());",
                "undo_hold(",
                "return;",
                "hold_shown(&qt, &mut slot, ui, first)",
            ],
        );
    }
    // The held call's own Resume waits for the press: let go by then.
    in_order(
        within(waiting, "    pub fn resume_held_call(", "\n    }\n"),
        &[
            "if let Some(Err(failed)) = first_held {",
            "set_first_held_in(Some(&target), false).await",
        ],
    );
}

/// Held for a waiting call while our hold was out: it stays so, and its mic
/// is as it was when that call is over.
#[test]
fn a_call_held_for_another_meanwhile_stays_held() {
    let _alone = alone();
    let _server = signed_in();
    run(async {
        shown(answered()).await;
        let press = hold_media_at_press(None).await.expect("it wasn't held");
        press.queue.force_hold();
        put_back_hold(press).await;
        assert_eq!(mic().await, (false, true));
        shown(CallSlot::default()).await;
    });
    assert!(!window_muted());
}

/// The camera that waited for Resume stays off, and so does one turned on
/// before the hold whose answer is still out. Another call's isn't touched.
#[test]
fn a_failed_hold_keeps_the_camera_off() {
    let _alone = alone();
    let mut slot = answered();
    let queue = slot.active.as_ref().unwrap().queue().clone();
    let other = OpQueue::default();
    camera_waits_for_resume(&mut slot, &queue, true, Start::default());
    slot.camera_starts.offered(&queue, Start::default());
    slot.camera_starts.offered(&other, Start::default());
    assert_eq!(let_go_shut(&mut slot, &queue), (true, true));
    assert!(camera_to_resume(&mut slot).is_none(), "it came back");
    assert!(slot.camera_starts.answered(&queue).unwrap().stays_off);
    assert!(!slot.camera_starts.answered(&other).unwrap().stays_off);
    // No camera waited: the call isn't told of one.
    assert_eq!(let_go_shut(&mut slot, &queue), (true, false));

    let back = of("\nasync fn put_back_hold(");
    assert!(!back.contains("camera_after_hold"), "it comes back");
    in_order(
        back,
        &[
            "if !press.puts_back() {",
            "return;",
            "let_go_shut(&mut guard, &press.queue)",
            "this.hold_failed();",
            "drop(guard);",
            "if camera {",
            "close_camera_line(press.queue).await;",
        ],
    );
    let calling = include_str!("backend_calling.rs");
    in_order(
        within(calling, "pub(crate) async fn reoffer_reply(", "\n}\n"),
        &[
            "let held = call.is_held() && !start.stays_off;",
            "Ok(ReofferStep::StartCamera) if held => {",
            "Ok(ReofferStep::StartCamera) if start.stays_off => {",
            "Ok((Some(false), None))",
            "Ok(ReofferStep::StartCamera) => {",
        ],
    );
}

/// A call that isn't the one shown by then is muted too; the window's mute
/// is another call's.
#[test]
fn a_call_not_shown_any_more_leaves_the_window_alone() {
    let _alone = alone();
    let mut slot = answered();
    let queue = slot.active.as_ref().unwrap().queue().clone();
    call_waiting::Held::hold_shown_for_tests(&mut slot);
    slot.outgoing = Some(test_call::call());
    assert_eq!(let_go_shut(&mut slot, &queue), (false, false));
    let held = call_waiting::held_calls(&slot).next().unwrap();
    assert!(held.active().unwrap().mic_muted_for_tests());
    assert!(!window_muted());
}

/// The window says it: muted first, then why; gone with the next hold that
/// goes through, and with the call.
#[test]
fn the_window_says_that_you_are_muted_and_why() {
    let calling = include_str!("backend_calling.rs");
    in_order(
        within(calling, "    pub(super) fn hold_failed(", "\n    }\n"),
        &[
            "calling::set_call_muted(true);",
            "self.as_mut().mute_mic();",
            "calling::set_call_hold_failed(true);",
        ],
    );
    in_order(
        within(calling, "    pub fn toggle_hold(", "\n    }\n"),
        &[
            "if held && result.is_ok() {",
            "calling::set_call_hold_failed(false);",
        ],
    );
    assert!(
        within(calling, "    pub(super) fn end_call_ui(", "\n    }\n")
            .contains("calling::set_call_hold_failed(false);")
    );
    let waiting = include_str!("call_waiting.rs");
    for other in [
        "    pub fn accept_waiting_call(",
        "    fn restore_held_call(",
    ] {
        assert!(
            within(waiting, other, "\n    }\n").contains("calling::set_call_hold_failed(false);"),
            "{other}"
        );
    }
}
