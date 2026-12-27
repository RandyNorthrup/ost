// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The pre-join's preheated call (prejoin_call_logic.rs, TASK-0943.07).

use super::*;
use serde_json::{Value, json};

/// A meeting's details with this capability, and its invitation (which a
/// meeting that holds us in its lobby doesn't give).
fn details(capability: Value, invited: bool) -> Value {
    let mut d = json!({
        "meetingCapability": capability,
        "pstnDetails": { "acpMcuInfo": {} },
    });
    if invited {
        d["invitation"] = json!({ "content": "" });
    }
    json!({ "meetingDetails": d })
}

/// Dialling in and out allowed: Phone audio is offered.
fn phone_on() -> Value {
    details(
        json!({ "allowPstnConferencing": true, "pstnConferencingDialOutType": "Everyone" }),
        true,
    )
}

/// Dialling in allowed, the meeting calls no phones: no Phone audio.
fn no_dial_out() -> Value {
    details(
        json!({ "allowPstnConferencing": true, "pstnConferencingDialOutType": "Disabled" }),
        true,
    )
}

/// The organizer's policy forbids both.
fn forbidden() -> Value {
    details(
        json!({ "allowPstnConferencing": false, "pstnConferencingDialOutType": "Disabled" }),
        true,
    )
}

/// `d` as a conversation update of the preheated call brings it.
fn update(d: &Value) -> Value {
    json!({ "callTag": "tag-1", "body": { "conversationUpdate": d } })
}

/// The join's answer settles it when its details can tell, either way.
#[test]
fn the_joins_answer_decides_phone_audio() {
    for (details, available) in [(phone_on(), true), (no_dial_out(), false)] {
        let mut phone = PhoneChoice::default();
        assert!(!phone.decided(), "nothing known yet");
        phone.answered(&details);
        assert!(!phone.decided(), "kept, not yet decided from");
        assert_eq!(phone.settle(), Some(available), "{details}");
        assert!(phone.decided());
    }
}

/// Without details (the join failed, or its answer had none) nothing is
/// told until the wait is over; then Phone audio isn't offered.
#[test]
fn without_details_phone_audio_waits_and_is_then_not_offered() {
    let mut phone = PhoneChoice::default();
    assert_eq!(phone.settle(), None);
    assert!(!phone.decided(), "still waiting");
    assert!(!phone.fall_back());
    assert!(phone.decided());
}

/// Held in the lobby the details have no invitation: they can't tell, and
/// the wait's end goes by whether the meeting allows PSTN conferencing.
#[test]
fn details_that_cannot_tell_leave_it_to_the_fallback() {
    for allowed in [true, false] {
        let mut phone = PhoneChoice::default();
        phone.answered(&details(
            json!({ "allowPstnConferencing": allowed, "pstnConferencingDialOutType": "Everyone" }),
            false,
        ));
        assert_eq!(phone.settle(), None, "no invitation");
        assert!(!phone.decided());
        assert_eq!(phone.fall_back(), allowed);
    }
}

/// Phone audio the policy forbids is never offered: the details alone
/// don't settle it (Teams waits for ones that may), the fallback refuses.
#[test]
fn phone_audio_the_policy_forbids_is_not_offered() {
    let mut phone = PhoneChoice::default();
    phone.answered(&forbidden());
    assert_eq!(phone.settle(), None);
    assert_eq!(phone.updated(update(&forbidden())), None);
    assert!(!phone.fall_back(), "forbidden by the meeting's policy");
}

/// An update's details take the place of the answer's: they settle what
/// those couldn't, and the fallback goes by them.
#[test]
fn an_updates_details_are_the_latest() {
    let lobby = details(json!({ "allowPstnConferencing": true }), false);
    let mut phone = PhoneChoice::default();
    phone.answered(&lobby);
    assert_eq!(phone.settle(), None);
    assert_eq!(phone.updated(update(&phone_on())), Some(true));
    assert!(phone.decided());

    let mut phone = PhoneChoice::default();
    phone.answered(&lobby);
    assert_eq!(phone.updated(update(&forbidden())), None);
    assert!(!phone.fall_back(), "the answer allowed it, the update not");
}

/// An update without details (a roster's) neither settles it nor takes the
/// place of the details known.
#[test]
fn an_update_without_details_changes_nothing() {
    let mut phone = PhoneChoice::default();
    phone.answered(&details(json!({ "allowPstnConferencing": true }), false));
    let roster = json!({ "callTag": "tag-1", "body": { "participants": {} } });
    assert_eq!(phone.updated(roster), None);
    assert!(!phone.decided());
    assert!(phone.fall_back(), "still by the answer's details");
}

