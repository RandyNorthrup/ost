// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An incoming call's invitation delivered again (on_call_event's
//! incoming_action, TASK-1135).

use super::*;

const ME: &str = "8:orgid:me";

fn invitation(id: &str, from: &str) -> String {
    format!(
        r#"{{"callNotification":{{"from":{{"id":"{from}"}},"links":{{"attach":"https://x/{id}"}}}},"debugContent":{{"callId":"{id}","ecsEtag":"e"}}}}"#
    )
}

/// What on_call_event does with this delivery of `json`.
fn deliver(slot: &mut CallSlot, seen: &mut delivered::Delivered, json: &str) -> Incoming {
    let call = IncomingCall::parse(json).expect("an invitation");
    let key = delivered::call_key(ME, call.call_id().as_deref(), json);
    incoming_action(slot, &call, key.as_deref(), seen, std::time::Instant::now())
}

/// As [`deliver`], with call waiting's check given: a stand-in for a slot
/// state a unit test can't build (a live call, a consult, a breakout room,
/// the lobby, held calls).
fn deliver_when(
    slot: &mut CallSlot,
    seen: &mut delivered::Delivered,
    json: &str,
    can_wait: CanWait,
) -> Incoming {
    let call = IncomingCall::parse(json).expect("an invitation");
    let key = delivered::call_key(ME, call.call_id().as_deref(), json);
    incoming_action_when(
        slot,
        &call,
        key.as_deref(),
        seen,
        std::time::Instant::now(),
        can_wait,
    )
}

/// Call waiting's check, as incoming_action_when takes it.
type CanWait = fn(&CallSlot) -> bool;

fn waits(_: &CallSlot) -> bool {
    true
}

fn cant_wait(_: &CallSlot) -> bool {
    false
}

/// AC #1: the invitation delivered again after its call has ended (the
/// slot free again: declined, missed, answered elsewhere, hung up) doesn't
/// ring.
#[test]
fn an_ended_calls_invitation_delivered_again_doesnt_ring() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    let inv = invitation("c1", "8:orgid:ann");
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Rings);
    // (it rang and ended: the slot is free again)
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Repeated);
}

/// AC #1: delivered again while it rings: one call, as before.
#[test]
fn an_invitation_delivered_again_while_it_rings_stays_one_call() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    let inv = invitation("c2", "8:orgid:ann");
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Rings);
    slot.ringing = IncomingCall::parse(&inv);
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Again);
}

/// Never swallowing a real call: the same person calling again (a new call
/// id), and the same call id with a changed invitation (a forward back,
/// another fork), ring.
#[test]
fn a_new_call_or_a_changed_invitation_rings() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    assert_eq!(
        deliver(&mut slot, &mut seen, &invitation("c3", "8:orgid:ann")),
        Incoming::Rings
    );
    assert_eq!(
        deliver(&mut slot, &mut seen, &invitation("c4", "8:orgid:ann")),
        Incoming::Rings
    );
    assert_eq!(
        deliver(&mut slot, &mut seen, &invitation("c3", "8:orgid:bob")),
        Incoming::Rings
    );
}

/// Call waiting: a second call rings over the first once (call waiting
/// can ring it); delivered again while busy it's the same call (as
/// before), and once the call it rang over has ended it doesn't ring again.
#[test]
fn a_waiting_calls_invitation_delivered_again_rings_once() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    // (busy: the call we're in; stand-in, as a live call can't be built here)
    slot.ringing = IncomingCall::parse(&invitation("first", "8:orgid:bob"));
    let inv = invitation("c5", "8:orgid:ann");
    assert_eq!(
        deliver_when(&mut slot, &mut seen, &inv, waits),
        Incoming::Waits
    );
    assert_eq!(
        deliver_when(&mut slot, &mut seen, &inv, waits),
        Incoming::Again
    );
    let mut free = CallSlot::default();
    assert_eq!(deliver(&mut free, &mut seen, &inv), Incoming::Repeated);
}

