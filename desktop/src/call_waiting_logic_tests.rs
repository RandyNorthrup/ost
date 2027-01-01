// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Call waiting's decisions (call_waiting_logic.rs).

use super::*;
use serde_json::json;
use teams_cli::calling::consult::{Consult, Person};

fn invite(id: &str) -> IncomingCall {
    IncomingCall::parse(&format!(
        r#"{{"callNotification":{{"links":{{"attach":"https://x"}}}},"debugContent":{{"callId":"{id}"}}}}"#
    ))
    .expect("an invitation")
}

/// An invitation that names no call id, the `n`th of them: by its link.
/// (Every second one names an empty one.)
fn nameless(n: u8) -> IncomingCall {
    let mut push =
        json!({ "callNotification": { "links": { "attach": format!("https://x/{n}") } } });
    if n.is_multiple_of(2) {
        push["debugContent"] = json!({ "callId": "" });
    }
    let call = IncomingCall::parse(&push.to_string()).expect("an invitation");
    assert_eq!(call.call_id(), None);
    call
}

/// Which invitation rings or waits there.
fn key_of(call: &Option<IncomingCall>) -> InviteKey {
    call.as_ref().expect("a call").invite_key()
}

fn roster(participants: serde_json::Value) -> Vec<teams_cli::calling::roster::Participant> {
    let ev = json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": participants}});
    teams_cli::calling::roster::roster_delta(&ev.to_string()).unwrap()
}

#[test]
fn a_second_call_waits_only_in_a_call() {
    let slot = CallSlot::default();
    assert!(
        !can_wait(&slot, false),
        "nothing to wait behind: it rings as usual"
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&toast_json(
            "OST Test 3",
            "8:orgid:x",
            true,
            "{\"title\":\"OST Test 3\"}"
        ))
        .unwrap(),
        json!({"name": "OST Test 3", "id": "8:orgid:x", "video": true, "toast": {"title": "OST Test 3"}})
    );
}

/// `a` rings first, `b` beside it (as on_call_event leaves them).
fn two_ringing() -> CallSlot {
    let mut slot = CallSlot {
        ringing: Some(invite("a")),
        ..Default::default()
    };
    slot.note_unanswered(Some("b".into()));
    slot.waiting = Some(invite("b"));
    slot
}

fn id_of(call: &Option<IncomingCall>) -> Option<String> {
    call.as_ref().and_then(|c| c.call_id())
}

fn tag_of(id: &str) -> String {
    invite(id).callback_tag().expect("a tag")
}

/// An attached call's end as the service sends it (live, 2026-12-22): its
/// callback tag, no call id.
fn end_of(id: &str, path: &str) -> String {
    json!({"callAgentPath": path, "callTag": tag_of(id), "body": {}}).to_string()
}

/// TASK-1138 #2: a second call rings beside the one still ringing; a third
/// doesn't, nor any on a Teams Rooms device (its invitation is still at the
/// room's auto-join check).
#[test]
fn a_second_call_rings_beside_the_one_still_ringing() {
    let _serial = CANCEL_PLACING_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let one = CallSlot {
        ringing: Some(invite("a")),
        ..Default::default()
    };
    assert!(can_wait(&one, false));
    assert!(!can_wait(&one, true), "a Teams Rooms device");
    assert!(!can_wait(&two_ringing(), false), "one waits already");
    // Not while a call is being placed or answered.
    let (cancel, _rx) = tokio::sync::oneshot::channel();
    let placing = set_cancel_placing(cancel);
    assert!(!can_wait(&one, false));
    clear_cancel_placing(placing);
}

/// TASK-1138 #2: the first call declined (or given up, rung out): the one
/// that rang beside it is the ringing one, and the first call's late ends
/// aren't its. A third call can ring beside it then.
#[test]
fn the_first_call_gone_the_second_rings_on() {
    let _serial = CANCEL_PLACING_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let mut slot = two_ringing();
    assert!(!ring_the_waiting(&mut slot, false), "the first still rings");
    assert_eq!(id_of(&slot.waiting).as_deref(), Some("b"));

    let other = |c: &IncomingCall| c.call_id().as_deref() == Some("x");
    assert!(slot.take_rung(other).is_none(), "another call was declined");
    assert_eq!(id_of(&slot.take_rung(|_| true)).as_deref(), Some("a"));
    assert!(!ring_the_waiting(&mut slot, true), "a call is being placed");
    assert!(ring_the_waiting(&mut slot, false));
    assert_eq!(id_of(&slot.ringing).as_deref(), Some("b"));
    assert!(slot.waiting.is_none());
    assert!(!ring_the_waiting(&mut slot, false), "once");

    // The first call's ends, by its tag or its id, leave it ringing.
    assert!(slot.is_left_call_event(Some(&tag_of("a"))));
    assert!(call_end_logic::moved_out_ended(&slot, "a"));
    // Its own are its own, though it was noted as not ours before.
    assert!(!slot.is_left_call_event(Some(&tag_of("b"))));
    assert!(!call_end_logic::moved_out_ended(&slot, "b"));
    assert!(!slot.ends_unanswered_call(Some("b"), true));
    assert!(slot.unanswered_while_busy.is_empty());
    assert!(can_wait(&slot, false), "a third rings beside it");
}

/// Decline on the waiting toast takes the call shown on it, whether it still
/// waits or rings by then (the first went as it was clicked), and no other;
/// what still comes of it is its own.
#[test]
fn decline_on_the_waiting_toast_takes_its_call_waiting_or_ringing() {
    let mut slot = two_ringing();
    let b = key_of(&slot.waiting);
    let (call, rings) = take_clicked(&mut slot, b).expect("the waiting one");
    assert_eq!(call.call_id().as_deref(), Some("b"));
    assert!(!rings, "the window shows the first");
    assert_eq!(id_of(&slot.ringing).as_deref(), Some("a"));
    assert!(slot.is_left_call_event(Some(&tag_of("b"))));
    assert!(take_clicked(&mut slot, b).is_none(), "once");
    assert_eq!(id_of(&slot.ringing).as_deref(), Some("a"));

    let mut slot = two_ringing();
    let b = key_of(&slot.waiting);
    slot.ringing = slot.waiting.take();
    let (call, rings) = take_clicked(&mut slot, b).expect("the ringing one");
    assert_eq!(call.call_id().as_deref(), Some("b"));
    assert!(rings, "the window's call: it closes");
    assert!(slot.ringing.is_none());
    assert!(slot.is_left_call_event(Some(&tag_of("b"))));
}

/// The first went and a third came as the second's toast was clicked: the
/// third isn't the one clicked, and waits on.
#[test]
fn a_click_on_the_waiting_toast_never_takes_a_third_call() {
    let mut slot = two_ringing();
    let b = key_of(&slot.waiting);
    slot.ringing = slot.waiting.replace(invite("c"));
    let (call, rings) = take_clicked(&mut slot, b).expect("the ringing one");
    assert_eq!(call.call_id().as_deref(), Some("b"));
    assert!(rings);
    assert_eq!(id_of(&slot.waiting).as_deref(), Some("c"), "it waits on");
}

/// Nor when the one clicked is gone itself.
#[test]
fn a_click_on_a_call_gone_by_then_takes_none() {
    let mut slot = two_ringing();
    let b = key_of(&slot.waiting);
    slot.waiting = Some(invite("c"));
    assert!(take_clicked(&mut slot, b).is_none());
    assert_eq!(id_of(&slot.ringing).as_deref(), Some("a"));
    assert_eq!(id_of(&slot.waiting).as_deref(), Some("c"));
}

