// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A conversation's update: what it changes for the call shown
//! (conversation_update_logic.rs, TASK-0943.01), on calls with no media over
//! the engine's local test server.

use super::*;
use serde_json::{Value, json};
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;

/// The slot with a joined meeting.
fn placed() -> CallSlot {
    CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    }
}

/// The slot with an answered call in a conversation (its tag:
/// "a1b2c3d4e5f6").
fn answered() -> CallSlot {
    CallSlot {
        active: Some(ActiveCall::answered_for_tests(
            json!({ "updateEndpointState": test_call::l("updateEndpointState") }),
        )),
        ..Default::default()
    }
}

/// A conversationUpdate event with `body`.
fn update(body: Value) -> Value {
    json!({ "callAgentPath": "conversation/conversationUpdate/", "body": body })
}

fn meeting(details: Value) -> Value {
    update(json!({ "meetingDetails": details }))
}

fn capability(cap: Value) -> Value {
    meeting(json!({ "meetingCapability": cap }))
}

#[test]
fn only_events_that_may_carry_the_conversation_are_read() {
    for named in ["conversationUpdate", "meetingCapability", "layoutDetails"] {
        assert!(is_update(&json!({ "body": { named: {} } }).to_string()));
    }
    assert!(is_update(&update(json!({})).to_string()));
    assert!(!is_update(
        &json!({ "callAgentPath": "conversation/rosterUpdate/", "body": {} }).to_string()
    ));
    assert!(!is_update(""));
}

/// Only an update says that a conversation is a group call: the same state
/// in another event (a join's answer) isn't taken from here.
#[test]
fn a_conversation_update_names_a_group_call() {
    let named = |v: Value| names_group_call(&v.to_string(), &v);
    let group = json!({ "state": { "conversationType": "groupCall" } });
    assert!(named(update(group.clone())));
    assert!(!named(
        json!({ "callAgentPath": "conversation/rosterUpdate/", "body": group })
    ));
    for other in [
        json!({ "state": { "conversationType": "meeting" } }),
        json!({ "state": { "conversationType": 7 } }),
        json!({ "state": {} }),
        json!({}),
    ] {
        assert!(!named(update(other.clone())), "{other}");
    }
}

/// A joined conversation is shown as a group call once, and a scheduled
/// meeting, a Meet now meeting and the test call never are.
#[test]
fn a_joined_chats_call_is_shown_as_a_group_call() {
    let joined = ShownAs {
        meeting: true,
        ..Default::default()
    };
    assert!(joined.becomes_group_call());
    for (why, shown) in [
        ("a 1:1 call, or none", ShownAs::default()),
        (
            "one already",
            ShownAs {
                group: true,
                ..joined
            },
        ),
        (
            "a scheduled meeting",
            ShownAs {
                scheduled: true,
                ..joined
            },
        ),
        (
            "a Meet now meeting",
            ShownAs {
                adhoc_meeting: true,
                ..joined
            },
        ),
        (
            "the test call",
            ShownAs {
                test: true,
                ..joined
            },
        ),
    ] {
        assert!(!shown.becomes_group_call(), "{why}");
    }
    // The call ended before the window came to it: no call is shown.
    assert!(!ShownAs::now().becomes_group_call());
}

/// A third person invited into a 1:1 call makes it a group call while it is
/// connected; a call that ended meanwhile, or is a group call already,
/// stays as it is.
#[test]
fn only_a_connected_one_to_one_call_escalates() {
    assert!(one_to_one_escalates(false, "connected"));
    assert!(!one_to_one_escalates(true, "connected"));
    for state in ["", "ended", "connecting", "ringing", "Connected"] {
        assert!(!one_to_one_escalates(false, state), "{state}");
    }
}

#[test]
fn a_lock_or_a_restriction_is_told_once() {
    let _server = MockServer::start();
    let mut slot = placed();
    let locked = capability(json!({ "lockMeeting": true, "attendeeRestrictions": 5 }));
    let cap = capability_changed(&mut slot, &locked).expect("the meeting was locked");
    assert!(cap.locked);
    assert_eq!(cap.attendee_restrictions, 5);
    assert_eq!(slot.outgoing.as_ref().unwrap().capability(), cap);
    assert_eq!(capability_changed(&mut slot, &locked), None, "told again");
    let cap = capability_changed(&mut slot, &capability(json!({ "lockMeeting": false })))
        .expect("unlocked again");
    assert!(!cap.locked);
    assert_eq!(cap.attendee_restrictions, 0);
}

