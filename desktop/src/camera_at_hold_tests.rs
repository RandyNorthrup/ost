// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Our camera while we hold a call (TASK-1220): the device is closed at the
//! hold and comes back with Resume. A call in these tests has no media, so
//! what needs a running camera is read from the source.

use super::*;
use camera_switch::Start;

/// The first function in `src` that begins with `start`, up to its end.
fn body<'a>(src: &'a str, start: &str, end: &str) -> &'a str {
    let at = src.find(start).unwrap_or_else(|| panic!("no {start}"));
    &src[at..at + src[at..].find(end).unwrap()]
}

/// A function of backend.rs.
fn of(start: &str) -> &'static str {
    body(include_str!("backend.rs"), start, "\n}\n")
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

/// The camera that waits comes back once, and only while its own call is the
/// one shown. A camera that was off at the hold brings back nothing, not one
/// from an earlier hold either.
#[test]
fn a_camera_waits_for_the_resume_of_its_own_call() {
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    assert!(camera_to_resume(&mut slot).is_none(), "nothing waits");
    camera_waits_for_resume(&mut slot, &queue, true, Start::default());

    let other = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let first = slot.active.replace(other);
    assert!(
        camera_to_resume(&mut slot).is_none(),
        "another call's Resume brought it back"
    );
    slot.active = first;
    let (camera, _) = camera_to_resume(&mut slot).expect("its own Resume");
    assert!(camera.queue.same(&queue));
    assert!(camera_to_resume(&mut slot).is_none(), "twice");

    camera_waits_for_resume(&mut slot, &queue, true, Start::default());
    camera_waits_for_resume(&mut slot, &queue, false, Start::default());
    assert!(camera_to_resume(&mut slot).is_none(), "off at the hold");
}

/// A screen locked meanwhile (with "Turn off my camera and mic when my
/// screen locks"): the camera stays off, and its call still hears that.
#[test]
fn a_locked_screen_leaves_the_camera_off_at_resume() {
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    // Held when the screen had locked once less or more than by now.
    let before = Locks::new();
    before.lock();
    for (asked, back) in [(LOCKS.asked(), true), (before.asked(), false)] {
        let avatar = false;
        camera_waits_for_resume(&mut slot, &queue, true, Start { avatar, asked });
        let (camera, _) = camera_to_resume(&mut slot).expect("its call is told");
        assert_eq!(LOCKS.may_start(camera.start.asked), back);
    }
}

/// Turned on in a call we hold, it starts nothing and waits for Resume,
/// before anything is asked; the latest click counts, also one off.
#[test]
fn a_camera_click_in_a_held_call_waits_for_resume() {
    use CameraClick::{Ask, Held, Turn};
    for (on, held, asks, does) in [
        (true, false, false, Turn),
        (true, false, true, Ask),
        (true, true, false, Held),
        (true, true, true, Held),
        (false, false, false, Turn),
        (false, false, true, Turn),
        (false, true, false, Turn),
        (false, true, true, Turn),
    ] {
        assert_eq!(CameraClick::of(on, held, asks), does, "{on} {held} {asks}");
    }
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    camera_waits_for_resume(&mut slot, &queue, true, Start::default());
    assert_eq!(camera_click(&mut slot, false, None, Start::default()), Turn);
    assert!(slot.camera_resumes.is_none(), "turned off since");
    in_order(
        of("\nfn camera_click("),
        &[
            "call.is_held()",
            "CameraClick::of(on, held, consent_blocks(slot))",
            "if !on || click == CameraClick::Held {",
            "camera_waits_for_resume(slot, &queue, on, start);",
        ],
    );
    in_order(
        body(
            include_str!("backend_calling.rs"),
            "    pub fn toggle_camera(",
            "\n    }\n",
        ),
        &[
            "match camera_click(slot, on, expected.as_deref(), start) {",
            "CameraClick::Held => {",
            "gone(&qt);",
            "return;",
            "set_camera(on, device)",
        ],
    );
    // Another camera chosen meanwhile starts nothing either.
    in_order(
        of("\nasync fn switch_call_camera("),
        &[
            "MediaCall::of(&mut guard).filter(|c| !c.is_held())",
            "return;",
            "camera_switch::switch_camera(",
        ],
    );
}