/// Three calls that name no call id: A rings, B waits; as B's toast is
/// clicked A goes, B rings in its place and C comes, and waits. Accept (with
/// video or not: `a_click_on_the_waiting_toast_is_never_lost`) and Decline
/// are B's. B gone as well, they take nobody, neither C waiting nor C
/// ringing by then.
#[test]
fn a_click_on_a_call_without_an_id_takes_only_that_call() {
    let tag = |call: &Option<IncomingCall>| call.as_ref().and_then(|c| c.callback_tag());
    let (b_tag, c_tag) = (nameless(2).callback_tag(), nameless(3).callback_tag());
    assert!(b_tag.is_some() && b_tag != c_tag);
    let clicked = || {
        let mut slot = CallSlot {
            ringing: Some(nameless(1)),
            waiting: Some(nameless(2)),
            ..Default::default()
        };
        // (The key as the toast carries it.)
        let b = toast_key(&waiting_toast(slot.waiting.as_ref().unwrap())).expect("its key");
        assert!(
            clicked_waits(&slot, b) && !clicked_rings(&slot, b),
            "B waits"
        );
        slot.ringing = slot.waiting.replace(nameless(3));
        (slot, b)
    };
    let (mut slot, b) = clicked();
    assert!(clicked_rings(&slot, b), "Accept answers B, which rings");
    assert!(!clicked_waits(&slot, b), "Accept would take C");
    let (call, rings) = take_clicked(&mut slot, b).expect("B declined");
    assert_eq!((call.callback_tag(), rings), (b_tag, true));
    assert_eq!(tag(&slot.waiting), c_tag, "C waits on");

    let (mut slot, b) = clicked();
    slot.ringing = None;
    for what in ["C waits", "C rings"] {
        assert!(
            !clicked_rings(&slot, b) && !clicked_waits(&slot, b),
            "{what}"
        );
        assert!(take_clicked(&mut slot, b).is_none(), "{what}");
        assert!(take_declined(&mut slot, Some(b)).is_none(), "{what}");
        slot.ringing = slot.waiting.take().or(slot.ringing.take());
    }
    assert_eq!(tag(&slot.ringing), c_tag, "C rings on");
}

/// Nor does anything else of a call without an id reach another one: its
/// ring's time, its early attach, its answer's end.
#[test]
fn a_call_without_an_id_is_never_taken_for_another() {
    let mut slot = CallSlot {
        ringing: Some(nameless(1)),
        waiting: Some(nameless(2)),
        ..Default::default()
    };
    let (a, b) = (key_of(&slot.ringing), key_of(&slot.waiting));
    let found = rung_mut(&mut slot, b).map(|c| c.invite_key());
    assert_eq!(found, Some(b), "the first's attach kept on the second");
    assert!(!std::sync::Arc::ptr_eq(
        &ringing_probe(a),
        &ringing_probe(b)
    ));
    // A goes, B rings in its place: A's time up doesn't end it.
    let gone = slot.take_rung(|c| c.invite_key() == a).expect("the first");
    assert!(ring_the_waiting(&mut slot, false));
    assert_eq!(rang_out(&mut slot, a), None, "the second's ring cut short");
    assert!(slot.ringing.is_some());
    // B is answered since: A's answer is not wanted, and its end isn't B's.
    let second = slot.ringing.take().unwrap();
    let mut slot = CallSlot::default();
    slot.answer_out(&gone, &Default::default());
    assert!(still_answering(&slot, a));
    slot.answer_lost = slot.withdraw_answer();
    assert!(slot.is_left_call_event(gone.callback_tag().as_deref()));
    slot.answer_out(&second, &Default::default());
    assert_eq!(slot.answer_lost, Some(a), "the first's loss is forgotten");
    assert!(still_answering(&slot, b) && !still_answering(&slot, a));
}

/// A call that was to be answered and ended just before its answer began
/// (a waiting call accepted, a transfer's replacement, a room's call): the
/// window doesn't connect to it, and the one that waited and rings in its
/// place by then isn't answered for it.
#[test]
fn an_answer_about_to_begin_is_not_another_calls() {
    let mut slot = CallSlot {
        ringing: Some(nameless(1)),
        waiting: Some(nameless(2)),
        ..Default::default()
    };
    let a = key_of(&slot.ringing);
    assert!(CallIds::of(&slot).rings(a));
    slot.ringing = None;
    assert!(!CallIds::of(&slot).rings(a), "nothing rings");
    assert!(ring_the_waiting(&mut slot, false));
    assert!(!CallIds::of(&slot).rings(a), "another rings");
    // Looked at on the Qt thread, before anything of the window changes.
    let accept = include_str!("call_waiting.rs");
    let begins = [
        "let rings = ids.rings(clicked);",
        "if !rings {",
        "return;",
        "calling::set_call_peer(QString::from(peer.as_str()));",
        "this.as_mut().answer_rung(with_video);",
    ];
    in_order(
        body(accept, "pub fn accept_waiting_call(", "\n    }\n"),
        &begins,
    );
    let begins = [
        "if !this.rust().call_ids.rings(key) {",
        "return;",
        "calling::set_call_peer(QString::from(peer.as_str()));",
        "this.as_mut().accept_call(false);",
    ];
    in_order(
        body(
            include_str!("backend.rs"),
            "async fn on_call_event(",
            "\n}\n",
        ),
        &begins,
    );
    let begins = [
        "if !this.rust().call_ids.rings(key) {",
        "return;",
        "calling::set_call_peer(QString::from(peer.as_str()));",
        "this.as_mut().accept_call(video);",
    ];
    in_order(
        body(
            include_str!("backend_calling.rs"),
            "async fn room_incoming(",
            "\n}\n",
        ),
        &begins,
    );
}

/// B was accepted over A, which went on hold for it behind another one, and
/// is gone before its answer began: given up, or its ring's time was up.
/// A comes back, on hold, once: the answer's own look finds it there, and the
/// one held below stays held. What A shared moves out of the window only
/// while A is on hold.
#[test]
fn a_call_gone_before_its_answer_brings_the_first_back() {
    use teams_cli::calling::outgoing::test_call;
    let shown = || ActiveCall::answered_for_tests(json!({}));
    let accepted = || {
        let mut slot = CallSlot {
            active: Some(shown()),
            ..Default::default()
        };
        Held::hold_shown_for_tests(&mut slot);
        slot.outgoing = Some(test_call::call());
        Held::hold_shown_for_tests(&mut slot);
        slot.ringing = Some(nameless(1));
        slot
    };
    let first = test_call::CALL_ID.to_string();
    let mut slot = accepted();
    let b = key_of(&slot.ringing);
    let ids = CallIds::of(&slot);
    assert!(ids.rings(b) && ids.held_waiting.contains(&first));
    assert_eq!(rang_out(&mut slot, b), Some(RangOut::Ringing));
    assert!(back_to_first(&mut slot, restore_in_slot), "nothing shown");
    let ids = CallIds::of(&slot);
    assert!(!ids.rings(b) && !ids.held_waiting.contains(&first));
    assert!(slot.outgoing.is_some() && held_count(&slot) == 1);
    // (A call that comes now waits beside it, and doesn't ring as the
    // window's.)
    assert!(slot.busy());
    assert!(!back_to_first(&mut slot, restore_in_slot), "a second time");
    assert!(slot.outgoing.is_some() && held_count(&slot) == 1);

    let waiting = include_str!("call_waiting.rs");
    in_order(
        body(waiting, "pub(super) async fn ring_out(", "\n}\n"),
        &[
            "Some(RangOut::Ringing) => {",
            "if !back_to_first(&mut slot, |slot| restore(&qt, slot)) {",
            "end_window(&qt, &slot);",
        ],
    );
    in_order(
        body(waiting, "pub fn accept_waiting_call(", "\n    }\n"),
        &[
            "let rings = ids.rings(clicked);",
            "if first && (rings || ids.held_waiting.contains(&held_for)) {",
            "held_content.push(content);",
            "if !rings {",
        ],
    );
    let answer = include_str!("backend_calling.rs");
    in_order(
        body(answer, "pub(super) fn answer_rung(", "\n    }\n"),
        &[
            "let Some(call) = slot.ringing.take() else {",
            "call_waiting::back_to_first(&mut slot, |slot| call_waiting::restore(&qt, slot))",
            "return;",
        ],
    );
    // Its caller gave up: the end brings A back in the same step.
    in_order(
        body(
            include_str!("backend.rs"),
            "\nasync fn on_call_event(",
            "\n}\n",
        ),
        &[
            "let ringing = slot.take_rung(|_| true);",
            "if was_active || (was_ringing && slot.waiting_held.is_some()) {",
            "if call_waiting::restore(qt, &mut slot) {",
        ],
    );
}

