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

/// Call waiting: a second call rings over the first once; delivered again
/// while busy it's the same call (as before), and after both have ended it
/// doesn't ring again.
#[test]
fn a_waiting_calls_invitation_delivered_again_rings_once() {
    let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
    slot.ringing = IncomingCall::parse(&invitation("first", "8:orgid:bob"));
    let inv = invitation("c5", "8:orgid:ann");
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Waits);
    assert_eq!(deliver(&mut slot, &mut seen, &inv), Incoming::Again);
    let mut free = CallSlot::default();
    assert_eq!(deliver(&mut free, &mut seen, &inv), Incoming::Repeated);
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
    let backend = include_str!("backend.rs");
    let at = backend
        .find("tokio::time::sleep(RING_TIMEOUT).await;")
        .expect("the ring timeout");
    let end = at + backend[at..].find("return;").expect("its end");
    assert!(
        !backend[at..end].contains("forget"),
        "the ring timeout forgets nothing"
    );
    let calling = include_str!("backend_calling.rs");
    let at = calling
        .find("tracing::warn!(\"answer failed: {msg}\");")
        .expect("the failure");
    assert!(calling[at..at + 400].contains("forget_call(&answered_id)"));
}
