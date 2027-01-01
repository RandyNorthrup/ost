// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! "Turn off my camera and mic when my screen locks" (Settings ▸ Privacy).
//! A call in these tests has no media, so what needs a running camera or a
//! window is read from the source.

use super::*;
use camera_switch::Start;
use lock_media::{IdleLines, Lines, has_our_media};

/// The first function in `src` that begins with `start`, up to its end.
fn body<'a>(src: &'a str, start: &str, end: &str) -> &'a str {
    let at = src.find(start).unwrap_or_else(|| panic!("no {start}"));
    &src[at..at + src[at..].find(end).unwrap()]
}

/// A function of backend.rs, and one of the CallBackend.
fn of(start: &str) -> &'static str {
    body(include_str!("backend.rs"), start, "\n}\n")
}
fn click(start: &str) -> &'static str {
    body(include_str!("backend_calling.rs"), start, "\n    }\n")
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

/// What was asked for before a lock doesn't start after it; what is asked
/// for since does, until the next.
#[test]
fn a_lock_ends_what_was_asked_for_before_it() {
    let locks = Locks::new();
    let before = locks.asked();
    assert!(locks.may_start(before));
    locks.lock();
    assert!(!locks.may_start(before));
    let since = locks.asked();
    assert!(locks.may_start(since));
    locks.lock();
    assert!(!locks.may_start(since) && !locks.may_start(before));
}

/// The lock counts in every call of ours, one that is only starting or
/// waits in the lobby too.
#[test]
fn a_lock_counts_in_a_call_that_is_only_starting() {
    for (state, ours) in [
        ("calling", true),
        ("connecting", true),
        ("lobby", true),
        ("connected", true),
        ("", false),
        ("ended", false),
        ("ringing", false),
        ("parked", false),
    ] {
        assert_eq!(has_our_media(state), ours, "{state}");
    }
}

/// A 1:1 call hears of the lines that carry nothing any more one after the
/// other, each once, and of none that carries something again.
#[test]
fn a_call_hears_of_its_idle_lines_one_by_one() {
    let (call, other) = (OpQueue::default(), OpQueue::default());
    let none = Lines::default();
    let camera = Lines {
        camera: true,
        share: false,
    };
    let share = Lines {
        camera: false,
        share: true,
    };
    let mut lines = IdleLines::default();
    assert!(!lines.has(&call) && lines.next(&call, none).is_none());

    // Both ended, in two steps: both are told.
    lines.add(&call, camera);
    lines.add(&call, share);
    assert!(lines.has(&call) && !lines.has(&other));
    assert!(lines.next(&other, none).is_none(), "another call's");
    let told = [lines.next(&call, none), lines.next(&call, none)];
    assert!(matches!(
        told,
        [Some(Reoffer::Share(false)), Some(Reoffer::Camera(false))]
    ));
    assert!(!lines.has(&call) && lines.next(&call, none).is_none());

    // Shared again since: only the camera's end is still true.
    lines.add(&call, camera);
    lines.add(&call, share);
    assert!(matches!(
        lines.next(&call, share),
        Some(Reoffer::Camera(false))
    ));
    assert!(!lines.has(&call));
    // The camera on again since: nothing to tell.
    lines.add(&call, camera);
    assert!(lines.next(&call, camera).is_none() && !lines.has(&call));

    // Another call's lock: the first one's are over.
    lines.add(&call, camera);
    lines.add(&other, share);
    assert!(!lines.has(&call) && lines.has(&other));
}