/// Details that come again, or others after it was decided (from details
/// or by the fallback), tell the window nothing more.
#[test]
fn phone_audio_is_decided_once() {
    let mut phone = PhoneChoice::default();
    assert_eq!(phone.updated(update(&phone_on())), Some(true));
    assert_eq!(phone.updated(update(&phone_on())), None, "the same again");
    assert_eq!(phone.updated(update(&no_dial_out())), None, "others");
    phone.answered(&phone_on());
    assert_eq!(phone.settle(), None, "the join's answer after an update");

    let mut phone = PhoneChoice::default();
    assert!(!phone.fall_back());
    assert_eq!(phone.updated(update(&phone_on())), None, "too late");
    assert!(phone.decided());
}

/// A preheat being placed, as preheat_for_prejoin puts it in the slot.
fn placing(tag: &str) -> Preheat {
    Preheat {
        url: "https://teams.example/meet/1".into(),
        tag: tag.into(),
        call: None,
        cancel: Some(tokio::sync::oneshot::channel().0),
        stop: Default::default(),
        breakout: None,
        joining: false,
        early: Vec::new(),
    }
}

fn slot_with(preheat: Preheat) -> CallSlot {
    CallSlot {
        preheat: Some(preheat),
        ..Default::default()
    }
}

/// What the watcher learns is told only while the pre-join it was learned
/// for is open and has this very call.
#[test]
fn a_closed_or_newer_pre_join_is_told_nothing() {
    let slot = slot_with(placing("tag-1"));
    assert!(is_ours(&slot, true, "tag-1"));
    assert!(!is_ours(&slot, false, "tag-1"), "another page opened since");
    assert!(!is_ours(&slot, true, "tag-0"), "the slot has a newer call");
    let closed = CallSlot::default();
    assert!(!is_ours(&closed, true, "tag-1"), "closed, or joined");
}

/// Join now while the call is still being placed waits for it: it stays
/// the pre-join's until Join now takes it out of the slot.
#[test]
fn join_now_waiting_for_the_call_keeps_it_the_pre_joins() {
    let mut slot = slot_with(Preheat {
        joining: true,
        ..placing("tag-1")
    });
    assert!(is_ours(&slot, true, "tag-1"));
    let _joined = slot.preheat.take();
    assert!(!is_ours(&slot, true, "tag-1"));
}

/// Another meeting's details, or an event of no call of ours, don't reach
/// the decision; this call's do, as they came.
#[test]
fn only_the_preheated_calls_own_events_count() {
    let own = update(&phone_on());
    assert_eq!(own_event(&own.to_string(), "tag-1"), Some(own.clone()));
    assert_eq!(own_event(&own.to_string(), "tag-2"), None, "another's");
    let mut untagged = own.clone();
    untagged["callTag"] = Value::Null;
    assert_eq!(own_event(&untagged.to_string(), "tag-1"), None);
    let mut number = own;
    number["callTag"] = json!(1);
    assert_eq!(own_event(&number.to_string(), "1"), None);
    assert_eq!(own_event("not JSON", "tag-1"), None);
}

/// The meeting's answer is kept while the pre-join is open; one that comes
/// after it was closed is left, not dropped, and a failure nobody waits
/// for ends the watcher.
#[test]
fn an_answer_after_the_pre_join_was_closed_is_left() {
    type A = Answer<&'static str, &'static str>;
    let up: Result<&str, &str> = Ok("call");
    let failed: Result<&str, &str> = Err("no answer");
    assert_eq!(answer(up, true), A::Preheated("call"));
    assert_eq!(answer(up, false), A::Withdrawn("call"));
    assert_eq!(answer(failed, true), A::Failed("no answer"));
    assert_eq!(answer(failed, false), A::Nothing);
}

/// Join now pressed while the call is being placed: the answer is kept for
/// it to promote, though the window closed with Join now.
#[test]
fn an_answer_join_now_waits_for_is_kept() {
    let slot = slot_with(Preheat {
        joining: true,
        ..placing("tag-1")
    });
    let kept = answer(Ok::<_, ()>("call"), is_ours(&slot, true, "tag-1"));
    assert_eq!(kept, Answer::Preheated("call"));
}

/// A call that couldn't be placed isn't waited for: Join now waits while
/// `cancel` is there. Another pre-join's is left as it is.
#[test]
fn a_call_that_could_not_be_placed_is_not_waited_for() {
    let mut slot = slot_with(placing("tag-1"));
    placing_failed(&mut slot, "tag-0");
    let waits = |slot: &CallSlot| slot.preheat.as_ref().map(|p| p.cancel.is_some());
    assert_eq!(waits(&slot), Some(true), "another call's failure");
    placing_failed(&mut slot, "tag-1");
    assert_eq!(waits(&slot), Some(false), "the pre-join itself stays");
    let mut closed = CallSlot::default();
    placing_failed(&mut closed, "tag-1");
    assert!(closed.preheat.is_none());
}