/// A call's invitation delivered again (each comes twice: live) has a key of
/// its own, and is still the same call: one toast each, as they were. Told
/// by the call's id, or by its link when it names none.
#[test]
fn a_calls_invitation_again_stays_one_toast() {
    let _serial = CANCEL_PLACING_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    type Make = fn(u8) -> IncomingCall;
    let named: Make = |n| invite(["a", "b"][usize::from(n - 1)]);
    for (make, what) in [(named, "by its id"), (nameless as Make, "by its link")] {
        assert_ne!(make(1).invite_key(), make(1).invite_key());
        let (mut slot, mut seen) = (CallSlot::default(), delivered::Delivered::default());
        // (No key of the delivery: what tells them is the slot.)
        let mut comes = |slot: &mut CallSlot, n| {
            incoming_action(slot, &make(n), None, &mut seen, std::time::Instant::now())
        };
        assert_eq!(comes(&mut slot, 1), Incoming::Rings, "{what}");
        slot.ringing = Some(make(1));
        assert_eq!(
            comes(&mut slot, 1),
            Incoming::Again,
            "{what}: beside itself"
        );
        assert_eq!(comes(&mut slot, 2), Incoming::Waits, "{what}");
        slot.waiting = Some(make(2));
        let toasts = |slot: &CallSlot| {
            let key = |c: &Option<IncomingCall>| toast_key(&waiting_toast(c.as_ref().unwrap()));
            (key(&slot.ringing), key(&slot.waiting))
        };
        let before = toasts(&slot);
        assert!(before.0.is_some() && before.1.is_some() && before.0 != before.1);
        for n in [1, 2] {
            assert_eq!(comes(&mut slot, n), Incoming::Again, "{what}: {n}");
        }
        assert_eq!(toasts(&slot), before, "{what}");
        // Nor when the second is being answered, or is on.
        let b = slot.waiting.take().unwrap();
        slot.answer_out(&b, &Default::default());
        assert_eq!(comes(&mut slot, 2), Incoming::Again, "{what}: answering");
    }
}

/// Declined in the window just after the call beside it was accepted: it
/// waits by then, and goes all the same; the call accepted stays.
#[test]
fn a_declined_call_goes_though_it_waits_by_then() {
    let mut slot = two_ringing();
    let a = key_of(&slot.ringing);
    let b = slot.waiting.take().unwrap();
    assert!(answer_the_waiting(&mut slot, b));
    let (call, waited) = take_declined(&mut slot, Some(a)).expect("the waiting one");
    assert_eq!((call.call_id().as_deref(), waited), (Some("a"), true));
    assert!(slot.waiting.is_none());
    assert_eq!(id_of(&slot.ringing).as_deref(), Some("b"), "the accepted");
    assert!(slot.is_left_call_event(Some(&tag_of("a"))));
}

/// Declined while it rings: it goes, the one beside it stays. No other goes
/// for it, nor any when none was named.
#[test]
fn a_decline_takes_the_call_it_was_for() {
    let mut slot = two_ringing();
    let (a, x) = (key_of(&slot.ringing), invite("x").invite_key());
    assert!(take_declined(&mut slot, Some(x)).is_none());
    assert!(take_declined(&mut slot, None).is_none());
    assert_eq!(id_of(&slot.ringing).as_deref(), Some("a"));
    let (call, waited) = take_declined(&mut slot, Some(a)).expect("the ringing one");
    assert_eq!((call.call_id().as_deref(), waited), (Some("a"), false));
    assert_eq!(id_of(&slot.waiting).as_deref(), Some("b"));
    assert!(take_declined(&mut slot, Some(a)).is_none(), "once");
}

/// A transferred call that replaces none of the calls here (the one it was
/// for is over) rings beside the call that's up, as any second call does:
/// one answered, placed or still ringing. That one isn't touched, neither
/// as the transferred call rings nor once it's declined.
#[test]
fn a_transferred_call_rings_beside_the_call_that_is_up() {
    use call_replacement::{Replacement, replacement};
    let _serial = CANCEL_PLACING_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let event = json!({
        "callAgentPath": "call/replacement/",
        "body": {
            "callInvitation": { "callModalities": ["Audio"], "links": { "acceptance": "https://x" } },
            "participants": { "from": { "id": "8:orgid:carol", "displayName": "Carol" } },
            "debugContent": { "callId": "c" },
        },
    })
    .to_string();
    let transferred = || {
        teams_cli::calling::incoming::replacement_invitation(&event).expect("a transferred call")
    };
    let answered = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let answered = CallSlot {
        active: Some(answered.tagged_for_tests(Some("a1b2c3d4e5f6"))),
        ..Default::default()
    };
    let placed = CallSlot {
        outgoing: Some(teams_cli::calling::outgoing::test_call::call()),
        ..Default::default()
    };
    let ringing = CallSlot {
        ringing: Some(invite("a")),
        ..Default::default()
    };
    // The calls the slot has, by tag: answered, placed, ringing, on hold.
    let up = |slot: &CallSlot| {
        (
            slot.active
                .as_ref()
                .and_then(|c| c.call_tag().map(str::to_string)),
            slot.outgoing.as_ref().map(|c| c.call_tag().to_string()),
            slot.ringing.as_ref().and_then(|c| c.callback_tag()),
            held_count(slot),
        )
    };
    for mut slot in [answered, placed, ringing] {
        let first = up(&slot);
        let own = first.0.clone().or(first.1.clone()).or(first.2.clone());
        assert!(own.is_some());
        // (The consulted call it was for, left before.)
        let does = replacement(&mut slot, &transferred(), Some("0f0f0f0f0f0f"), false);
        assert!(matches!(does, Replacement::Rings), "{own:?}'s place taken");
        // As `ring_incoming` does with it.
        let (call, mut seen) = (transferred(), delivered::Delivered::default());
        let key = delivered::call_key("8:orgid:me", call.call_id().as_deref(), &event);
        let now = std::time::Instant::now();
        let action = incoming_action(&mut slot, &call, key.as_deref(), &mut seen, now);
        assert_eq!(action, Incoming::Waits, "not beside {own:?}");
        slot.rings_now(&call);
        slot.waiting = Some(call);
        assert_eq!(up(&slot), first, "it rings, the first call changed");
        // Declined on its toast.
        let clicked = key_of(&slot.waiting);
        let (call, rings) = take_clicked(&mut slot, clicked).expect("the transferred call");
        assert_eq!((call.call_id().as_deref(), rings), (Some("c"), false));
        assert!(slot.waiting.is_none());
        assert_eq!(up(&slot), first, "declined, the first call changed");
        assert!(slot.is_left_call_event(call.callback_tag().as_deref()));
        assert!(
            !slot.is_left_call_event(own.as_deref()),
            "the first call's events are lost"
        );
    }
}