/// The press closes the camera under the lock that holds our media, with a
/// turn of its own; the window shows it off, and a meeting is told.
#[test]
fn a_hold_press_closes_the_camera_and_notes_it() {
    let press = of("\nasync fn hold_media_at_press(");
    in_order(
        press,
        &[
            "if call.is_held() {",
            "return None;",
            "call.set_held(true);",
            "let camera = call.camera_on();",
            "avatar: call.camera_is_avatar(),",
            "asked: LOCKS.asked(),",
            "if camera {",
            "stop_camera_for_hold(&mut call);",
            "camera_waits_for_resume(&mut guard, &press.queue, camera, start);",
        ],
    );
    assert_eq!(press.matches(".await").count(), 1, "only the slot's lock");
    in_order(
        of("\nfn stop_camera_for_hold("),
        &[
            "call.set_camera(false)",
            "CAMERA_TURNS.fetch_add(1, Ordering::SeqCst);",
            "if call_generation() == generation {",
            "calling::set_call_camera_pending(false);",
            "calling::set_call_camera_on(false);",
            "if call.describes_media() {",
            "describe_media(describe).await",
        ],
    );
}

/// Every way our hold ends brings it back: Resume, a consult's end, a hold
/// the service refused.
#[test]
fn every_end_of_our_hold_brings_the_camera_back() {
    in_order(
        of("async fn set_first_held_in("),
        &[
            "put_back_hold(press).await;",
            "if !held && result.is_ok() {",
            "camera_after_hold().await;",
        ],
    );
    in_order(
        of("async fn resume_if_idle("),
        &[
            "let resumed = media_op(",
            "if matches!(resumed, Some(Ok(()))) {",
            "camera_after_hold().await;",
        ],
    );
    in_order(
        of("async fn put_back_hold("),
        &[
            "if !press.puts_back() {",
            "return;",
            "call.set_held(false);",
            "drop(guard);",
            "camera_after_hold().await;",
        ],
    );
}

/// It turns on as a press turns it on, in that call only and once that call
/// goes again; one that stays off is told to the call.
#[test]
fn it_comes_back_as_a_press_would_turn_it_on() {
    let back = of("\nasync fn camera_after_hold(");
    in_order(
        back,
        &[
            "camera_to_resume(&mut slot)",
            "return;",
            "let blocked = consent_blocks(&slot);",
            "let on = LOCKS.may_start(start.asked);",
            "if on && let Some(qt) = call_qt() {",
            "shown_call_id(this.rust()) != id || calling::call_camera_on()",
            "return;",
            "if LOCKS.may_start(start.asked)",
            "&& comes_back_as_it_was(start.avatar, camera_device().as_deref())",
            "this.toggle_camera();",
            "} else {",
            "close_camera_line(queue)",
            "if blocked || !on {",
            "close_camera_line(queue)",
        ],
    );
    assert!(!back.contains("set_camera("), "past a press's checks");
    let resume = of("\nfn camera_to_resume(");
    assert!(resume.contains("shown_media(slot, &queue).filter(|c| !c.is_held())?"));
}