/// The lock is counted as the window hears of it, before any later press
/// there; the mute goes out whatever the window shows, and every earlier
/// turn is over.
#[test]
fn a_lock_is_the_newest_turn_of_all_three() {
    let machine = of("\npub fn machine_lock_changed(");
    assert!(machine.contains("if !locked || !LOCK_MEDIA_OFF.load("));
    assert!(machine.contains("CALL.queue(|this| this.lock_media_off());"));
    let lock = click("    pub(super) fn lock_media_off(");
    in_order(
        lock,
        &[
            "LOCKS.lock();",
            "media_off_by_lock();",
            "if lock_media::has_our_media(&self.call_state().to_string()) {",
            "CAMERA_TURNS.fetch_add(1, Ordering::SeqCst);",
            "LAST_CAMERA_TURN.asked(false, call_generation());",
            "SHARE_TURNS.fetch_add(1, Ordering::SeqCst);",
            "self.mute_mic();",
            "runtime().spawn(media_off_at_lock());",
        ],
    );
    for shown in ["call_muted(", "call_camera_on(", "call_sharing("] {
        assert!(!lock.contains(shown), "goes by the window: {shown}");
    }
}

/// With the slot's lock: counted again (a task may have had the slot
/// between), then everything of ours ends, then the window hears it, all
/// before the slot is let go; the call is told after.
#[test]
fn a_lock_ends_our_media_under_the_slots_lock() {
    let off = of("\nasync fn media_off_at_lock(");
    in_order(
        off,
        &[
            "let mut guard = call_slot().lock().await;",
            "LOCKS.lock();",
            "end_media_at_lock(&mut guard)",
            "qt.queue(move |mut this| {",
            "if call_generation() == generation {",
            "set_call_camera_pending(false);",
            "show_call_camera(false);",
            "set_call_sharing(false);",
            "    };\n",
            "describe_media(describe).await",
            "tell_idle_line(queue).await",
        ],
    );
    let end = of("\nfn end_media_at_lock(");
    in_order(
        end,
        &[
            "held.mute();",
            "slot.moved_from.as_mut()",
            "call.stop_share();",
            "end_share_now(slot, None)",
            "call.set_camera(false)",
            "if !camera && !share {",
            "if call.describes_media() {",
            "describe_call(&call)",
            "if !call.can_reoffer() {",
            ".add(&queue, lock_media::Lines { camera, share });",
        ],
    );
    assert!(!end.contains(".await"));
    in_order(
        of("\nasync fn tell_idle_line("),
        &[
            "media_op_for(queue.clone(),",
            "std::mem::take(&mut slot.idle_lines)",
            ".filter(|c| !c.reoffer_pending())",
            "lines.next(queue, now)?",
            "slot.idle_lines = lines;",
            "Some(Err(e)) =>",
            "_ => return,",
        ],
    );
}

/// Calls without media: nothing of ours runs, so nobody is told.
#[test]
fn a_lock_with_nothing_on_tells_nobody() {
    assert!(end_media_at_lock(&mut CallSlot::default()).is_none());
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    assert!(end_media_at_lock(&mut slot).is_none());
    assert!(!slot.idle_lines.has(&queue));
}