/// A meeting that called us in is told the same way (Codex on #1131): its
/// own updates by its callback tag, none for a 1:1 call.
#[test]
fn an_answered_meetings_capability_is_told_as_a_joined_ones() {
    let mut slot = answered();
    let hide = |tag: &str| {
        let mut v = capability(json!({ "maskIdentitiesForRole": "Attendee" }));
        v["callTag"] = tag.into();
        v
    };
    let own = "a1b2c3d4e5f6";
    assert_eq!(capability_changed(&mut slot, &hide(own)), None, "1:1");
    slot.active = slot
        .active
        .take()
        .map(|c| c.into_meeting_for_tests("19:meeting_Zm9v@thread.v2"));
    assert_eq!(capability_changed(&mut slot, &hide("0f3a9b2c4d5e")), None);
    let cap = capability_changed(&mut slot, &hide(own)).expect("names are hidden now");
    assert!(cap.mask_identities);
    assert_eq!(
        capability_changed(&mut slot, &hide(own)),
        None,
        "told again"
    );
    // A joined call in the slot takes its own, never the answered one's.
    let _server = MockServer::start();
    slot.outgoing = placed().outgoing;
    let lock = capability(json!({ "lockMeeting": true }));
    assert!(capability_changed(&mut slot, &lock).unwrap().locked);
    assert!(!slot.active.unwrap().capability().unwrap().locked);
}

/// A meeting that hides attendees' names goes on hiding them while an
/// update says nothing of it, and shows them only when one says so.
#[test]
fn an_update_that_says_nothing_of_hidden_names_keeps_them_hidden() {
    let _server = MockServer::start();
    let mut slot = placed();
    let hide = capability(json!({ "maskIdentitiesForRole": "Attendee" }));
    assert!(
        capability_changed(&mut slot, &hide)
            .expect("names are hidden now")
            .mask_identities
    );
    let cap = capability_changed(&mut slot, &capability(json!({ "lockMeeting": true })))
        .expect("the lock changed");
    assert!(cap.locked);
    assert!(
        cap.mask_identities,
        "the lock's update unmasked the meeting"
    );
    let shown = capability(json!({ "lockMeeting": true, "maskIdentitiesForRole": null }));
    assert!(
        !capability_changed(&mut slot, &shown)
            .expect("names are shown now")
            .mask_identities
    );
}

/// What a conversation says when it's asked after lost updates is noted on
/// its own call, shown or the main meeting held, told by its id or (a
/// keep-alive's answer) by its tag; an answer that says nothing of hiding
/// names, or none, leaves that open (TASK-1221).
#[test]
fn a_conversations_answer_is_noted_on_its_own_call() {
    use teams_cli::calling::after_loss::{losses, note_loss};
    /// Whether the call is the one shown, whether the answer changed it,
    /// and whether its word on hiding names is known then.
    fn heard(
        slot: &mut CallSlot,
        key: &str,
        key_of: fn(&OutgoingCall) -> &str,
        reply: Option<&Value>,
        asked: u64,
    ) -> Option<(bool, bool, bool)> {
        links_answer(slot, key, key_of, reply, asked)
            .map(|(c, shown, changed)| (shown, changed, c.after_loss().word_known(asked)))
    }
    let _server = MockServer::start();
    let hides = json!({ "meetingDetails": { "meetingCapability": {
        "maskIdentitiesForRole": "Attendee" } } });
    let silent = json!({ "links": {} });
    let mut shown = placed();
    let mut held = CallSlot {
        held_main: Some((test_call::call(), QString::default(), QString::default())),
        ..Default::default()
    };
    note_loss();
    let asked = losses();
    let (id, tag) = (OutgoingCall::call_id, OutgoingCall::call_tag);
    let tagged = test_call::call().call_tag().to_string();
    assert_eq!(heard(&mut shown, "nobody", tag, Some(&hides), asked), None);
    let open = Some((true, false, false));
    assert_eq!(heard(&mut shown, test_call::CALL_ID, id, None, asked), open);
    assert_eq!(heard(&mut shown, &tagged, tag, Some(&silent), asked), open);
    assert_eq!(
        heard(&mut shown, &tagged, tag, Some(&hides), asked),
        Some((true, true, true))
    );
    assert!(
        shown
            .outgoing
            .as_ref()
            .unwrap()
            .capability()
            .mask_identities
    );
    assert_eq!(
        heard(&mut held, test_call::CALL_ID, id, Some(&hides), asked),
        Some((false, true, true))
    );
    assert!(
        held.held_main
            .as_ref()
            .unwrap()
            .0
            .capability()
            .mask_identities
    );
}