/// The answer to a camera asked for before the hold starts none in it: it
/// waits for Resume too, before any question. A camera the call took that
/// doesn't run, whatever kept it, is told to the call.
#[test]
fn an_answer_in_a_held_call_starts_no_camera() {
    let reply = body(
        include_str!("backend_calling.rs"),
        "pub(crate) async fn reoffer_reply(",
        "\n}\n",
    );
    in_order(
        reply,
        &[
            "let camera_open = matches!(step, Ok(ReofferStep::StartCamera));",
            "let held = call.is_held();",
            "Ok(ReofferStep::StartCamera) if held => {",
            "Ok((Some(false), None))",
            "Ok(ReofferStep::StartCamera) if blocked => {",
            "Ok(ReofferStep::StartCamera) => {",
            "camera_open && !held && !matches!(result, Ok((Some(true), _)))",
            "if camera_open && held {",
            "camera_waits_for_resume(slot, &queue, true, start);",
            "drop(guard);",
            "c.acknowledge_answer_request(&auth, &link)",
            "if let Some(queue) = camera_gone {",
            "close_camera_line(queue)",
        ],
    );
}

/// Your avatar as your video, turned off while we hold the call (the video
/// flyout's Effects tab does that too, as your video shows off): your camera
/// doesn't come back in its place.
#[test]
fn an_avatar_comes_back_only_as_your_avatar() {
    use teams_cli::calling::camera::AVATAR_DEVICE;
    let yours = Some("/dev/video-yours");
    for (avatar, device, back) in [
        (true, Some(AVATAR_DEVICE), true),
        (true, yours, false),
        (true, None, false),
        (false, yours, true),
        (false, None, true),
        // Your avatar chosen meanwhile takes your camera's place.
        (false, Some(AVATAR_DEVICE), true),
    ] {
        let does = comes_back_as_it_was(avatar, device);
        assert_eq!(does, back, "{avatar} {device:?}");
    }
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    for avatar in [true, false] {
        let start = Start {
            avatar,
            ..Default::default()
        };
        camera_waits_for_resume(&mut slot, &queue, true, start);
        let (camera, _) = camera_to_resume(&mut slot).expect("it waits");
        assert_eq!(camera.start.avatar, avatar);
    }
}

/// An answer that comes while we hold the call: what you turned on is read
/// before the answer is taken (the re-offer's own note goes with it), and
/// waits for Resume from the same lock on.
#[test]
fn an_answer_on_hold_hands_your_avatar_on_to_resume() {
    let reply = body(
        include_str!("backend_calling.rs"),
        "pub(crate) async fn reoffer_reply(",
        "\n}\n",
    );
    in_order(
        reply,
        &[
            "let mut guard = call_slot().lock().await;",
            "slot.camera_starts.answered(&queue)",
            "take_reoffer_answer(",
            "Ok(ReofferStep::StartCamera) if held => {",
            "camera_waits_for_resume(slot, &queue, true, start);",
            "drop(guard);",
        ],
    );
}

/// The camera's end goes to that call wherever it is, and not over a camera
/// that is on by then or whose offer is out.
#[test]
fn a_camera_that_stays_off_is_told_to_its_call() {
    let close = of("\nasync fn close_camera_line(");
    in_order(
        close,
        &[
            "let starts = slot.camera_starts.waits_on(queue);",
            "media_by_queue(slot, queue).filter(|c| !starts && !c.camera_on())",
            "match off(&mut guard, &queue) {",
            "if call.describes_media() => Some(describe_call(&call))",
            "if call.can_reoffer() => None",
            "media_op_for(queue,",
            "off(slot, queue)",
            "Reoffer::Camera(false)",
        ],
    );
    assert!(!close.contains("MediaCall::of(") && !close.contains("shown_media("));
}

/// A call that another one took the place of (call waiting, a breakout room)
/// has its camera off when it's back, as before the hold brought it back.
#[test]
fn a_call_put_aside_gets_no_camera_back() {
    in_order(
        body(include_str!("call_waiting.rs"), "\nfn hold_shown(", "\n}\n"),
        &["slot.camera_resumes = None;", "c.set_camera(false, None)"],
    );
    in_order(
        body(
            include_str!("backend_calling.rs"),
            "    pub fn join_room_holding_main(",
            "\n    }\n",
        ),
        &[
            "call.set_camera(false, None)",
            "slot.camera_resumes = None;",
            "call.set_held(true);",
        ],
    );
}
