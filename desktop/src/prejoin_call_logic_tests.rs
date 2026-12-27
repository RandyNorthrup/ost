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