/// Every call that rings goes through `ring_incoming`, a transferred one
/// too, and that rings it over the call that's up, or in the window as the
/// others do.
#[test]
fn a_transferred_call_rings_as_every_other_call() {
    let backend = include_str!("backend.rs");
    let rings = "ring_incoming(qt, call, announced).await;";
    in_order(
        body(backend, "\nasync fn on_call_event(", "\n}\n"),
        &[
            "Replacement::Rings => {",
            rings,
            "IncomingCall::parse(json)",
            rings,
        ],
    );
    in_order(
        body(backend, "\nasync fn ring_incoming(", "\n}\n"),
        &[
            "call_slot().lock().await;",
            "incoming_action(",
            "Incoming::Waits => {",
            "call_waiting::ring(qt, &mut slot, call);",
            "return;",
            "slot.rings_now(&call);",
            "slot.ringing = Some(call);",
            "drop(slot);",
            "shown.show(qt);",
            "call_waiting::attach_early(",
            "call_waiting::ring_out(",
        ],
    );
}

/// `a` accepted and left while its answer was out, `b` still ringing beside
/// it.
fn a_left() -> CallSlot {
    let mut slot = two_ringing();
    let a = slot.ringing.take().unwrap();
    slot.answer_out(&a, &Default::default());
    assert!(!ring_the_waiting(&mut slot, false), "a is being answered");
    assert!(left_before_it_was_on(&mut slot, None, false));
    slot
}

/// That answer's end closes the window only when no other call has it.
#[test]
fn a_withdrawn_answer_leaves_another_calls_window_alone() {
    use teams_cli::calling::outgoing::test_call;
    type Make = fn() -> CallSlot;
    let _server = teams_cli::test_support::MockServer::start();
    // (Made one at a time: a slot holds its calls whole.) What else there
    // is, whether a call's cancel is kept (`placing`), and whether the
    // window is another's.
    let rows: [(&str, Make, bool, bool); 9] = [
        ("nothing", CallSlot::default, false, false),
        ("b only waits", a_left, false, false),
        (
            "b rings on",
            || {
                let mut slot = a_left();
                assert!(ring_the_waiting(&mut slot, false));
                slot
            },
            false,
            true,
        ),
        ("b accepted", CallSlot::default, true, true),
        (
            "b being answered",
            || CallSlot {
                answering: Some("b".into()),
                ..Default::default()
            },
            false,
            true,
        ),
        (
            "b on",
            || CallSlot {
                active: Some(ActiveCall::answered_for_tests(json!({}))),
                ..Default::default()
            },
            false,
            true,
        ),
        (
            "a call placed since, on",
            || CallSlot {
                outgoing: Some(test_call::call()),
                ..Default::default()
            },
            false,
            true,
        ),
        (
            "a call placed since, on, the one it was answered over on hold",
            || CallSlot {
                outgoing: Some(test_call::call()),
                waiting_held: Some(Held::for_tests(None, None)),
                ..Default::default()
            },
            false,
            true,
        ),
        (
            "the call it was answered over, on hold: the window goes back to it",
            || CallSlot {
                waiting_held: Some(Held::for_tests(None, None)),
                ..Default::default()
            },
            false,
            false,
        ),
    ];
    for (there, slot, placing, anothers) in rows {
        assert_eq!(window_is_anothers(&slot(), placing), anothers, "{there}");
    }
}

/// The meeting answered asks something before it lets anyone in (#1131): its
/// Join page opens, unless another call has the window by then, which keeps
/// it. One that only rings beside it, or was put on hold for it, hasn't.
#[test]
fn a_meeting_that_asks_first_leaves_another_calls_window() {
    use teams_cli::calling::join_checks::{AskedFirst, JoinChecks};
    use teams_cli::calling::outgoing::test_call;
    let _server = teams_cli::test_support::MockServer::start();
    let asked = AskedFirst {
        checks: JoinChecks {
            consent: true,
            ..Default::default()
        },
        alert: None,
        join_url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_Zm9v%40thread.v2/0"
            .into(),
        title: "Weekly".into(),
    };
    let e = anyhow::Error::from(asked.clone()).context("answering");
    let page = |slot: &CallSlot, placing, left| calling::join_page(slot, placing, &e, left);
    let waits = CallSlot {
        waiting: Some(invite("b")),
        ..Default::default()
    };
    let on_hold = CallSlot {
        waiting_held: Some(Held::for_tests(None, None)),
        ..Default::default()
    };
    for (slot, what) in [(&waits, "b waits"), (&on_hold, "b is on hold")] {
        assert_eq!(page(slot, false, false), Some(asked.clone()), "{what}");
        assert_eq!(page(slot, false, true), None, "{what}, the meeting left");
    }
    let rings = CallSlot {
        ringing: Some(invite("b")),
        ..Default::default()
    };
    let answered = CallSlot {
        answering: Some("b".into()),
        ..Default::default()
    };
    let is_on = CallSlot {
        active: Some(ActiveCall::answered_for_tests(json!({}))),
        ..Default::default()
    };
    let placed = CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    };
    for (slot, placing, what) in [
        (&rings, false, "b rings in the window"),
        (&answered, false, "b is being answered"),
        (&is_on, false, "b is on"),
        (&placed, false, "a call placed since is on"),
        (&CallSlot::default(), true, "a call is being placed"),
    ] {
        assert_eq!(page(slot, placing, false), None, "{what}");
    }

    // Decided before a held call is back in the slot, asked once the
    // meeting's own window has ended, and before the next call rings.
    let calling = include_str!("backend_calling.rs");
    let answer = body(calling, "pub(super) fn answer_rung(", "\n    }\n");
    in_order(
        &answer[answer.find("answer failed: {msg}").unwrap()..],
        &[
            "let mut slot = call_slot().lock().await;",
            "let page = join_page(&slot, placing, &e, left);",
            "slot.leave(Some(answered_id), answered_tag);",
            "|| call_waiting::restore(&qt, &mut slot);",
            "if page.is_none() && !cancelled && !left {",
            "end_window(",
            "if let Some(asked) = page {",
            "this.join_checks_asked(",
            "call_waiting::rings_on(qt).await;",
        ],
    );
    // Asked while the answer was out, the call is hung up as one we left:
    // not by the person, so the page still opens.
    in_order(
        answer,
        &[
            "if let Some(asked) = active.asks_first(&invitation) {",
            "slot.leave(Some(answered_id.clone()), answered_tag.clone());",
            "Err((active, asked.into()))",
            "let end = answer_ended(answered_key, taken).await;",
            "let left = !wanted || end == AnswerEnd::Left;",
        ],
    );
}

