// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call that goes over to another one, another leg or someone else
//! (call_handover_logic.rs, TASK-0943.06), on calls with no media over the
//! engine's local test server.

use super::*;
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;

/// An answered call, with the caller "8:orgid:abc".
fn answered() -> ActiveCall {
    ActiveCall::answered_for_tests(json!({}))
}

/// The invitation of a `call/replacement/` event.
fn replacement(id: &str, who: &str, name: &str) -> IncomingCall {
    let event = json!({
        "callAgentPath": "call/replacement/",
        "body": {
            "callNotification": {
                "from": { "id": who, "displayName": name },
                "links": { "attach": "https://x" },
            },
            "debugContent": { "callId": id },
        },
    });
    teams_cli::calling::incoming::replacement_invitation(&event.to_string())
        .expect("a replacement invitation")
}

/// on_call_event's replacement, without its effects: what it leaves and
/// what the window shows.
fn replace(slot: &mut CallSlot, call: IncomingCall) -> (Dropped, Ringing) {
    let replaced = take_replaced(slot);
    carry_over(slot, &replaced, &call);
    (replaced, ring_replacement(slot, call))
}

fn ringing_id(slot: &CallSlot) -> Option<String> {
    slot.ringing.as_ref().and_then(|c| c.call_id())
}

#[test]
fn a_replacement_takes_the_answered_calls_place() {
    let _server = MockServer::start();
    let mut slot = CallSlot {
        active: Some(answered()),
        // (An earlier transfer's note: this call's end is ours.)
        superseded_untagged: true,
        ..Default::default()
    };
    let (left, shown) = replace(&mut slot, replacement("r-1", "8:orgid:bob", "Bob"));
    // The old call is out of the slot, to be hung up, its share over.
    assert!(replaces_a_call(&left));
    assert!(left.active.is_some() && left.outgoing.is_none());
    assert!(slot.active.is_none());
    // Its ends, which name its person, aren't the new call's.
    assert_eq!(slot.replaced_peer.as_deref(), Some("8:orgid:abc"));
    assert!(!slot.superseded_untagged, "the new call's end is ours");
    // The new one rings in its place.
    assert_eq!(ringing_id(&slot).as_deref(), Some("r-1"));
    assert_eq!(
        shown,
        Ringing {
            start_muted: false,
            peer: "Bob".into(),
            peer_id: "8:orgid:bob".into(),
        }
    );
}

/// The new call starts as muted as the one it replaces, the answered call
/// before a placed one, and the mute is for that very invitation. (By the
/// calls' own answers: one without media has no mic to be shut.)
#[test]
fn a_replacement_starts_as_muted_as_the_call_it_replaces() {
    for (active, outgoing, muted) in [
        (Some(true), None, true),
        (Some(false), None, false),
        (None, Some(true), true),
        (None, Some(false), false),
        (Some(false), Some(true), false),
    ] {
        let mut slot = CallSlot::default();
        let call = replacement("r-1", "8:orgid:bob", "Bob");
        carry_mute(&mut slot, active, outgoing, &call);
        let key = (Some("r-1".to_string()), Some("8:orgid:bob".to_string()));
        assert_eq!(slot.replacement_muted, muted.then_some(key));
        let shown = ring_replacement(&mut slot, call);
        assert_eq!(shown.start_muted, muted, "{active:?} {outgoing:?}");
    }
}

/// The replaced call's end is told by its id as well as by its person; a
/// call without either (an old invitation) forgets the last one's person.
#[test]
fn the_replaced_calls_id_and_person_are_kept_apart() {
    let mut slot = CallSlot::default();
    note_replaced(&mut slot, Some("8:orgid:ann".into()), Some("call-1".into()));
    assert_eq!(slot.replaced_peer.as_deref(), Some("8:orgid:ann"));
    assert_eq!(slot.left_calls, ["call-1"]);
    note_replaced(&mut slot, None, None);
    assert_eq!(slot.replaced_peer, None);
    assert_eq!(slot.left_calls, ["call-1"], "a call left stays left");
}