/// TASK-1138 #2: a second call while the first still rings, with the real
/// check: it rings beside it, once.
#[test]
fn a_second_call_rings_beside_the_first() {
    let _serial = CANCEL_PLACING_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    let (a, b) = (
        invitation("a", "8:orgid:ann"),
        invitation("b", "8:orgid:bob"),
    );
    assert_eq!(deliver(&mut slot, &mut seen, &a), Incoming::Rings);
    slot.ringing = IncomingCall::parse(&a);
    assert_eq!(deliver(&mut slot, &mut seen, &b), Incoming::Waits);
    slot.waiting = IncomingCall::parse(&b);
    // (Each invitation comes twice, 0.1 s apart: live.)
    assert_eq!(deliver(&mut slot, &mut seen, &a), Incoming::Again);
    assert_eq!(deliver(&mut slot, &mut seen, &b), Incoming::Again);
}

/// TASK-1138 #3: a call only noted while two others rang, delivered again
/// once one of them is answered and it can wait: it rings over the call,
/// once. Not when its caller can't be ringing any more.
#[test]
fn a_noted_call_delivered_again_rings_once_it_can_wait() {
    let c = invitation("c", "8:orgid:cat");
    let refused = || {
        let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
        slot.ringing = IncomingCall::parse(&invitation("a", "8:orgid:ann"));
        slot.waiting = IncomingCall::parse(&invitation("b", "8:orgid:bob"));
        for _ in 0..2 {
            let action = deliver_when(&mut slot, &mut seen, &c, call_waiting::can_ring_over);
            assert_eq!(action, Incoming::Busy, "one waits already");
        }
        assert_eq!(slot.unanswered_while_busy, ["c"], "noted once");
        (slot, seen)
    };
    let (mut slot, mut seen) = refused();
    let first = deliver_when(&mut slot, &mut seen, &c, waits);
    assert_eq!(first, Incoming::Waits, "it can wait now");
    let again = deliver_when(&mut slot, &mut seen, &c, waits);
    assert_eq!(again, Incoming::Repeated, "announced");
    slot.rings_now(&IncomingCall::parse(&c).unwrap());
    let again = deliver_when(&mut slot, &mut seen, &c, waits);
    assert_eq!(again, Incoming::Again, "it rang: the same call");

    let (mut slot, mut seen) = refused();
    let call = IncomingCall::parse(&c).unwrap();
    let key = delivered::call_key(ME, Some("c"), &c);
    let later = std::time::Instant::now() + RING_TIMEOUT;
    let late = incoming_action_when(&mut slot, &call, key.as_deref(), &mut seen, later, waits);
    assert_eq!(late, Incoming::Again, "a call long over isn't rung");
}

/// Busy where call waiting can't ring a second call: it isn't announced, so
/// it isn't marked; the same invitation delivered again once the slot is
/// free rings (as before TASK-1135), and once more it doesn't. Two rows:
/// two other calls ringing, with the real check; and call waiting refusing,
/// by the stand-in, which is what a consult, a breakout room, a meeting's
/// lobby or three held calls come to here (those need a live call to build;
/// they are can_wait's own reasons).
#[test]
fn a_call_call_waiting_couldnt_ring_rings_when_delivered_again_on_a_free_slot() {
    let rows: [(&str, CanWait); 2] = [
        ("two other calls ring", call_waiting::can_ring_over),
        ("call waiting refuses", cant_wait),
    ];
    for (i, (why, can_wait)) in rows.into_iter().enumerate() {
        let mut seen = delivered::Delivered::default();
        let mut busy = CallSlot {
            ringing: IncomingCall::parse(&invitation("on", "8:orgid:bob")),
            waiting: IncomingCall::parse(&invitation("too", "8:orgid:cat")),
            ..Default::default()
        };
        let id = format!("b{i}");
        let inv = invitation(&id, "8:orgid:ann");
        assert_eq!(
            deliver_when(&mut busy, &mut seen, &inv, can_wait),
            Incoming::Busy,
            "{why}"
        );
        assert!(
            busy.unanswered_while_busy.iter().any(|u| *u == id),
            "{why}: noted as today"
        );
        let mut free = CallSlot::default();
        assert_eq!(
            deliver(&mut free, &mut seen, &inv),
            Incoming::Rings,
            "{why}: rings when free"
        );
        assert_eq!(
            deliver(&mut free, &mut seen, &inv),
            Incoming::Repeated,
            "{why}: once"
        );
    }
}