/// Leave while a call is answered: that answer is no longer out, and what
/// still comes of the call is its own. Another's answer, out by then, stays.
#[test]
fn leave_takes_only_the_answer_it_was_for() {
    let mut slot = a_left();
    assert_eq!(slot.answering, None);
    assert!(slot.is_left_call_event(Some(&tag_of("a"))));
    let (a, b) = (invite("a"), invite("b"));
    slot.answer_out(&b, &Default::default());
    let (cancel, mut told) = tokio::sync::oneshot::channel();
    assert!(left_before_it_was_on(&mut slot, Some(cancel), true));
    assert_eq!(told.try_recv(), Ok(()), "a's own cancel");
    assert!(!left_before_it_was_on(&mut slot, None, true));
    assert!(still_answering(&slot, b.invite_key()) && !still_answering(&slot, a.invite_key()));
    assert!(!slot.is_left_call_event(Some(&tag_of("b"))));
    // With it goes where its meeting's updates were noted (#1131).
    let mut out = CallSlot::default();
    out.answer_out(&invite("c"), &Default::default());
    assert!(out.answering_invite.is_some());
    assert!(left_before_it_was_on(&mut out, None, false));
    assert!(out.answering_invite.is_none(), "c's news is still taken");
}

/// An answer's end (failed, or lost to another device) is that call's only:
/// another call's answer, out since, stays out with its own loss.
#[test]
fn an_answers_end_leaves_another_calls_answer_out() {
    let _serial = CALL_SLOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let ends = async |a: IncomingCall, b: IncomingCall| {
        let (key_a, key_b) = (a.invite_key(), b.invite_key());
        // A was left, b answered since, and lost to another device.
        {
            let mut slot = call_slot().lock().await;
            slot.answer_out(&b, &Default::default());
            slot.answer_lost = Some(key_b);
        }
        assert_eq!(answer_ended(key_a, true).await, AnswerEnd::Left);
        assert!(still_answering(&*call_slot().lock().await, key_b));
        assert_eq!(answer_ended(key_b, false).await, AnswerEnd::Lost);
        // (Once: the loss was taken, b's answer is still out here.)
        assert_eq!(answer_ended(key_b, false).await, AnswerEnd::Unanswered);
        assert_eq!(call_slot().lock().await.answering, None, "through");
    };
    rt.block_on(async {
        ends(invite("a"), invite("b")).await;
        ends(nameless(1), nameless(2)).await;
        let c = invite("c");
        // Its meeting asks something while the answer is out: hung up by
        // us, its later events its own, but not left. Then left meanwhile.
        for (leave, end) in [(false, AnswerEnd::Unanswered), (true, AnswerEnd::Left)] {
            let mut slot = call_slot().lock().await;
            slot.answer_out(&c, &Default::default());
            slot.leave(Some("c".into()), None);
            if leave {
                assert!(left_before_it_was_on(&mut slot, None, false));
            }
            drop(slot);
            assert_eq!(answer_ended(c.invite_key(), false).await, end);
        }
        *call_slot().lock().await = CallSlot::default();
    });
}

/// Accept on the waiting toast while the first call connects: kept until
/// that one is on or gone, for the call clicked only.
#[test]
fn a_click_is_kept_while_the_first_call_connects() {
    let (b, c) = (nameless(1).invite_key(), nameless(2).invite_key());
    let click = |state, toasted, ringing| kept_click(state, b, toasted, ringing);
    assert_eq!(click("connecting", Some(b), None), KeptClick::Keep);
    assert_eq!(click("connected", Some(b), None), KeptClick::Waits);
    // The first left or failed: until the other rings in the window, and
    // then.
    assert_eq!(click("ended", Some(b), None), KeptClick::Waits);
    assert_eq!(click("ringing", Some(b), Some(b)), KeptClick::Rings);
    assert_eq!(click("ringing", None, Some(b)), KeptClick::Rings);
    // Its caller gave up, it was declined, or accepted by another click;
    // another call has its place.
    assert_eq!(click("connecting", None, None), KeptClick::Gone);
    assert_eq!(click("connected", None, None), KeptClick::Gone);
    assert_eq!(click("connected", Some(c), None), KeptClick::Gone);
    assert_eq!(click("ringing", None, Some(c)), KeptClick::Gone);
    // Whatever was clicked, an answer still out keeps the window: the call
    // answered would come on beside the other, with none.
    let mut slot = two_ringing();
    slot.ringing = None;
    slot.answering = Some("a".into());
    assert_eq!(accept_blocked(&slot, false), Some("a call being answered"));
    assert!(left_before_it_was_on(&mut slot, None, false));
    assert_eq!(accept_blocked(&slot, false), None);
}

/// The text of `name` in `src`, up to `end`.
fn body<'a>(src: &'a str, name: &str, end: &str) -> &'a str {
    let f = &src[src.find(name).unwrap_or_else(|| panic!("no {name}"))..];
    &f[..f.find(end).unwrap_or_else(|| panic!("{name} doesn't end"))]
}

/// Where each of `parts` is in `src`, one after the other.
fn in_order(src: &str, parts: &[&str]) {
    let mut from = 0;
    for part in parts {
        let at = src[from..].find(part);
        from += at.unwrap_or_else(|| panic!("not there, or earlier: {part}")) + part.len();
    }
}