/// Every way a camera of ours starts looks at the locks since it was asked
/// for, with the slot's lock held: a press, and its re-offer's answer.
#[test]
fn a_camera_asked_for_before_a_lock_does_not_start() {
    let asked = "asked: LOCKS.asked(),";
    let toggle = click("    pub fn toggle_camera(");
    in_order(
        toggle,
        &[
            asked,
            "runtime().spawn(async move {",
            "let mut guard = call_slot().lock().await;",
            "if on && !LOCKS.may_start(start.asked) {",
            "gone(&qt);",
            "return;",
            "match camera_click(",
            "c.set_camera(on, device)",
            ".filter(|_| !on || LOCKS.may_start(start.asked))?;",
            "Reoffer::Camera(on)",
            "slot.camera_starts.offered(queue, start);",
        ],
    );
    let reply = body(
        include_str!("backend_calling.rs"),
        "pub(crate) async fn reoffer_reply(",
        "\n}\n",
    );
    in_order(
        reply,
        &[
            "slot.camera_starts.answered(&queue)",
            "Ok(ReofferStep::StartCamera) if held => {",
            "Ok(ReofferStep::StartCamera) if !LOCKS.may_start(start.asked) => {",
            "Ok((Some(false), None))",
            "Ok(ReofferStep::StartCamera) if blocked => {",
            "Ok(ReofferStep::StartCamera) => {",
            "c.set_camera(true, device)",
            "let camera_gone =",
        ],
    );
    // A video call placed or taken, and a group's.
    for (start, camera) in [
        ("    pub(super) fn place_and_show(", "call.set_camera(true"),
        ("    pub(super) fn answer_rung(", "active.set_camera(true"),
        (
            "    pub(super) fn start_group_call_as(",
            ".toggle_camera();",
        ),
    ] {
        let way = click(start);
        let camera = way.find(camera).unwrap_or_else(|| panic!("{start}"));
        let looked = way.find("&& LOCKS.may_start(asked)");
        assert!(looked.is_some_and(|at| at < camera), "{start}");
    }
    for start in [
        "    pub(super) fn place_and_show(",
        "    pub(super) fn start_group_call_as(",
    ] {
        let press = ["let asked = LOCKS.asked();", "runtime().spawn("];
        in_order(click(start), &press);
    }
}

/// So with a share: a meeting's in the lock that starts it, a 1:1 call's in
/// the lock that offers it. (One whose answer is out is let go at the lock,
/// as at a hold.)
#[test]
fn a_share_asked_for_before_a_lock_does_not_start() {
    in_order(
        of("\nasync fn offer_capture("),
        &[
            "let mut guard = call_slot().lock().await;",
            "ensure!(LOCKS.may_start(asked)",
            "call.start_share(",
            "media_op(",
            "LOCKS.may_start(asked)",
            "Reoffer::Share(true)",
        ],
    );
    for (start, offer) in [
        (
            "    pub fn start_content_camera(",
            "offer_camera_content(camera, expected, asked)",
        ),
        (
            "    pub(super) fn share_kind(",
            "offer_screen(kind, expected, asked)",
        ),
    ] {
        in_order(
            click(start),
            &["let asked = LOCKS.asked();", "runtime().spawn(", offer],
        );
    }
}

/// A waiting call accepted whose first call's hold was still out at the
/// lock is answered muted and without your camera, a group's too.
#[test]
fn a_call_accepted_before_a_lock_starts_muted() {
    let accept = body(
        include_str!("call_waiting.rs"),
        "    pub fn accept_waiting_call(",
        "\n    }\n",
    );
    in_order(
        accept,
        &[
            "let asked = LOCKS.asked();",
            "runtime().spawn(async move {",
            "answer_rung(with_video, asked);",
        ],
    );
    in_order(
        click("    pub(super) fn answer_rung("),
        &[
            "let locked = !LOCKS.may_start(asked);",
            "self.as_mut().start_group_call(",
            "if locked {",
            "self.mute_mic();",
            "REPLACEMENT_START_MUTED.load(Ordering::SeqCst) || locked;",
            "begin_mute(start_muted)",
            "|| locked;",
            "answer_unless_left(call, with_video, !muted, &mut left)",
        ],
    );
}

/// A Yes to the recording's question, put before the lock, only agrees; a
/// join on its way turns neither on, and the lobby's screen shows that.
#[test]
fn a_question_or_a_join_from_before_a_lock_turns_nothing_on() {
    in_order(
        click("    pub(super) fn ask_recording_consent("),
        &["consent_lock = LOCKS.asked();", "recording_consent_asked("],
    );
    in_order(
        click("    pub fn recording_consent("),
        &[
            "if !agree {",
            "if !LOCKS.may_start(this.rust().consent_lock) {",
            "return;",
            "match action.as_str() {",
        ],
    );
    in_order(
        click("    pub(super) fn join_meeting_picked("),
        &[
            "let mic_on = mic_on && !JOIN_MUTED.load(Ordering::SeqCst);",
            "self.wait_for_preheat(join_url, title, mic_on, with_audio, join);",
            "joins_muted(mic_on,",
        ],
    );
    let main = include_str!("../qml/Main.qml");
    assert!(main.contains("function onMediaOffByLock() { window.mediaOffByLock() }"));
    in_order(
        body(main, "    function mediaOffByLock() {", "\n    }\n"),
        &[
            "window.cameraOnJoin = false",
            "if (!p) return",
            "p.cameraOn = false",
            "if (!(p.lobby || p.connecting)) return",
            "window.muteOnJoin = true",
            "p.micOn = false",
        ],
    );
}