/// No account loaded yet: never remembered, so a delivery that came too
/// early lets its redelivery through.
#[test]
fn without_an_account_an_invitation_always_rings() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    let inv = invitation("c6", "8:orgid:ann");
    let call = IncomingCall::parse(&inv).unwrap();
    let key = delivered::call_key("", call.call_id().as_deref(), &inv);
    for _ in 0..2 {
        assert_eq!(
            incoming_action(
                &mut slot,
                &call,
                key.as_deref(),
                &mut seen,
                std::time::Instant::now()
            ),
            Incoming::Rings
        );
    }
}

/// An ended call's invitation delivered again during another call: not
/// announced, and not noted as a call that rang unanswered while busy (it
/// would show as a missed call that never was).
#[test]
fn an_ended_calls_invitation_during_another_call_is_no_missed_call() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    let a = invitation("a", "8:orgid:ann");
    assert_eq!(deliver(&mut slot, &mut seen, &a), Incoming::Rings);
    // (A answered and ended; now B rings, or is on)
    slot.ringing = IncomingCall::parse(&invitation("b", "8:orgid:bob"));
    assert_eq!(deliver(&mut slot, &mut seen, &a), Incoming::Repeated);
    assert!(!slot.unanswered_while_busy.iter().any(|i| i == "a"));
}

/// The slot let the call go on an error without the call having ended at
/// the service (an answer that failed): its invitation delivered again
/// rings again; other calls stay remembered.
#[test]
fn a_call_let_go_here_rings_again_when_delivered_again() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    let (a, b) = (
        invitation("a", "8:orgid:ann"),
        invitation("b", "8:orgid:bob"),
    );
    assert_eq!(deliver(&mut slot, &mut seen, &a), Incoming::Rings);
    assert_eq!(deliver(&mut slot, &mut seen, &b), Incoming::Rings);
    seen.forget_call("a");
    assert_eq!(
        deliver(&mut slot, &mut seen, &a),
        Incoming::Rings,
        "a second chance"
    );
    assert_eq!(deliver(&mut slot, &mut seen, &b), Incoming::Repeated);
    seen.forget_call("");
    assert_eq!(deliver(&mut slot, &mut seen, &b), Incoming::Repeated);
}

/// A call that rang until RING_TIMEOUT was announced in full and missed:
/// delivered again after that (say after a reconnect, the call long over),
/// it doesn't ring. Only the answer that failed forgets its call.
#[test]
fn a_missed_call_delivered_again_doesnt_ring() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    let inv = invitation("m", "8:orgid:ann");
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Rings);
    // (rang out: the ring timeout frees the slot, and forgets nothing)
    slot.ringing = None;
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Repeated);
    let waiting = include_str!("call_waiting.rs");
    let at = waiting
        .find("tokio::time::sleep(RING_TIMEOUT).await;")
        .expect("the ring timeout");
    let end = at + waiting[at..].find("\n}\n").expect("its end");
    assert!(
        !waiting[at..end].contains("forget"),
        "the ring timeout forgets nothing"
    );
    let calling = include_str!("backend_calling.rs");
    let at = calling
        .find("tracing::warn!(\"answer failed: {msg}\");")
        .expect("the failure");
    assert!(calling[at..at + 400].contains("forget_call(&answered_id)"));
}