/// A call's end closes the window before a call accepted from then on opens
/// its own: it's queued while the slot is held, by the one function that
/// asks for the slot. Let go first, the accept's window came first, and the
/// late end closed it.
#[test]
fn a_calls_end_is_queued_while_the_slot_is_held() {
    let waiting = include_str!("call_waiting.rs");
    let backend = include_str!("backend.rs");
    let calling = include_str!("backend_calling.rs");
    let ends = "end_window(";
    let rings_out = body(waiting, "pub(super) async fn ring_out(", "\n}\n");
    let rang_out = body(rings_out, "Some(RangOut::Ringing) =>", "\n        }\n");
    in_order(rang_out, &[ends, "drop(slot);"]);
    let event = body(backend, "\nasync fn on_call_event(", "\n}\n");
    let lost = body(
        event,
        "slot.answer_lost = slot.withdraw_answer();",
        "return;",
    );
    in_order(lost, &["show_answered_elsewhere(", ends]);
    assert!(!lost.contains("drop(slot)"));
    // (From the last place it goes back to a held call.)
    let ended = &event[event.find("slot.left_tags.extend(second_tag);").unwrap()..];
    let ended = body(ended, "return;", "\n        return;\n    }\n");
    in_order(ended, &["show_answered_elsewhere(", ends, "drop(slot);"]);
    assert_eq!(ended.matches("drop(slot)").count(), 1);
    let answer = body(calling, "pub(super) fn answer_rung(", "\n    }\n");
    let failed = &answer[answer.find("answer failed: {msg}").unwrap()..];
    in_order(
        failed,
        &[
            "let mut slot = call_slot().lock().await;",
            "let kept = call_waiting::window_is_anothers(&slot, placing)",
            "|| call_waiting::restore(&qt, &mut slot);",
            "if !kept {",
            ends,
            "drop(slot);",
            "call_waiting::rings_on(qt).await;",
        ],
    );
    assert_eq!(failed.matches("drop(slot)").count(), 1);
    // A call placed or a group call joined: stored only while its cancel is
    // kept, looked at under the lock it's stored under, and shown as on only
    // while its window hasn't ended. Withdrawn, another call's window stays.
    for start in ["fn place_and_show(", "fn start_group_call_as("] {
        in_order(
            body(calling, start, "\n    }\n"),
            &[
                "let generation = call_generation();",
                "let mut slot = call_slot().lock().await;",
                "match unless_left(result, clear_cancel_placing(placing_id)) {",
                "slot.outgoing = Some(call);",
                "call_generation() != generation {",
                "return;",
                "calling::set_call_state(QString::from(\"connected\"));",
                // (Before a held call comes back: it would take the slot from
                // a call placed since, which then went on with no window.)
                "if cancelled && call_waiting::window_is_anothers(&slot, placing) {",
                "return;",
                "call_waiting::restore(&qt, &mut slot)",
                "end_call_ui();",
            ],
        );
    }
    // A meeting's join as well, which Leave ends in its own way: what it was
    // moving from is Leave's.
    let join = &calling[calling.find("let kept = if undo.as_ref()").unwrap()..];
    in_order(
        body(join, "", "\n    }\n"),
        &[
            "&& renew_cancel_placing(placing_id, retry_tx)",
            "let mut slot = call_slot().lock().await;",
            "let wanted = clear_cancel_placing(placing_id);",
            "Ok(call) if !wanted ||",
            "call.hang_up().await",
            "Ok(mut call) => {",
            "slot.outgoing = Some(call);",
            "(!moving && call_generation() != generation)",
            "Err(e) if !wanted => {",
        ],
    );
    // Left while it was answered: the call beside it rings on at once.
    let leave = body(calling, "pub fn hang_up(", "\n    }\n");
    in_order(
        leave,
        &[
            "if call_waiting::left_before_it_was_on(&mut slot, placing, cancel_placing().is_some())",
            "drop(slot);",
            "call_waiting::rings_on(qt).await;",
            "return;",
            "pressed.take_left(&mut slot, |slot| call_waiting::restore(&qt, slot));",
        ],
    );
    // An answer that comes through is stored under the lock it was looked
    // at under, and shown as on only while it is.
    in_order(
        answer,
        &[
            "let slot = call_slot().lock().await;",
            "if wanted && call_waiting::still_answering(&slot, answered_key) {",
            "Ok((active, slot))",
            "drop(slot);",
            "Err(anyhow::anyhow!(\"Call cancelled\"))",
            "let mut slot = slot;",
            "slot.active = Some(active);",
            "let Some(camera_now) = its.map(|c| c.camera_on()) else {",
            "return;",
            "if call_generation() != generation {",
            "calling::set_call_state(QString::from(\"connected\"));",
        ],
    );
}

/// Accept on the waiting toast counts whatever became of the first call
/// meanwhile: it waits for one that still connects, and answers its own
/// call as the ringing one when it is, at either look.
#[test]
fn a_click_on_the_waiting_toast_is_never_lost() {
    let waiting = include_str!("call_waiting.rs");
    let accept = body(waiting, "pub fn accept_waiting_call(", "\n    }\n");
    let rings = [
        "if clicked_rings(&slot, clicked) {",
        "this.accept_call(with_video)",
        "return;",
    ];
    in_order(
        accept,
        &[
            &["self.accept_once_connected(clicked, with_video);"][..],
            &["calling::set_call_waiting_json(QString::default());"],
            &rings,
            // (Only the call clicked, not one that came in its place.)
            &["clicked_waits(&slot, clicked),"],
            &["slot.waiting.take_if(|c| c.invite_key() == clicked)"],
            &rings,
            &["isn't waiting any more"],
        ]
        .concat(),
    );
}

/// With a call on, placed or held the waiting call stays the waiting one.
#[test]
fn the_waiting_call_stays_waiting_while_a_call_is_on() {
    let mut consulting = two_ringing();
    consulting.ringing = None;
    let (tx, _rx) = tokio::sync::oneshot::channel();
    consulting.cancel_consult = Some(tx);
    assert!(!ring_the_waiting(&mut consulting, false));
    let mut held = two_ringing();
    held.ringing = None;
    held.waiting_held = Some(Held::for_tests(None, None));
    assert!(!ring_the_waiting(&mut held, false));
    assert_eq!(id_of(&held.waiting).as_deref(), Some("b"));
    // And with none waiting, nothing rings.
    assert!(!ring_the_waiting(&mut CallSlot::default(), false));
}

/// The second call accepted while the first still rings: the first waits
/// over it, with its own end; with no other ringing nothing waits.
#[test]
fn the_second_accepted_the_first_waits() {
    let mut slot = two_ringing();
    let b = slot.waiting.take().unwrap();
    assert!(answer_the_waiting(&mut slot, b));
    assert_eq!(id_of(&slot.ringing).as_deref(), Some("b"));
    assert_eq!(id_of(&slot.waiting).as_deref(), Some("a"));
    assert!(
        slot.ends_unanswered_call(Some("a"), false),
        "not our call's"
    );
    assert!(!slot.ends_unanswered_call(Some("b"), false), "ours");

    let mut alone = CallSlot::default();
    assert!(!answer_the_waiting(&mut alone, invite("c")));
    assert_eq!(id_of(&alone.ringing).as_deref(), Some("c"));
    assert!(alone.waiting.is_none());
}