/// A loss is asked about once for the call shown. When that call isn't
/// shown as its question comes up (or has waited too long for its turn),
/// nobody was asked: the loss is still unasked once the call is shown again
/// (TASK-1221).
#[test]
fn a_loss_is_still_unasked_for_a_call_not_shown_as_its_question_came_up() {
    use teams_cli::calling::after_loss::{losses, note_loss};
    let _server = MockServer::start();
    let id = test_call::CALL_ID;
    let mut shown = placed();
    note_loss();
    let lost = losses();
    let mut last = AskedLast::new();
    assert!(last.unasked(id, lost) && !last.unasked(id, lost));
    // Shown as it comes up: asked, and not a second time.
    assert!(!meeting_known(&shown, id, lost, &mut last));
    assert!(not_asked_in_time(&mut shown, id, lost, &mut last).is_some());
    assert!(last.is(id, lost) && !last.unasked(id, lost));
    // Another call is shown, or none: unasked again, either way.
    let mut none = CallSlot::default();
    assert!(meeting_known(&none, id, lost, &mut last), "nothing to ask");
    assert!(!last.is(id, lost) && last.unasked(id, lost));
    assert!(not_asked_in_time(&mut none, id, lost, &mut last).is_none());
    assert!(last.unasked(id, lost));
    // (What was asked for another call stands.)
    assert!(meeting_known(&none, "someone-else", lost, &mut last));
    assert!(!last.unasked(id, lost) && last.unasked(id, lost + 1));
}

/// The unmute link goes and comes back; an update without links, a broken
/// one and an address that isn't the service's say so too, or nothing.
#[test]
fn a_joined_meetings_unmute_link_follows_its_updates() {
    let _server = MockServer::start();
    let mut slot = placed();
    let links = |unmute: Value| update(json!({ "links": { "unmute": unmute } }));
    let link = Value::from(test_call::l("unmute"));
    assert_eq!(
        placed_unmute_link(&mut slot, &links(link.clone())),
        None,
        "the link it has"
    );
    assert_eq!(placed_unmute_link(&mut slot, &update(json!({}))), None);
    assert_eq!(
        placed_unmute_link(&mut slot, &update(json!({ "links": 7 }))),
        None
    );
    assert_eq!(
        placed_unmute_link(&mut slot, &update(json!({ "links": {} }))),
        Some(false),
        "attendees' mics were turned off"
    );
    assert_eq!(
        placed_unmute_link(&mut slot, &links(link.clone())),
        Some(true)
    );
    assert_eq!(
        placed_unmute_link(&mut slot, &links("https://example.com/unmute".into())),
        Some(false),
        "our token goes only to the service"
    );
    // The answered call's step leaves a joined meeting alone.
    assert_eq!(answered_unmute_link(&mut slot, &links(link)), None);
    assert!(!slot.outgoing.as_ref().unwrap().can_ask_unmute());
}

/// An answered call takes its own updates only: one that carries another
/// call's tag changes nothing.
#[test]
fn an_answered_calls_unmute_link_is_its_own() {
    let _server = MockServer::start();
    let mut slot = answered();
    let from = |tag: Option<&str>, links: Value| {
        let mut v = update(json!({ "links": links }));
        if let Some(tag) = tag {
            v["callTag"] = tag.into();
        }
        v
    };
    let given = json!({ "unmute": test_call::l("unmute") });
    let another = from(Some("another-call"), given.clone());
    assert_eq!(answered_unmute_link(&mut slot, &another), None);
    assert!(!slot.active.as_ref().unwrap().can_ask_unmute());
    let own = from(Some("a1b2c3d4e5f6"), given);
    assert_eq!(answered_unmute_link(&mut slot, &own), Some(true));
    assert_eq!(answered_unmute_link(&mut slot, &own), None, "told again");
    // (The joined meeting's step leaves an answered call alone.)
    let gone = from(None, json!({}));
    assert_eq!(placed_unmute_link(&mut slot, &gone), None);
    assert!(slot.active.as_ref().unwrap().can_ask_unmute());
    assert_eq!(answered_unmute_link(&mut slot, &gone), Some(false));
}

