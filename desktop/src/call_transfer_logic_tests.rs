// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a transfer asked of us does (call_transfer_logic.rs): its call is
//! placed only for the call shown, and becomes ours only while you're in
//! that call or the other side ended it.

use super::*;
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use tokio::sync::oneshot::Receiver;

/// The placed test call's tag, an answered one's, and another call's.
const PLACED: &str = "1234";
const ANSWERED: &str = "a1b2c3d4e5f6";
const OTHER: &str = "0f0f0f0f0f0f";
const LINK: Option<&str> = Some("https://cc.example/transferCompletion/1");

/// The transfer being taken, the starting call's mute and the placing
/// call's cancel are the process's: the tests on them one at a time.
fn alone() -> [std::sync::MutexGuard<'static, ()>; 2] {
    [&join_audio_tests::SHARED, &CANCEL_PLACING_TESTS]
        .map(|one| one.lock().unwrap_or_else(|e| e.into_inner()))
}

fn answered(tag: Option<&str>) -> CallSlot {
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    CallSlot {
        active: Some(call.tagged_for_tests(tag)),
        ..Default::default()
    }
}

fn placed() -> CallSlot {
    CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    }
}

fn refused(slot: &CallSlot, tag: Option<&str>) -> bool {
    let refused = matches!(asked(slot, tag, LINK, || false), Asked::Refused);
    refused && taking().is_none()
}

fn places(slot: &CallSlot, tag: Option<&str>) -> (Placing, Receiver<()>) {
    match asked(slot, tag, LINK, || false) {
        Asked::Places(placing, cancelled) => (placing, cancelled),
        _ => panic!("the call shown's own transfer isn't taken"),
    }
}

fn is_muted(placing: &Placing) -> bool {
    placing.mute.load(Ordering::SeqCst)
}

#[test]
fn a_transfer_is_placed_only_for_the_call_shown() {
    let _alone = alone();
    for tag in [Some(ANSWERED), None] {
        assert!(
            refused(&CallSlot::default(), tag),
            "placed with no call there ({tag:?})"
        );
    }
    // Made one at a time: a slot has tens of KB, and a test thread's stack
    // is small for several of them in a debug build.
    let taken: fn() -> CallSlot = || answered(Some(ANSWERED));
    let made: fn() -> CallSlot = placed;
    let untagged: fn() -> CallSlot = || answered(None);
    for slot in [taken, made] {
        let slot = slot();
        assert!(refused(&slot, Some(OTHER)), "placed for another call");
        assert!(refused(&slot, None), "placed for an untagged event");
    }
    assert!(
        refused(&untagged(), Some(OTHER)),
        "a tagged event, the call shown has no tag"
    );
    for (slot, tag) in [
        (taken, Some(ANSWERED)),
        (made, Some(PLACED)),
        (untagged, None),
    ] {
        let slot = slot();
        let (placing, mut cancelled) = places(&slot, tag);
        assert!(!placing.is_off() && !is_muted(&placing));
        assert!(cancelled.try_recv().is_err());
        assert_eq!(hand_over(&slot, &placing), HandOver::Takes);
        assert!(!is_muted(&placing), "muted for nothing");
    }
    assert!(taking().is_none(), "the last one is still being taken");
}

#[test]
fn no_call_is_placed_while_leave_is_on_its_way() {
    let _alone = alone();
    let slot = answered(Some(ANSWERED));
    let does = asked(&slot, Some(ANSWERED), LINK, || true);
    assert!(
        matches!(does, Asked::Refused),
        "placed for a call being hung up"
    );
    assert!(taking().is_none());
}

#[test]
fn one_transfer_is_taken_at_a_time_and_once() {
    let _alone = alone();
    let slot = answered(Some(ANSWERED));
    let ask = |link| asked(&slot, Some(ANSWERED), link, || false);
    let (placing, _cancelled) = places(&slot, Some(ANSWERED));
    assert!(
        matches!(ask(LINK), Asked::Again),
        "its call is placed twice"
    );
    let another = Some("https://cc.example/transferCompletion/2");
    for link in [another, None] {
        assert!(matches!(ask(link), Asked::Refused), "two calls are placed");
    }
    assert!(!placing.is_off());
    drop(placing);
    assert!(matches!(ask(another), Asked::Places(..)));
}

/// You hang up while the new call rings: it's withdrawn. Answered in that
/// very moment, it's hung up, with nothing of the microphone sent.
#[test]
fn hanging_up_withdraws_the_call_being_placed() {
    let _alone = alone();
    for in_slot in [true, false] {
        let mut slot = answered(Some(ANSWERED));
        let (placing, mut cancelled) = places(&slot, Some(ANSWERED));
        call_off();
        assert!(cancelled.try_recv().is_ok(), "the target's phone rings on");
        assert!(is_muted(&placing), "its microphone is on");
        assert!(placing.is_off());
        // The call left is still in the slot, or out of it.
        if !in_slot {
            slot.active = None;
        }
        assert_eq!(hand_over(&slot, &placing), HandOver::Drops);
        assert!(is_muted(&placing));
    }
}