/// The first accepted: the second waits over the call, until its caller
/// gives up. Its end comes by its tag; the late one after it (its
/// conversation's) is a left call's, never the end of the call we're in.
#[test]
fn a_waiting_calls_events_are_its_own_until_its_end() {
    let now = std::time::Instant::now();
    let mut slot = two_ringing();
    slot.ringing = None;
    let (a, b) = (tag_of("a"), tag_of("b"));
    let event = |slot: &mut CallSlot, json: &str, tag: Option<&str>| {
        waiting_calls_event(slot, json, tag, now)
    };
    // The call's own, and an untagged one, go on to their handlers.
    let end_a = end_of("a", "call/end/");
    assert_eq!(event(&mut slot, &end_a, Some(&a)), WaitingEvent::Other);
    assert_eq!(event(&mut slot, "{}", None), WaitingEvent::Other);
    // Its roster is kept for its answer, and not shown.
    let roster = json!({"callAgentPath": "conversation/rosterUpdate/", "callTag": b, "body": {}});
    let roster = roster.to_string();
    assert_eq!(event(&mut slot, &roster, Some(&b)), WaitingEvent::Its);
    assert_eq!(slot.early_rosters.len(), 1);
    // So is a recording that asks for our agreement (TASK-1200).
    let asks = json!({"callAgentPath": "conversation/conversationUpdate/", "callTag": b,
        "meetingDetails": {"recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true, "consentActivelyRequired": true}}});
    let asks = asks.to_string();
    assert_eq!(event(&mut slot, &asks, Some(&b)), WaitingEvent::Its);
    assert_eq!(early_consent_for(&mut slot, Some(&b)).len(), 1, "its own");
    assert_eq!(id_of(&slot.waiting).as_deref(), Some("b"), "it waits on");

    let end_b = end_of("b", "call/end/");
    assert_eq!(event(&mut slot, &end_b, Some(&b)), WaitingEvent::Ended);
    assert!(slot.waiting.is_none());
    let late = end_of("b", "conversation/conversationEnd/");
    assert_eq!(event(&mut slot, &late, Some(&b)), WaitingEvent::Other);
    assert!(slot.is_left_call_event(Some(&b)), "dropped before the ends");
    // With none waiting an untagged event isn't the waiting call's.
    assert_eq!(event(&mut slot, "{}", None), WaitingEvent::Other);
}

/// Each call rings for its own time, whichever of the two it is by then.
#[test]
fn each_call_rings_out_on_its_own() {
    let mut slot = two_ringing();
    let b = key_of(&slot.waiting);
    assert_eq!(rang_out(&mut slot, b), Some(RangOut::Waiting));
    assert_eq!(
        id_of(&slot.ringing).as_deref(),
        Some("a"),
        "the first rings on"
    );
    assert_eq!(rang_out(&mut slot, b), None, "gone already");
    assert!(slot.is_left_call_event(Some(&tag_of("b"))));

    let mut slot = two_ringing();
    let (a, b) = (key_of(&slot.ringing), key_of(&slot.waiting));
    assert_eq!(rang_out(&mut slot, a), Some(RangOut::Ringing));
    assert!(ring_the_waiting(&mut slot, false));
    assert_eq!(rang_out(&mut slot, b), Some(RangOut::Ringing));
    assert!(slot.ringing.is_none() && slot.waiting.is_none());
}

/// A call that rings again (its answer failed, its invitation came again)
/// has its events back.
#[test]
fn a_call_ringing_again_has_its_own_events() {
    let mut slot = CallSlot::default();
    slot.leave_rung(&invite("a"));
    slot.leave_rung(&invite("a"));
    assert_eq!((slot.left_calls.len(), slot.left_tags.len()), (1, 1));
    slot.rings_now(&invite("a"));
    assert!(slot.left_calls.is_empty() && slot.left_tags.is_empty());
    // Only the newest few are kept.
    for i in 0..40 {
        slot.leave_rung(&invite(&format!("c{i}")));
    }
    assert_eq!((slot.left_calls.len(), slot.left_tags.len()), (16, 16));
    assert!(call_end_logic::moved_out_ended(&slot, "c39"));
    // An invitation without a call id is known by its tag alone (made from
    // its link); with neither there's nothing to note.
    let mut nameless = CallSlot::default();
    nameless.leave_rung(&invite(""));
    assert!(nameless.left_calls.is_empty());
    assert!(nameless.is_left_call_event(Some(&tag_of(""))));
    let mut none = CallSlot::default();
    none.leave(Some(String::new()), None);
    assert!(none.left_calls.is_empty() && none.left_tags.is_empty());
}

/// The early attach finds its call wherever it rings by then.
#[test]
fn a_rung_call_is_found_ringing_or_waiting() {
    let mut slot = two_ringing();
    for (key, id) in [(key_of(&slot.ringing), "a"), (key_of(&slot.waiting), "b")] {
        let found = rung_mut(&mut slot, key).and_then(|c| c.call_id());
        assert_eq!(found.as_deref(), Some(id));
    }
    assert!(rung_mut(&mut slot, invite("a").invite_key()).is_none());
}

/// A consult, placed or on, keeps the window from turning to a waiting
/// call.
#[test]
fn a_consult_keeps_the_window_on_the_call() {
    assert_eq!(switch_blocked(&CallSlot::default()), None);
    let (tx, _rx) = tokio::sync::oneshot::channel();
    let placing = CallSlot {
        cancel_consult: Some(tx),
        ..Default::default()
    };
    assert_eq!(switch_blocked(&placing), Some("a consult call"));
    let on = CallSlot {
        consult_state: Consult::Connected {
            target: Person {
                mri: "8:orgid:c".into(),
                name: "C".into(),
            },
        },
        ..Default::default()
    };
    assert_eq!(switch_blocked(&on), Some("a consult call"));
}

/// A merge still out, or the call shown being transferred, keeps an
/// accepted waiting call ringing and a held call held (their outcomes are
/// the call shown's).
#[test]
fn a_merge_or_transfer_still_out_keeps_the_window_on_the_call() {
    let mut slot = CallSlot::default();
    assert_eq!(accept_blocked(&slot, false), None);
    assert_eq!(accept_blocked(&slot, true), Some("a transfer"));
    begin_merge(&mut slot, "8:orgid:aaa".into(), None, "B, A".into(), None);
    assert_eq!(accept_blocked(&slot, false), Some("a merge"));
    let (tx, _rx) = tokio::sync::oneshot::channel();
    slot.cancel_consult = Some(tx);
    assert_eq!(accept_blocked(&slot, false), Some("a consult call"));
}

/// Accepting: the service's hold goes out first only for a 1:1 call that
/// can switch; a switch that didn't happen takes it back, unless a
/// consult now needs the call held; the first call changing stops it.
#[test]
fn accepting_holds_the_first_call_and_takes_the_hold_back() {
    assert!(holds_first(false, true, true, false));
    assert!(!holds_first(true, true, true, false), "blocked");
    assert!(
        !holds_first(false, false, true, false),
        "not waiting any more"
    );
    assert!(!holds_first(false, true, false, false), "no first call");
    assert!(
        !holds_first(false, true, true, true),
        "a meeting's hold is local"
    );
    let a = Some("a".to_string());
    assert!(!first_changed(&a, &a));
    assert!(!first_changed(&None, &a), "it ended: answered as any call");
    assert!(first_changed(&Some("b".into()), &a));
    assert!(first_changed(&a, &None));
    assert!(undoes_hold(true, &Consult::Idle));
    assert!(!undoes_hold(false, &Consult::Idle));
    let placing = Consult::Placing {
        target: Person {
            mri: "8:orgid:c".into(),
            name: "C".into(),
        },
    };
    assert!(!undoes_hold(true, &placing));
}

/// The waiting call's end takes it out; another call's isn't call
/// waiting's.
#[test]
fn the_waiting_calls_end_takes_it_out() {
    let mut slot = CallSlot {
        waiting: Some(invite("w1")),
        ..Default::default()
    };
    assert_eq!(
        ended_call(&mut slot, Some("other"), None, None),
        Ended::Other
    );
    assert!(slot.waiting.is_some());
    assert_eq!(
        ended_call(&mut slot, Some("w1"), None, None),
        Ended::Waiting
    );
    assert!(slot.waiting.is_none());
    assert_eq!(ended_call(&mut slot, None, None, None), Ended::Other);
}

/// Just after going back to the held call, an untagged end with no call
/// id is the second call's, unless the held call's other side sent it.
#[test]
fn the_second_calls_late_end_is_its_own() {
    let back = |secs_ago: u64, call: Option<&str>, peer: &str| Restored {
        at: std::time::Instant::now() - std::time::Duration::from_secs(secs_ago),
        call: call.map(str::to_string),
        peer: peer.into(),
    };
    let held = Some("held".to_string());
    let r = back(1, Some("held"), "8:orgid:aaa");
    assert!(second_calls_end(
        Some(&r),
        held.clone(),
        None,
        Some("8:orgid:me")
    ));
    assert!(second_calls_end(Some(&r), held.clone(), None, None));
    assert!(
        !second_calls_end(Some(&r), held.clone(), None, Some("8:orgid:AAA")),
        "they hung up the held call"
    );
    assert!(
        !second_calls_end(Some(&r), held.clone(), Some("tag"), None),
        "tagged"
    );
    assert!(
        !second_calls_end(Some(&r), Some("another".into()), None, None),
        "the call changed"
    );
    assert!(!second_calls_end(None, held.clone(), None, None));
    let late = back(SECOND_CALL_ENDS.as_secs() + 1, Some("held"), "8:orgid:aaa");
    assert!(
        !second_calls_end(Some(&late), held.clone(), None, None),
        "too late"
    );
    let no_id = back(1, None, "8:orgid:aaa");
    assert!(!second_calls_end(Some(&no_id), None, None, None));
    let no_peer = back(1, Some("held"), "");
    assert!(second_calls_end(
        Some(&no_peer),
        held,
        None,
        Some("8:orgid:aaa")
    ));
}

#[test]
fn the_held_calls_events_are_told_by_tag_then_call_id() {
    let meeting = Owner {
        tag: Some("held-tag".into()),
        call_id: Some("held-call".into()),
        ..Default::default()
    };
    let roster = json!({"callAgentPath": "conversation/rosterUpdate"});
    // A tag decides alone, a call id too.
    assert!(owns(&meeting, &roster, Some("held-tag")));
    assert!(!owns(&meeting, &roster, Some("shown-tag")));
    let with_id = json!({"body": {"debugContent": {"callId": "held-call"}}});
    assert!(owns(&meeting, &with_id, None));
    let other_id = json!({"body": {"debugContent": {"callId": "shown-call"}}});
    assert!(!owns(&meeting, &other_id, None));
    let top_id = json!({"debugContent": {"callId": "held-call"}});
    assert_eq!(event_call_id(&top_id), Some("held-call"));
    assert!(owns(&meeting, &top_id, None));
    // Untagged with no call id: nothing of a held meeting's, its recording
    // consent neither. It could be the call shown's, an answered one's too,
    // which was then neither muted nor asked; so could the roster of its
    // attach, which has an agreement in it when someone there agreed.
    let consent = json!({"recordingConsentDetails": {}});
    assert!(!owns(&meeting, &consent, None));
    assert!(!owns(&meeting, &roster, None));
    let agreed = json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": {
        "8:orgid:ada": {"publishedStates": [{"stateType": "consentToRecording"}]},
    }}});
    assert!(is_consent_event(&agreed.to_string()));
    assert!(!owns(&meeting, &agreed, None));
    for c in [
        "recordingConsentDetails",
        "meetingCapability",
        "ConsentToRecording",
    ] {
        assert!(is_consent_event(c), "{c}");
    }
    assert!(!is_consent_event("conversation/rosterUpdate"));
}