#[test]
fn interpreter_follows_the_meeting() {
    let _server = MockServer::start();
    let mut slot = placed();
    let on = meeting(json!({
        "meetingCapability": { "aiInterpretationEnabled": true },
        "meetingGroups": { "groups": { "languageGroup": [
            { "id": "g1", "label": "fr-fr" }, { "id": 7, "label": "de-de" }
        ] } },
    }));
    let m = interpretation_changed(&mut slot, &on).expect("Interpreter is on");
    assert!(m.enabled);
    assert_eq!(m.groups, [("g1".to_string(), "fr-fr".to_string())]);
    assert_eq!(interpretation_changed(&mut slot, &on), None, "told again");
    assert_eq!(interpretation_changed(&mut slot, &update(json!({}))), None);
    let off = capability(json!({ "aiInterpretationEnabled": false }));
    assert_eq!(
        interpretation_changed(&mut slot, &off),
        Some(MeetingState::default())
    );
}

/// The event's phase, and its layout, which comes on updates of its own:
/// one that says nothing of the layout keeps it.
#[test]
fn a_town_halls_phase_and_layout_are_told() {
    let _server = MockServer::start();
    let mut slot = placed();
    let live = |phase: &str| {
        capability(json!({
            "forceAttendeeStreaming": true, "meetingLiveState": { "phase": phase, "seqNum": 2 }
        }))
    };
    let e = event_changed(&mut slot, &live("live")).expect("it started");
    assert!(e.town_hall);
    assert_eq!((e.phase.as_str(), e.seq), ("live", 2));
    assert_eq!(event_changed(&mut slot, &live("live")), None, "told again");
    let layout = update(json!({ "layoutDetails": {
        "sequenceNumber": 3, "layout": { "kind": "SPOTLIGHT", "participants": [] }
    } }));
    let e = event_changed(&mut slot, &layout).expect("its layout changed");
    assert_eq!(e.phase, "live", "the layout's update ended the event");
    let kind = e.layout.kind.clone();
    assert_ne!(kind, LiveEvent::default().layout.kind);
    let e = event_changed(&mut slot, &live("ended")).expect("it ended");
    assert_eq!((e.phase.as_str(), e.layout.kind), ("ended", kind));
}

/// The log's line names who the call elected by id and status, from any of
/// the places the details come in; a missing or broken field is empty.
#[test]
fn collab_details_name_the_elected_and_count_the_resources() {
    let d = json!({ "collabDetails": {
        "resources": [{ "type": "notes" }, { "type": "other" }],
        "collabLeaders": [
            { "type": "notes", "participant": { "id": "8:orgid:a" }, "status": 1 },
            { "participant": 7 },
        ],
    } });
    let read = CollabDetails {
        resources: 2,
        leaders: vec!["notes:8:orgid:a:1".into(), "::null".into()],
    };
    for v in [
        meeting(d.clone()),
        json!({ "meetingDetails": d }),
        json!({ "conversationUpdate": { "meetingDetails": d } }),
    ] {
        assert_eq!(collab_details(&v), Some(read.clone()), "{v}");
    }
    let broken = json!({ "collabDetails": { "resources": "x", "collabLeaders": {} } });
    assert_eq!(
        collab_details(&meeting(broken)),
        Some(CollabDetails::default())
    );
    assert_eq!(collab_details(&meeting(json!({}))), None);
    assert_eq!(collab_details(&capability(json!({}))), None);
}

fn elected(id: &str, status: u64) -> Value {
    meeting(json!({ "collabDetails": { "collabLeaders": [
        { "type": "notes", "participant": { "id": id }, "status": status }
    ] } }))
}