/// A camera preview (the pre-join's, Settings', the video flyout's) ends at
/// the lock too, and none starts by itself behind it: only with the setting
/// on, and until the screen is unlocked.
#[test]
fn a_camera_preview_ends_at_a_lock_and_none_starts_behind_it() {
    use std::sync::atomic::Ordering::SeqCst;
    let setting = LOCK_MEDIA_OFF.swap(false, SeqCst);
    assert!(!lock_keeps_camera_off());
    machine_lock_changed(true);
    assert!(!lock_keeps_camera_off(), "the setting is off");
    LOCK_MEDIA_OFF.store(true, SeqCst);
    assert!(lock_keeps_camera_off(), "locked");
    machine_lock_changed(false);
    assert!(!lock_keeps_camera_off(), "unlocked");
    LOCK_MEDIA_OFF.store(setting, SeqCst);

    in_order(
        click("    pub(super) fn lock_media_off("),
        &[
            "LOCKS.lock();",
            "self.as_mut().set_camera_preview(false);",
            "media_off_by_lock();",
        ],
    );
    // What starts one by itself asks first; what shows one hears of its end.
    let prejoin = include_str!("../qml/PreJoin.qml");
    let opens = body(prejoin, "    function applyCachedState() {", "\n    }\n");
    assert!(opens.contains("cameraOn = !companion && !win.calls.cameraOffByLock() && "));
    let settings = include_str!("../qml/SettingsView.qml");
    assert!(settings.contains("!be.cameraPreviewRunning() && !be.cameraOffByLock())\n"));
    for shows in [
        include_str!("../qml/VideoFlyout.qml"),
        include_str!("../qml/VideoEffectsPane.qml"),
    ] {
        assert!(shows.contains("function onMediaOffByLock() { root.previewing = false }"));
    }
}

/// What a re-offer's answer shows is queued with the slot still held, so
/// the lock's own comes after it; and the answer lets the next idle line
/// be told.
#[test]
fn an_answer_shows_before_the_lock_that_ends_it() {
    let reply = body(
        include_str!("backend_calling.rs"),
        "pub(crate) async fn reoffer_reply(",
        "\n}\n",
    );
    in_order(
        reply,
        &[
            "let answered_queue = queue.clone();",
            "this.as_mut().show_call_camera(c);",
            "this.as_mut().show_call_sharing(s);",
            "    drop(guard);\n",
            "c.acknowledge_answer_request(&auth, &link)",
            "tell_idle_line(answered_queue)",
        ],
    );
    let shown = reply.find("this.as_mut().show_call_camera(c);").unwrap();
    // (An answer that isn't ours lets it go at once.)
    assert!(!reply[..shown].contains("drop(guard);"));
}

/// Kept with the video until the call answers: when it was turned on.
#[test]
fn a_waiting_camera_knows_when_it_was_asked_for() {
    let (mut starts, call) = (camera_switch::WaitingStarts::default(), OpQueue::default());
    let locks = Locks::new();
    locks.lock();
    let start = Start {
        avatar: true,
        asked: locks.asked(),
        ..Default::default()
    };
    starts.offered(&call, start);
    locks.lock();
    let answered = starts.answered(&call).expect("it waited");
    assert_eq!(answered, start);
    assert!(!locks.may_start(answered.asked));
}
