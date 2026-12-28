// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a transferred call that replaces one of ours does
//! (call_replacement_logic.rs): answered by itself only for the call shown,
//! else it rings.

use super::*;
use serde_json::json;
use teams_cli::calling::incoming::replacement_invitation;
use teams_cli::calling::outgoing::test_call;

/// The placed test call's tag, an answered one's, and another call's.
const PLACED: &str = "1234";
const ANSWERED: &str = "a1b2c3d4e5f6";
const OTHER: &str = "0f0f0f0f0f0f";

/// The transferred call `id`, as the event brings it.
fn transferred(id: &str) -> IncomingCall {
    let event = json!({
        "callAgentPath": "call/replacement/",
        "body": {
            "callInvitation": { "callModalities": ["Audio"], "links": { "acceptance": "https://x" } },
            "participants": { "from": { "id": "8:orgid:carol", "displayName": "Carol" } },
            "debugContent": { "callId": id },
        },
    });
    replacement_invitation(&event.to_string()).expect("a replacement's invitation")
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

fn rings(does: &Replacement) -> bool {
    matches!(does, Replacement::Rings)
}

/// An event of a call: its end, naming the call `id`.
fn end(id: Option<&str>) -> String {
    json!({
        "callAgentPath": "conversation/conversationEnd/",
        "body": { "code": 0, "debugContent": { "callId": id } },
    })
    .to_string()
}

/// Nothing of the call shown was touched: it goes on, and no answer is
/// prepared.
fn untouched(slot: &CallSlot) -> bool {
    slot.ringing.is_none()
        && slot.replacement_muted.is_none()
        && slot.replaced_peer.is_none()
        && slot.left_calls.is_empty()
}

#[test]
fn the_replacement_of_a_call_that_is_over_rings() {
    let mut slot = CallSlot::default();
    for tag in [Some(ANSWERED), None] {
        let does = replacement(&mut slot, &transferred("n1"), tag, false);
        assert!(rings(&does), "answered with no call there ({tag:?})");
        assert!(untouched(&slot));
    }
    // One we left keeps its tag here: still a ring, never an answer.
    assert_eq!(slot.left_tags, [ANSWERED]);
    let does = replacement(&mut slot, &transferred("n1"), Some(ANSWERED), false);
    assert!(rings(&does), "answered for a call we left");
}

#[test]
fn the_replacement_of_a_call_being_hung_up_rings() {
    for (mut slot, tag) in [(answered(Some(ANSWERED)), ANSWERED), (placed(), PLACED)] {
        let does = replacement(&mut slot, &transferred("n1"), Some(tag), true);
        assert!(rings(&does), "answered while Leave was on its way");
        // The hang-up still finds its call.
        assert!(slot.active.is_some() || slot.outgoing.is_some());
        assert!(untouched(&slot));
    }
}

#[test]
fn another_call_shown_goes_on_and_the_new_one_waits() {
    for mut slot in [answered(Some(ANSWERED)), placed()] {
        let does = replacement(&mut slot, &transferred("n1"), Some(OTHER), false);
        assert!(rings(&does), "it took another call's place");
        assert!(slot.active.is_some() || slot.outgoing.is_some());
        assert!(untouched(&slot));
        // So it rings over that call (`ring_incoming`: call waiting).
        assert!(slot.busy());
    }
}

#[test]
fn a_replacement_without_a_tag_counts_only_for_a_call_without_one() {
    // An event without a tag, a call with one: not known to be its own.
    for mut slot in [answered(Some(ANSWERED)), placed()] {
        let does = replacement(&mut slot, &transferred("n1"), None, false);
        assert!(rings(&does), "an untagged event replaced a tagged call");
        assert!(untouched(&slot));
    }
    // An event with a tag, a call without: another call's.
    let mut slot = answered(None);
    let does = replacement(&mut slot, &transferred("n1"), Some(OTHER), false);
    assert!(rings(&does), "a tagged event replaced an untagged call");
    assert!(untouched(&slot));
    // Neither has one: the call shown's.
    let does = replacement(&mut slot, &transferred("n1"), None, false);
    assert!(!rings(&does), "an untagged call's own replacement rings");
    assert!(slot.active.is_none());
}

#[test]
fn the_call_shown_is_replaced_and_the_new_one_answered() {
    let mut slot = answered(Some(ANSWERED));
    slot.superseded_untagged = true;
    let does = replacement(&mut slot, &transferred("n1"), Some(ANSWERED), false);
    let Replacement::Answers {
        replaced,
        start_muted,
    } = does
    else {
        panic!("the call shown's replacement isn't answered");
    };
    // The old call is handed over to be left; its end isn't ours, the new
    // call's is.
    assert!(replaced.active.is_some() && replaced.outgoing.is_none());
    assert!(slot.active.is_none() && slot.replaced_peer.is_some());
    assert!(!slot.superseded_untagged);
    // Not muted there: not muted here.
    assert!(!start_muted && slot.replacement_muted.is_none());

    let mut slot = placed();
    let does = replacement(&mut slot, &transferred("n2"), Some(PLACED), false);
    let Replacement::Answers { replaced, .. } = does else {
        panic!("the placed call shown's replacement isn't answered");
    };
    assert!(replaced.outgoing.is_some() && slot.outgoing.is_none());
    assert_eq!(slot.left_tags, [PLACED]);
}

/// The replaced call's late end (sent by us as we leave it, with no call
/// id) isn't the new call's, which rings on or is answered. An end that
/// names the new call is, whatever callback it comes on.
#[test]
fn the_late_end_of_the_replaced_call_isnt_the_new_ones() {
    // Made one at a time: a slot has tens of KB, and all of them at once
    // don't fit a test thread's stack in a debug build.
    let taken: fn() -> CallSlot = || answered(Some(ANSWERED));
    let made: fn() -> CallSlot = placed;
    let none: fn() -> CallSlot = CallSlot::default;
    let ringing = |slot: &mut CallSlot, tag: &str, leaving: bool| {
        let does = replacement(slot, &transferred("n1"), Some(tag), leaving);
        // Being hung up, it's out of the slot by the time the new one rings.
        slot.active = None;
        slot.outgoing = None;
        slot.ringing = Some(transferred("n1"));
        rings(&does)
    };
    for (slot, tag, leaving, what) in [
        (taken, ANSWERED, true, "hung up"),
        (made, PLACED, true, "a placed one, hung up"),
        (none, ANSWERED, false, "gone"),
        (taken, ANSWERED, false, "replaced"),
        (made, PLACED, false, "a placed one, replaced"),
    ] {
        let mut slot = slot();
        let rang = ringing(&mut slot, tag, leaving);
        assert_eq!(rang, leaving || what == "gone", "{what}");
        let left = |slot: &CallSlot, id| is_left_event(slot, Some(tag), &end(id));
        assert!(left(&slot, None), "its end stops the new call: {what}");
        assert!(left(&slot, Some("c1")), "{what}");
        assert!(
            !left(&slot, Some("n1")),
            "it rings on when it's over: {what}"
        );
        // Its answer out, or waiting over another call: the same.
        slot.ringing = None;
        assert!(left(&slot, Some("n1")), "{what}");
        slot.answering = Some("n1".into());
        assert!(!left(&slot, Some("n1")), "{what}");
        slot.answering = None;
        slot.waiting = Some(transferred("n1"));
        assert!(!left(&slot, Some("n1")), "{what}");
    }
    // Another call shown goes on: its own events stay its own.
    for (slot, own) in [(taken, ANSWERED), (made, PLACED)] {
        let mut slot = slot();
        replacement(&mut slot, &transferred("n1"), Some(OTHER), false);
        assert!(!is_left_event(&slot, Some(own), &end(None)));
        assert!(is_left_event(&slot, Some(OTHER), &end(None)));
    }
    // The tag the new call would answer with is never left behind.
    let call = transferred("n1");
    let own = call.callback_tag().expect("a call with an id has a tag");
    let mut slot = CallSlot::default();
    replacement(&mut slot, &call, Some(&own), false);
    assert!(
        slot.left_tags.is_empty(),
        "the new call's own events are lost"
    );
}

#[test]
fn a_replacement_delivered_again_does_nothing() {
    let again = |slot: &mut CallSlot, id: &str, tag: &str| {
        matches!(
            replacement(slot, &transferred(id), Some(tag), false),
            Replacement::Again
        )
    };
    // Answered, then delivered again: as its answer is out, and with the
    // new call on.
    let mut slot = answered(Some(ANSWERED));
    assert!(!again(&mut slot, "n1", ANSWERED));
    assert!(again(&mut slot, "n1", ANSWERED), "answered twice");
    slot.active = answered(Some(OTHER)).active;
    assert!(again(&mut slot, "n1", ANSWERED), "it rang over itself");
    assert!(slot.active.is_some());
    // Rung, and rung out or declined since.
    slot.ringing = Some(transferred("n2"));
    note_rung(&mut slot, Some("n2".into()));
    slot.ringing = None;
    assert!(again(&mut slot, "n2", PLACED), "it rang twice");
    // Waiting over a call counts as rung; one that couldn't ring doesn't.
    slot.waiting = Some(transferred("n3"));
    note_rung(&mut slot, Some("n3".into()));
    note_rung(&mut slot, Some("n4".into()));
    assert!(again(&mut slot, "n3", PLACED));
    assert!(
        !again(&mut slot, "n4", PLACED),
        "one that never rang is lost"
    );
    // Only the newest few are kept.
    for i in 0..UNANSWERED_WHILE_BUSY + 3 {
        slot.note_replacement(Some(format!("m{i}")));
    }
    assert_eq!(slot.replacements_seen.len(), UNANSWERED_WHILE_BUSY);
    assert!(!slot.replacements_seen.contains(&"n1".to_string()));
}

/// Leave pressed between the event and the window's turn: only that very
/// call is taken back, to ring, and no later answer starts muted for it.
#[test]
fn one_hung_up_before_its_answer_is_taken_back_to_ring() {
    let call = transferred("n1");
    let key = call_waiting::waiting_key(&call);
    let mut slot = CallSlot {
        ringing: Some(transferred("n2")),
        ..Default::default()
    };
    assert!(take_unanswered(&mut slot, &key).is_none());
    assert!(slot.ringing.is_some(), "another call's ringing was taken");
    slot.ringing = Some(call);
    slot.replacement_muted = Some(key.clone());
    let back = take_unanswered(&mut slot, &key).expect("the call to ring");
    assert_eq!(back.call_id().as_deref(), Some("n1"));
    assert!(slot.ringing.is_none() && slot.replacement_muted.is_none());
}

/// Leave is on its way from its press until its call has left the slot.
#[test]
fn leaving_lasts_until_the_call_is_out_of_the_slot() {
    assert!(!Leaving::any());
    let (one, two) = (Leaving::begins(), Leaving::begins());
    drop(one);
    assert!(Leaving::any(), "the second hang-up is forgotten");
    drop(two);
    assert!(!Leaving::any());
    let body = |source: &'static str, from: &str, to: &str| {
        let at = source.find(from).unwrap_or_else(|| panic!("{from}"));
        &source[at..at + source[at..].find(to).unwrap()]
    };
    let in_order = |body: &str, steps: &[&str]| {
        let mut from = 0;
        for step in steps {
            let at = body[from..].find(step);
            from += at.unwrap_or_else(|| panic!("missing, or too early: {step}"));
        }
    };
    let calling = include_str!("backend_calling.rs");
    for (start, taken) in [
        ("    pub fn hang_up(mut self", "slot.active.take()"),
        ("    pub fn end_meeting(mut self", "take_ended_meeting("),
    ] {
        in_order(
            body(calling, start, "\n    }\n"),
            &[
                "Leaving::begins();",
                "end_call_ui();",
                "call_slot().lock().await;",
                taken,
                "drop(leaving);",
                "drop(slot);",
            ],
        );
    }
    // The replacement of a call we left isn't dropped with its events.
    let backend = include_str!("backend.rs");
    let left = backend.find("call_replacement::is_left_event(").unwrap();
    assert!(
        backend[..left].ends_with("    if replacement.is_none()\n        && "),
        "a call we left: its replacement is dropped, no ring"
    );
    // The event reads the generation before it looks for a hang-up, and
    // answers in the window only while it's the same.
    let event = body(
        backend,
        "    if let Some(call) = replacement {",
        "\n    }\n",
    );
    in_order(
        event,
        &[
            "call_slot().lock().await;",
            "let generation = call_generation();",
            "let leaving = Leaving::any();",
            "Leaving::over().await;",
            "ring_incoming(qt, call).await;",
            "if call_generation() != generation {",
            "ring_unanswered(",
            "return;",
            "accept_call(false);",
        ],
    );
}