/// A placed call is replaced too: its events are told by its tag, so no
/// person is noted.
#[test]
fn a_replaced_placed_calls_events_are_left_behind_by_its_tag() {
    let _server = MockServer::start();
    let mut slot = CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    };
    let (left, shown) = replace(&mut slot, replacement("r-1", "8:orgid:bob", "Bob"));
    assert!(replaces_a_call(&left));
    assert!(left.outgoing.is_some() && slot.outgoing.is_none());
    assert!(slot.is_left_call_event(Some("1234")));
    assert_eq!(slot.replaced_peer, None);
    assert!(!shown.start_muted);
}

/// The call ended while its replacement was on its way: nothing to leave
/// or to stop sharing in, no mute to carry; the replacement rings all the
/// same.
#[test]
fn a_replacement_for_a_call_that_ended_meanwhile_still_rings() {
    let mut slot = CallSlot::default();
    let (left, shown) = replace(&mut slot, replacement("r-1", "8:orgid:bob", "Bob"));
    assert!(!replaces_a_call(&left));
    assert_eq!(slot.replaced_peer, None);
    assert!(slot.left_calls.is_empty() && slot.left_tags.is_empty());
    assert!(!shown.start_muted);
    assert_eq!(ringing_id(&slot).as_deref(), Some("r-1"));
}

/// The event names no call it replaces: whichever is shown is the one,
/// also when the replacement comes from someone else. A held call isn't.
#[test]
fn a_replacement_replaces_the_call_shown_and_no_held_one() {
    let _server = MockServer::start();
    let mut slot = CallSlot {
        active: Some(answered()),
        held_main: Some((test_call::call(), QString::default(), QString::default())),
        ..Default::default()
    };
    let (left, shown) = replace(&mut slot, replacement("r-9", "8:orgid:eve", "Eve"));
    assert!(left.active.is_some() && left.outgoing.is_none());
    assert!(slot.held_main.is_some(), "the held meeting stays");
    assert!(slot.left_tags.is_empty(), "its events are still its own");
    assert_eq!(slot.replaced_peer.as_deref(), Some("8:orgid:abc"));
    assert_eq!(shown.peer_id, "8:orgid:eve");
}

/// Two in a row, the first answered in between: the second replaces the
/// first.
#[test]
fn a_second_replacement_replaces_the_first() {
    let _server = MockServer::start();
    let mut slot = CallSlot {
        active: Some(answered()),
        ..Default::default()
    };
    let (shown_before, _) = replace(&mut slot, replacement("r-1", "8:orgid:bob", "Bob"));
    assert!(shown_before.active.is_some());
    // Answered, as accept_call has it.
    slot.ringing = None;
    slot.active = Some(answered());
    let (left, second) = replace(&mut slot, replacement("r-2", "8:orgid:cat", "Cat"));
    assert!(left.active.is_some(), "the first is left");
    assert!(slot.active.is_none());
    assert_eq!(second.peer, "Cat");
    assert_eq!(ringing_id(&slot).as_deref(), Some("r-2"));
}

/// Two in a row, the first not answered yet: only the second rings.
#[test]
fn a_second_replacement_takes_the_ringing_ones_place() {
    let mut slot = CallSlot::default();
    let (none, _) = replace(&mut slot, replacement("r-1", "8:orgid:bob", "Bob"));
    assert!(!replaces_a_call(&none));
    let (left, second) = replace(&mut slot, replacement("r-2", "8:orgid:cat", "Cat"));
    assert!(!replaces_a_call(&left), "no call is on yet to hang up");
    assert_eq!(ringing_id(&slot).as_deref(), Some("r-2"));
    assert_eq!(second.peer, "Cat");
}

/// A caller without a name or id: Teams' "Unknown caller", no person.
#[test]
fn a_replacement_without_a_name_is_an_unknown_caller() {
    let mut slot = CallSlot::default();
    let event = json!({
        "callAgentPath": "call/replacement/",
        "body": { "callNotification": { "links": { "attach": "https://x" } } },
    });
    let call = teams_cli::calling::incoming::replacement_invitation(&event.to_string()).unwrap();
    let unknown = call.caller_name();
    let (_, shown) = replace(&mut slot, call);
    assert!(!unknown.is_empty());
    assert_eq!((shown.peer, shown.peer_id), (unknown, String::new()));
}