/// The notes' link, once when it changes; only an https address counts.
#[test]
fn the_notes_link_is_told_when_it_changes() {
    let _server = MockServer::start();
    let mut slot = placed();
    let page = "https://example.com/notes";
    let shared = meeting(json!({ "collabDetails": { "resources": [
        { "type": "notes", "location": page }
    ] } }));
    assert_eq!(notes_changed(&mut slot, &shared), Some(page.to_string()));
    assert_eq!(notes_changed(&mut slot, &shared), None, "told again");
    let bad = meeting(json!({ "collabDetails": { "resources": [
        { "type": "notes", "location": "file:///etc/hosts" }
    ] } }));
    assert_eq!(notes_changed(&mut slot, &bad), None);
    // An election changes the notes too: their link is as it was.
    assert_eq!(
        notes_changed(&mut slot, &elected("8:orgid:other", 0)),
        Some(page.to_string())
    );
}

/// You acknowledge being elected (status 0), whatever the case of your id,
/// and only then: not once acknowledged, and not for someone else.
#[tokio::test]
async fn only_your_own_open_election_is_acknowledged() {
    let server = MockServer::start();
    server.sign_in();
    let states = test_call::l("updateMeetingStates");
    server.json("POST", &states, 200, json!({}));
    let me = test_call::me_mri();
    let mut slot = placed();
    assert!(notes_claim(&slot).is_none(), "nobody was elected");
    for (who, status) in [("8:orgid:other", 0), (me.as_str(), 1), (me.as_str(), 2)] {
        notes_changed(&mut slot, &elected(who, status)).expect("an election");
        assert!(notes_claim(&slot).is_none(), "{who} {status}");
    }
    notes_changed(&mut slot, &elected(&me.to_uppercase(), 0)).expect("an election");
    let claim = notes_claim(&slot).expect("we are elected");
    assert!(
        server.requests_to(&states).is_empty(),
        "sent under the lock"
    );
    claim.await.unwrap();
    let sent = server.requests_to(&states);
    assert_eq!(sent.len(), 1);
    let claimed = slot.outgoing.as_ref().unwrap().notes().claim();
    assert_eq!(sent[0].json()["meetingStates"], claimed);
}

fn dial_in() -> Value {
    json!({
        "meetingCapability": {
            "allowPstnConferencing": true, "pstnConferencingDialOutType": "Everyone"
        },
        "pstnDetails": { "acpMcuInfo": { "settings": {
            "tollNumber": "+15550100", "participantPasscode": "123456"
        } } },
    })
}

/// The dial-in the join gave stays while an update names none; the
/// capability is the newest.
#[test]
fn phone_audio_follows_the_meeting_and_keeps_its_dial_in() {
    let _server = MockServer::start();
    let mut slot = placed();
    let (p, dial) = phone_changed(&mut slot, &meeting(dial_in())).expect("phone audio is offered");
    assert!(p.available && p.dial_in && p.dial_out);
    assert_eq!(dial.as_ref().unwrap()["toll"], "+15550100");
    assert!(phone_changed(&mut slot, &meeting(dial_in())).is_none());
    let off = capability(json!({
        "allowPstnConferencing": true, "pstnConferencingDialOutType": "Disabled"
    }));
    let (p, kept) = phone_changed(&mut slot, &off).expect("calling out was turned off");
    assert!(!p.available && p.dial_in && !p.dial_out);
    assert_eq!(
        kept, dial,
        "the dial-in went with an update that names none"
    );
    assert!(phone_changed(&mut slot, &update(json!({}))).is_none());
}

/// The window's phone state (a "Call me" under way) isn't the meeting's to
/// change; a window with none yet, or a broken one, starts afresh.
#[test]
fn the_windows_phone_state_keeps_the_call_under_way() {
    let p = PhoneAudio {
        available: true,
        dial_in: false,
        dial_out: true,
    };
    let read = |s: String| serde_json::from_str::<Value>(&s).unwrap();
    let shown =
        json!({ "state": "calling", "number": "x", "available": false, "dial": { "toll": "old" } });
    assert_eq!(
        read(phone_shown(&shown.to_string(), p, None)),
        json!({ "state": "calling", "number": "x",
            "available": true, "dialIn": false, "dialOut": true, "dial": null })
    );
    let dial = json!({ "toll": "+15550100" });
    for none in ["", "{broken"] {
        assert_eq!(
            read(phone_shown(none, p, Some(dial.clone()))),
            json!({ "available": true, "dialIn": false, "dialOut": true, "dial": dial })
        );
    }
}