#[test]
fn a_held_answered_calls_untagged_events_are_told_by_its_other_side() {
    let call = Owner {
        call_id: Some("held-call".into()),
        answered_peer: Some("8:orgid:AAA".into()),
        ..Default::default()
    };
    let end = |sender: &str| {
        json!({
            "callAgentPath": "conversation/conversationEnd",
            "body": {"code": 0, "callControllerTransactionEnd": {"sender": {"id": sender}}}
        })
    };
    assert!(
        owns(&call, &end("8:orgid:aaa"), None),
        "they hung up the held call"
    );
    assert!(
        !owns(&call, &end("8:orgid:me"), None),
        "the second call's end is ours"
    );
    let consent = json!({"recordingConsentDetails": {}});
    assert!(!owns(&call, &consent, None), "a 1:1 call has no consent");
    // A roster update naming only them (and the mixer's bots) is the held
    // call's; one naming anyone else, or nobody, isn't.
    let update = |p: serde_json::Value| json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": p}});
    let theirs = update(json!({
        "8:orgid:aaa": {"state": "active"},
        "28:bot": {"state": "active"},
    }));
    assert!(owns(&call, &theirs, None));
    let others = update(json!({
        "8:orgid:aaa": {"state": "active"},
        "8:orgid:bbb": {"state": "active"},
    }));
    assert!(!owns(&call, &others, None));
    let bots = update(json!({"28:bot": {"state": "active"}}));
    assert!(!owns(&call, &bots, None));
    let no_oid = Owner {
        answered_peer: Some("8:orgid:".into()),
        ..Default::default()
    };
    assert!(!owns(&no_oid, &theirs, None));
}

/// Two calls with the same person (their Teams on two devices): a held
/// answered call with its own callback tag (TASK-0661) owns only its
/// tagged events, not the other call's; untagged ones (a non-forked
/// answer's) are still told by its other side.
#[test]
fn a_tagged_held_answered_call_owns_only_its_own_events() {
    let held = Owner {
        tag: Some("aaaaaaaaaaaa".into()),
        call_id: Some("held-call".into()),
        answered_peer: Some("8:orgid:AAA".into()),
    };
    let theirs = json!({
        "callAgentPath": "conversation/conversationEnd",
        "body": {"code": 0, "callControllerTransactionEnd": {"sender": {"id": "8:orgid:aaa"}}}
    });
    assert!(owns(&held, &theirs, Some("aaaaaaaaaaaa")));
    assert!(
        !owns(&held, &theirs, Some("bbbbbbbbbbbb")),
        "the other call with the same person"
    );
    assert!(owns(&held, &theirs, None), "untagged: by its other side");
}

/// A held call's content sharing waits for the way back.
#[test]
fn a_held_calls_content_sharing_is_kept() {
    assert!(is_content_event(
        r#"{"callAgentPath":"conversation/addModality"}"#
    ));
    assert!(is_content_event(
        r#"{"callAgentPath":"conversation/contentSharing/x"}"#
    ));
    assert!(!is_content_event(
        r#"{"callAgentPath":"conversation/rosterUpdate"}"#
    ));
}

/// A meeting held for a call taken meanwhile: that call starts with an
/// empty roster (TASK-1125), and the meeting's own roster comes back with
/// it whole when it's resumed.
#[test]
fn a_held_meetings_roster_comes_back_after_a_call_that_started_empty() {
    let r = roster(json!({
        "8:orgid:aaa": {"state": "active", "endpoints": {"e": {"call": {"mediaStreams": []}}}},
        "8:orgid:bbb": {"state": "active"},
    }));
    // Held: the meeting's roster goes with it (its Ui); the window's is the
    // new call's, empty.
    let held = r.clone();
    let mut window = r.clone();
    assert_eq!(
        crate::backend::calling_logic::fresh_call_roster(&mut window),
        "[]"
    );
    assert!(window.is_empty());
    // Resumed: the meeting's own, as it was.
    let (back, peer) = held_roster(held, "8:orgid:x", true);
    assert_eq!(back, r);
    assert!(peer.is_none());
}

/// A meeting comes back with its roster; a 1:1 call with none, but its
/// other side's mixer entry (when it named their streams) asked for again.
#[test]
fn the_held_calls_roster_comes_back() {
    let r = roster(json!({
        "8:orgid:aaa": {"state": "active", "endpoints": {"e": {"call": {"mediaStreams": []}}}},
        "8:orgid:bbb": {"state": "active", "publishedStates": [
            {"stateId": "h1", "stateType": "raiseHands", "typeRank": 1}]},
    }));
    let (kept, peer) = held_roster(r.clone(), "8:orgid:x", true);
    assert_eq!((kept.len(), peer), (2, None));
    let (kept, peer) = held_roster(r.clone(), "8:orgid:aaa", false);
    assert!(kept.is_empty());
    assert_eq!(peer.map(|p| p.id), Some("8:orgid:aaa".to_string()));
    let (_, peer) = held_roster(r.clone(), "8:orgid:bbb", false);
    assert!(peer.is_none(), "their streams weren't named");
    let (_, peer) = held_roster(r.clone(), "", false);
    assert!(peer.is_none());
    assert!(hand_raised(&r, "8:ORGID:BBB"));
    assert!(!hand_raised(&r, "8:orgid:aaa"));
    assert!(!hand_raised(&[], "8:orgid:bbb"));
}