/// Another call is on by the time it's answered, rings or is being placed:
/// the new call never takes its place.
#[test]
fn a_call_taken_meanwhile_keeps_its_place() {
    let _alone = alone();
    let mut slot = answered(Some(ANSWERED));
    let (placing, _cancelled) = places(&slot, Some(ANSWERED));
    slot.active = None;
    slot.outgoing = Some(test_call::call());
    assert_eq!(hand_over(&slot, &placing), HandOver::Drops, "it took over");
    assert!(is_muted(&placing));
    drop(placing);

    let mut slot = answered(Some(ANSWERED));
    let (placing, _cancelled) = places(&slot, Some(ANSWERED));
    slot.active = None;
    let (cancel, _mine) = tokio::sync::oneshot::channel();
    let id = set_cancel_placing(cancel);
    let does = hand_over(&slot, &placing);
    clear_cancel_placing(id);
    assert_eq!(does, HandOver::Drops, "over a call you're placing");
}

/// The other side ends the old call while the new one rings, without
/// waiting for us: the new call isn't lost. Its window closed with the old
/// one, so it's muted from its first frame.
#[test]
fn a_call_whose_transferor_has_gone_goes_on_muted() {
    let _alone = alone();
    let mut slot = answered(Some(ANSWERED));
    let (placing, mut cancelled) = places(&slot, Some(ANSWERED));
    // (Another call's end is none of its business.)
    shown_call_ends(&placed());
    assert!(!is_muted(&placing));
    shown_call_ends(&slot);
    assert!(is_muted(&placing), "a microphone without a window");
    slot.active = None;
    assert!(cancelled.try_recv().is_err(), "the call is lost");
    assert_eq!(hand_over(&slot, &placing), HandOver::GoesOn);
    assert!(slot.transfer_hand_over(&placing.mute), "it's unmuted");
    drop(placing);

    // Gone some other way: muted at the latest as it's stored.
    let mut slot = placed();
    let (placing, _cancelled) = places(&slot, Some(PLACED));
    slot.outgoing = None;
    assert_eq!(hand_over(&slot, &placing), HandOver::GoesOn);
    assert!(is_muted(&placing), "it goes on with its microphone on");
}

/// Handed over, its mute is the call's own; Leave from here on ends it as
/// any call, and the window isn't shown for it any more.
#[test]
fn leaving_after_the_hand_over_only_keeps_the_window_closed() {
    let _alone = alone();
    let slot = answered(Some(ANSWERED));
    let (placing, _cancelled) = places(&slot, Some(ANSWERED));
    assert_eq!(hand_over(&slot, &placing), HandOver::Takes);
    shown_call_ends(&slot);
    call_off();
    assert!(!is_muted(&placing));
    assert!(placing.is_off(), "a window for a call that was left");
}

/// The parts that need the window, in the order they're written.
#[test]
fn the_window_goes_with_the_transferred_call() {
    let body = |source: &'static str, from: &str, to: &str| {
        let at = source.find(from).unwrap_or_else(|| panic!("{from}"));
        &source[at..at + source[at..].find(to).unwrap()]
    };
    let in_order = |body: &str, steps: &[&str]| {
        let mut from = 0;
        for step in steps {
            let at = body[from..].find(step);
            from += at.unwrap_or_else(|| panic!("missing, or too early: {step}")) + step.len();
        }
    };
    let calling = include_str!("backend_calling.rs");
    in_order(
        body(calling, "async fn take_transfer(", "\n}\n"),
        &[
            "if placing.is_off() {",
            "place_transfer_call(",
            "let mut slot = call_slot().lock().await;",
            "call_transfer::hand_over(&slot, &placing);",
            "if does == call_transfer::HandOver::Drops {",
            "call.set_muted(true);",
            "leave_dropped(",
            "return;",
            "slot.outgoing = Some(call);",
            "if placing.is_off() {",
            "return;",
            "show_transferred_alone(has);",
            "show_started_mute(&qt, muted);",
            "drop(slot);",
        ],
    );
    let window = body(calling, "fn show_transferred_alone(", "\n    }\n");
    assert!(window.contains(r#"set_call_state(QString::from("connected"));"#));
    // Leave and End meeting call it off before anything else of them; so
    // does taking another call.
    for start in [
        "    pub fn hang_up(mut self",
        "    pub fn end_meeting(mut self",
    ] {
        in_order(
            body(calling, start, "\n    }\n"),
            &[
                "Leaving::begins();",
                "call_transfer::call_off();",
                "end_call_ui();",
            ],
        );
    }
    in_order(
        body(include_str!("call_waiting.rs"), "\nfn hold_shown(", "\n}\n"),
        &["call_transfer::call_off();", "set_held(true);"],
    );
    // The other side's end closes the window before the slot is let go.
    in_order(
        body(
            include_str!("backend.rs"),
            "        call_transfer::shown_call_ends(&slot);",
            "\n    }\n    fn keys(",
        ),
        &[
            "slot.active.take()",
            "\"call ended by the other side\"",
            "call_waiting::end_window(qt, &slot);",
            "\n        drop(slot);\n        return;",
        ],
    );
}