fn timer(seq: Value, state: &str, edited: &str) -> Value {
    update(
        json!({ "meetingStates": { "timer": { "sequenceNumber": seq, "value": {
        "lastEditTime": edited,
        "data": { "adhocTimer": {
            "state": state, "remainingDuration": 300_000,
            "sections": [{ "title": "", "originalDuration": 300_000 }],
            "pendingConsent": false, "consentRequested": false,
        } },
    } } } }),
    )
}

/// A timer is told once for each state of it; one without its sequence
/// number, or without data, isn't taken.
#[test]
fn the_meeting_timer_is_told_when_it_changes() {
    let _server = MockServer::start();
    let mut slot = placed();
    let at = "2026-01-01T00:00:00Z";
    let started = timer(json!(4), "InProgress", at);
    let t = timers_changed(&mut slot, &started).expect("someone started it");
    assert_eq!((t.sequence, t.adhoc.state()), (4, "InProgress"));
    assert_eq!(timers_changed(&mut slot, &started), None, "told again");
    for broken in [
        timer(Value::Null, "Cancelled", at),
        update(json!({ "meetingStates": { "timer": { "sequenceNumber": 5 } } })),
        update(json!({ "meetingStates": {} })),
    ] {
        assert_eq!(timers_changed(&mut slot, &broken), None, "{broken}");
    }
    let t = timers_changed(&mut slot, &timer(json!(5), "Cancelled", at)).expect("it was cancelled");
    assert_eq!((t.sequence, t.adhoc.state()), (5, "Cancelled"));
}

/// The skew is our clock's lead over the service's stamp; an update without
/// a stamp doesn't look at the clock and measures none.
#[test]
fn the_clocks_skew_comes_from_a_stamped_update_only() {
    let stamped = |stamp_ms| Timers {
        stamp_ms,
        ..Default::default()
    };
    assert_eq!(timer_skew(&stamped(Some(1_000)), || 1_250), Some(250));
    assert_eq!(timer_skew(&stamped(Some(1_000)), || 900), Some(-100));
    assert_eq!(
        timer_skew(&stamped(None), || panic!("the clock was read")),
        None
    );
}

/// An update for a call that ended meanwhile: no call in the slot takes it,
/// and none appears.
#[test]
fn an_update_after_the_call_ended_changes_nothing() {
    let mut slot = CallSlot::default();
    let mut details = dial_in();
    details["meetingCapability"]["lockMeeting"] = true.into();
    details["meetingCapability"]["aiInterpretationEnabled"] = true.into();
    details["meetingCapability"]["forceAttendeeStreaming"] = true.into();
    details["collabDetails"] = json!({ "collabLeaders": [
        { "type": "notes", "participant": { "id": test_call::me_mri() }, "status": 0 }
    ] });
    let mut v = timer(json!(1), "InProgress", "2026-01-01T00:00:00Z");
    v["body"]["meetingDetails"] = details;
    v["body"]["links"] = json!({ "unmute": test_call::l("unmute") });
    // (It would change a meeting we're in.)
    {
        let _server = MockServer::start();
        let mut slot = placed();
        assert!(capability_changed(&mut slot, &v).is_some());
        assert!(interpretation_changed(&mut slot, &v).is_some());
        assert!(event_changed(&mut slot, &v).is_some());
        assert!(notes_changed(&mut slot, &v).is_some());
        assert!(notes_claim(&slot).is_some());
        assert!(phone_changed(&mut slot, &v).is_some());
        assert!(timers_changed(&mut slot, &v).is_some());
    }
    assert_eq!(capability_changed(&mut slot, &v), None);
    assert_eq!(placed_unmute_link(&mut slot, &v), None);
    assert_eq!(answered_unmute_link(&mut slot, &v), None);
    assert_eq!(interpretation_changed(&mut slot, &v), None);
    assert_eq!(event_changed(&mut slot, &v), None);
    assert_eq!(notes_changed(&mut slot, &v), None);
    assert!(notes_claim(&slot).is_none());
    assert!(phone_changed(&mut slot, &v).is_none());
    assert_eq!(timers_changed(&mut slot, &v), None);
    assert!(slot.outgoing.is_none() && slot.active.is_none());
}
