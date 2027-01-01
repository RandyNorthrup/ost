// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The events of our calls that aren't the one shown (tagged_call_logic.rs,
//! TASK-0943.04), on calls with no media over the engine's local test
//! server.

use super::*;
use serde_json::{Value, json};
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;

/// The test call's tag (every `test_call::call()` has it).
const TAG: &str = "1234";
const BOT: &str = "28:orgid:recorder";

fn conversation(body: Value) -> String {
    json!({ "callAgentPath": "conversation/conversationUpdate/", "callTag": TAG, "body": body })
        .to_string()
}

fn roster(participants: Value) -> String {
    json!({ "callAgentPath": "conversation/rosterUpdate/", "callTag": TAG,
        "body": { "participants": participants } })
    .to_string()
}

fn end() -> String {
    json!({ "callAgentPath": "conversation/conversationEnd/", "callTag": TAG }).to_string()
}

/// A recorder named only in reduced form (no endpoints).
fn reduced(bot: &str) -> String {
    roster(json!({ bot: { "state": "active" } }))
}

fn left(bot: &str, version: u64) -> String {
    roster(json!({ bot: { "state": "inactive", "version": version } }))
}

fn room(name: &str, open: bool) -> Value {
    json!({ "name": name, "isOpen": open, "meetingJoinUrl": format!(
        "https://teams.microsoft.com/l/meetup-join/19%3ameeting_{name}%40thread.v2/0") })
}

fn assigned(rooms: Value) -> String {
    conversation(json!({ "breakoutDetails": { "mainMeetingProperties": {
        "assignedBreakoutRooms": rooms
    } } }))
}

fn ringing() -> IncomingCall {
    IncomingCall::parse(
        &json!({ "callNotification": { "links": { "attach": "https://example.com/a" } },
            "debugContent": { "callId": "other-1" } })
        .to_string(),
    )
    .expect("an invitation")
}

fn preheat(call: Option<OutgoingCall>) -> Preheat {
    Preheat {
        url: String::new(),
        tag: TAG.into(),
        call,
        cancel: None,
        stop: Default::default(),
        breakout: None,
        joining: false,
        early: Vec::new(),
    }
}

fn preheated(call: Option<OutgoingCall>) -> CallSlot {
    CallSlot {
        preheat: Some(preheat(call)),
        ..Default::default()
    }
}

/// The call shown is the room; `main` waits for us with its link and title.
fn main_meeting() -> Option<(OutgoingCall, QString, QString)> {
    Some((
        test_call::call(),
        QString::from("https://example.com/main"),
        QString::from("Main"),
    ))
}

/// `body` as the conversation's update number `n`; none without one.
fn numbered(n: Option<u64>, mut body: Value) -> String {
    if let Some(n) = n {
        body["sequenceNumber"] = json!(n);
    }
    conversation(body)
}

/// The meeting's timer, its notes' link and a town hall's phase each follow
/// a newer update and one with the same number; an older one, and one
/// without a number once there was one, change nothing, as in Teams
/// (TASK-1286).
#[test]
fn an_older_update_changes_neither_the_timer_nor_the_notes_nor_the_phase() {
    use conversation_update_logic::{event_changed, notes_changed, timers_changed};
    let _server = MockServer::start();
    let timer = |to: &str| {
        // (The state's own number only has to be there.)
        json!({ "meetingStates": { "timer": { "sequenceNumber": 1, "value": {
            "lastEditTime": "2026-01-01T00:00:00Z",
            "data": { "adhocTimer": {
                "state": to, "remainingDuration": 300_000,
                "sections": [{ "title": "", "originalDuration": 300_000 }],
                "pendingConsent": false, "consentRequested": false,
            } },
        } } } })
    };
    let notes = |to: &str| {
        json!({ "meetingDetails": { "collabDetails": { "resources": [
            { "type": "notes", "location": format!("https://example.com/{to}") }
        ] } } })
    };
    let phase = |to: &str| {
        json!({ "meetingDetails": { "meetingCapability": {
            "forceAttendeeStreaming": true, "meetingLiveState": { "phase": to, "seqNum": 1 }
        } } })
    };
    type Take = fn(&mut CallSlot, &Value) -> Option<String>;
    type Body<'a> = &'a dyn Fn(&str) -> Value;
    let of: [(Body, [&str; 3], Take); 3] = [
        (&timer, ["InProgress", "Paused", "Cancelled"], |s, v| {
            timers_changed(s, v).map(|t| t.adhoc.state().to_string())
        }),
        (&notes, ["a", "b", "c"], |s, v| {
            notes_changed(s, v).map(|l| l.replace("https://example.com/", ""))
        }),
        (&phase, ["staging", "live", "ended"], |s, v| {
            event_changed(s, v).map(|e| e.phase)
        }),
    ];
    for (body, [first, second, third], take) in of {
        let mut slot = CallSlot {
            outgoing: Some(test_call::call()),
            ..Default::default()
        };
        // As on_call_event does: a late one is read by nothing.
        let mut comes = |n: Option<u64>, to: &str| {
            let json = numbered(n, body(to));
            if is_late_update(&mut slot, Some(TAG), &json) {
                return None;
            }
            take(&mut slot, &serde_json::from_str(&json).unwrap())
        };
        assert_eq!(comes(None, first).as_deref(), Some(first), "the first");
        assert_eq!(comes(Some(6), second).as_deref(), Some(second), "newer");
        assert_eq!(comes(Some(5), first), None, "older: {first}");
        assert_eq!(comes(None, first), None, "without a number: {first}");
        assert_eq!(comes(Some(6), third).as_deref(), Some(third), "the same");
    }
}

/// on_call_event asks it before any of the calls' handlers sees the event.
#[test]
fn an_older_update_is_left_out_before_anything_reads_it() {
    let backend = include_str!("backend.rs");
    let event = &backend[backend.find("\nasync fn on_call_event(").unwrap()..];
    let event = &event[..event.find("\n}\n").unwrap()];
    let late = event.find("if tagged_call_logic::is_late_update(").unwrap();
    assert!(event[late..].find("return;").unwrap() < event[late..].find("\n    }\n").unwrap());
    for reader in [
        "call_waiting::held_event(",
        "tagged_call_logic::preheat_event(",
        "&& consent_elsewhere(",
        "= consent_event(",
        "conversation_update_logic::is_update(",
    ] {
        assert!(late < event.find(reader).unwrap(), "{reader}");
    }
    // All but the recording's consent, told to the window under the slot's
    // lock, in the order the call takes the changes (TASK-1200). The lock is
    // the one it was found late under: in between, the call could leave the
    // slot (back from a room), and that would be lost.
    let lock = "let mut slot = call_slot().lock().await;";
    let locked = event[..late].rfind(lock).unwrap();
    let left_out = &event[locked..late + event[late..].find("return;").unwrap()];
    assert_eq!(
        left_out.matches("call_slot()").count(),
        1,
        "let go in between"
    );
    let at = |s: &str| left_out.find(s).unwrap_or_else(|| panic!("not there: {s}"));
    let found = at("is_late_update(&mut slot, call_tag.as_deref(), json)");
    let taken = at("tagged_call_logic::late_consent(&mut slot, tag, json)");
    assert!(found < taken && taken < at("show_recording_consent(state)"));
    assert!(!left_out.contains("drop(slot)"));
}

/// What the meeting says of a recording's consent, `asked` for or not, with
/// something else beside it.
fn consent(asked: bool) -> Value {
    json!({ "meetingDetails": {
        "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true,
            "consentActivelyRequired": asked,
        },
        "meetingCapability": { "isRecapEnabled": true },
    } })
}

/// An older update that asks for our agreement to a recording is taken from
/// what's left out when the newer one said nothing of it: else nobody is
/// asked, and the mic stays open (TASK-1200). Nothing else of it is, and
/// what a newer one said of it stays.
#[test]
fn a_late_update_that_asks_for_consent_still_asks() {
    type Make = fn() -> CallSlot;
    let _server = MockServer::start();
    // (Made one at a time, as in each_call_has_its_own_newest_update.)
    let slots: [(Option<&str>, Make); 3] = [
        (Some(TAG), || CallSlot {
            outgoing: Some(test_call::call()),
            ..Default::default()
        }),
        (Some(TAG), || in_answered(Some(TAG))),
        (None, || in_answered(None)),
    ];
    for (i, (tag, shown)) in slots.into_iter().enumerate() {
        let mut slot = shown();
        assert!(!call_waiting::shown_consent(&slot).0.recap);
        assert!(!is_late_update(
            &mut slot,
            tag,
            &numbered(Some(9), json!({}))
        ));
        let asks = numbered(Some(8), consent(true));
        assert!(is_late_update(&mut slot, tag, &asks), "{i}");
        let state = late_consent(&mut slot, tag, &asks).expect("nobody is asked");
        assert!(state.0.required(state.1), "{i}: the window is told");
        assert!(consent_blocks(&slot), "{i}: the mic can be opened unasked");
        assert!(!state.0.recap, "{i}: the rest of it is out of date");
        assert_eq!(late_consent(&mut slot, tag, &asks), None, "{i}: twice");
        // Older than what's known of it, and one about something else.
        for left_out in [consent(false), json!({ "meetingDetails": {} })] {
            let older = numbered(Some(7), left_out);
            assert!(is_late_update(&mut slot, tag, &older), "{i}");
            assert_eq!(late_consent(&mut slot, tag, &older), None, "{i}");
            assert!(consent_blocks(&slot), "{i}: an older one opened the mic");
        }
    }
}

/// A meeting we were invited into, with the callback tag `tag`, in the
/// window.
fn in_answered(tag: Option<&str>) -> CallSlot {
    CallSlot {
        active: Some(
            ActiveCall::invited_for_tests(json!({ "links": {} }), None).tagged_for_tests(tag),
        ),
        ..Default::default()
    }
}

/// A late update that asks reaches its call also while another is shown: the
/// main meeting held for a breakout room, or waiting in its lobby. Its mic
/// is asked for when it comes back; nothing else of the update is taken, and
/// an older "not asked" doesn't undo it (TASK-1321).
#[test]
fn a_late_update_that_asks_reaches_the_main_meeting_not_shown() {
    type Make = fn() -> CallSlot;
    let _server = MockServer::start();
    let places: [(&str, Make); 2] = [
        ("held for the room", || CallSlot {
            held_main: main_meeting(),
            ..Default::default()
        }),
        ("in its lobby", || CallSlot {
            lobby_return: main_meeting(),
            ..Default::default()
        }),
    ];
    for (place, made) in places {
        let mut slot = made();
        let main = |slot: &CallSlot| {
            let there = slot.held_main.as_ref().or(slot.lobby_return.as_ref());
            there.unwrap().0.recording_consent()
        };
        let newest = numbered(Some(9), json!({}));
        assert!(!is_late_update(&mut slot, Some(TAG), &newest), "{place}");
        let asks = numbered(Some(8), consent(true));
        assert!(is_late_update(&mut slot, Some(TAG), &asks), "{place}");
        // (Nothing for the window: another call is in it.)
        assert_eq!(late_consent(&mut slot, Some(TAG), &asks), None, "{place}");
        let (details, given) = main(&slot);
        assert!(details.required(given), "{place}: the question is lost");
        assert!(!details.recap, "{place}: the rest of it is out of date");
        let older = numbered(Some(7), consent(false));
        assert!(is_late_update(&mut slot, Some(TAG), &older), "{place}");
        assert_eq!(late_consent(&mut slot, Some(TAG), &older), None);
        let (details, given) = main(&slot);
        assert!(details.required(given), "{place}: an older one undid it");
    }
}

/// The held main meeting's late update asks nothing of the room's call.
#[test]
fn another_calls_late_consent_isnt_the_shown_calls() {
    let _server = MockServer::start();
    let mut slot = in_answered(Some("a1b2c3d4e5f6"));
    slot.held_main = main_meeting();
    let asks = numbered(Some(8), consent(true));
    assert_eq!(late_consent(&mut slot, Some(TAG), &asks), None);
    assert!(!consent_blocks(&slot), "asked for another call's recording");
    assert_eq!(
        late_consent(&mut CallSlot::default(), Some(TAG), &asks),
        None
    );
}

/// The meeting joined again (another call, its numbers from the start)
/// takes its first updates; so do the main meeting held during a room, the
/// one we go back to and the pre-join's, each by its own newest.
#[test]
fn each_call_has_its_own_newest_update() {
    let _server = MockServer::start();
    let late = |slot: &mut CallSlot, n: u64| {
        is_late_update(slot, Some(TAG), &numbered(Some(n), json!({})))
    };
    // (Made one at a time: a slot holds its calls whole, and a few of them
    // in one debug-build frame are more than a test thread's stack.)
    let slots: [fn() -> CallSlot; 4] = [
        || CallSlot {
            outgoing: Some(test_call::call()),
            ..Default::default()
        },
        || CallSlot {
            held_main: main_meeting(),
            ..Default::default()
        },
        || CallSlot {
            lobby_return: main_meeting(),
            ..Default::default()
        },
        || preheated(Some(test_call::call())),
    ];
    for (i, joined) in slots.into_iter().enumerate() {
        let mut slot = joined();
        assert!(!late(&mut slot, 40), "{i}");
        assert!(late(&mut slot, 39), "{i}");
        assert!(
            !is_late_update(&mut slot, Some("nobody"), &numbered(Some(1), json!({}))),
            "{i}: another call's"
        );
        assert!(!is_late_update(&mut slot, Some(TAG), "not json"), "{i}");
        slot = joined();
        assert!(!late(&mut slot, 1), "{i}: joined again");
    }
    // No call at all.
    assert!(!late(&mut CallSlot::default(), 1));
    // The answered call shown: by its own tag; an update without one isn't
    // this call's.
    let mut slot = CallSlot {
        active: Some(ActiveCall::answered_for_tests(json!({}))),
        ..Default::default()
    };
    let mut answered = |tag, n| is_late_update(&mut slot, tag, &numbered(Some(n), json!({})));
    assert!(!answered(Some("a1b2c3d4e5f6"), 9));
    assert!(answered(Some("a1b2c3d4e5f6"), 8));
    assert!(!answered(None, 8) && !answered(Some(TAG), 8));
}

/// Whether a roster update and the end of the call with [`TAG`] are a left
/// call's, as on_call_event asks: none of the handlers for the call shown
/// sees them then.
fn told_as_left(slot: &CallSlot) -> [bool; 2] {
    [roster(json!({})), end()].map(|e| slot.is_left_call_event(event_call_tag(&e).as_deref()))
}

/// The preheat let go (Join now finds another meeting's): its events are a
/// left call's from that moment, before anything else has run (TASK-1287).
#[test]
fn a_preheat_let_go_is_a_left_call_at_once() {
    let mut slot = preheated(None);
    assert_eq!(told_as_left(&slot), [false, false], "still the pre-join's");
    let pick = pick_preheat(&mut slot, "https://example.com/another");
    assert!(matches!(pick, PrejoinPick::Fresh) && slot.preheat.is_none());
    assert_eq!(told_as_left(&slot), [true, true]);
}

/// Join now with the meeting's own preheat, waited for or taken: its
/// events stay ours.
#[test]
fn a_preheat_joined_is_no_left_call() {
    let _server = MockServer::start();
    let mut slot = preheated(None);
    let (cancel, mut cancelled) = tokio::sync::oneshot::channel();
    slot.preheat.as_mut().unwrap().cancel = Some(cancel);
    assert!(matches!(pick_preheat(&mut slot, ""), PrejoinPick::Placing));
    assert!(slot.preheat.as_ref().unwrap().joining && cancelled.try_recv().is_err());
    assert_eq!(told_as_left(&slot), [false, false], "being placed");

    slot.preheat.as_mut().unwrap().call = Some(test_call::call());
    let PrejoinPick::Preheated(call, _) = pick_preheat(&mut slot, "") else {
        panic!("not taken");
    };
    slot.outgoing = Some(*call);
    assert_eq!(told_as_left(&slot), [false, false], "the call shown");
}

/// The preheat's own tag only: another call's event, a tag nobody knows and
/// one that comes after the pre-join closed (its preheat is out of the slot)
/// are for the handlers after it.
#[test]
fn only_the_open_pre_joins_own_events_are_its() {
    let mut slot = preheated(None);
    let event = assigned(json!([room("a", true)]));
    assert!(!preheat_event(&mut slot, "nobody", &event));
    assert!(slot.preheat.as_ref().unwrap().breakout.is_none());
    assert!(preheat_event(&mut slot, TAG, &event));
    assert!(slot.preheat.as_ref().unwrap().breakout.is_some());

    // Closed: answered late, it is no call of ours and brings none back.
    slot.preheat = None;
    assert!(!preheat_event(&mut slot, TAG, &event));
    assert!(slot.preheat.is_none() && slot.outgoing.is_none());
}

/// The room assigned to us before Join now is kept for it, the newest; an
/// event that says nothing of rooms leaves it.
#[test]
fn a_preheat_keeps_its_newest_breakout_rooms() {
    let mut slot = preheated(None);
    let kept = |slot: &CallSlot| -> Value {
        let text = slot.preheat.as_ref().unwrap().breakout.clone();
        serde_json::from_str(&text.expect("rooms are kept")).unwrap()
    };
    preheat_event(&mut slot, TAG, &assigned(json!([room("a", false)])));
    let rooms = kept(&slot);
    assert_eq!(
        (&rooms[0]["name"], &rooms[0]["open"]),
        (&json!("a"), &json!(false))
    );
    preheat_event(&mut slot, TAG, &assigned(json!([room("b", true)])));
    let rooms = kept(&slot);
    assert_eq!(rooms.as_array().unwrap().len(), 1);
    assert_eq!(
        (&rooms[0]["name"], &rooms[0]["open"]),
        (&json!("b"), &json!(true))
    );
    for says_nothing in [
        conversation(json!({ "breakoutDetails": {} })),
        assigned(json!("broken")),
        conversation(json!({})),
        "{\"breakoutDetails\": broken".to_string(),
    ] {
        assert!(preheat_event(&mut slot, TAG, &says_nothing));
        assert_eq!(kept(&slot), rooms, "{says_nothing}");
    }
    preheat_event(&mut slot, TAG, &assigned(json!([])));
    assert_eq!(kept(&slot), json!([]), "we were taken out of the room");
}

/// While the preheated call is being placed, what names an app (a recorder)
/// is kept for it, the newest of them; anything else isn't.
#[test]
fn a_preheat_still_being_placed_keeps_what_names_a_recorder() {
    let mut slot = preheated(None);
    let early = |slot: &CallSlot| -> Vec<Value> {
        let kept = slot.preheat.as_ref().unwrap().early.iter();
        kept.map(|(_, v)| v.clone()).collect()
    };
    assert!(preheat_event(
        &mut slot,
        TAG,
        &roster(json!({ "8:orgid:someone": { "state": "active" } }))
    ));
    assert!(preheat_event(&mut slot, TAG, "\"28:broken"));
    assert!(early(&slot).is_empty());
    for n in 0..=PREHEAT_EARLY_KEPT {
        preheat_event(&mut slot, TAG, &reduced(&format!("28:orgid:{n}")));
    }
    let kept = early(&slot);
    assert_eq!(kept.len(), PREHEAT_EARLY_KEPT);
    let names = |v: &Value, bot: &str| v["body"]["participants"].get(bot).is_some();
    assert!(names(&kept[0], "28:orgid:1"), "the oldest went first");
    let last = format!("28:orgid:{PREHEAT_EARLY_KEPT}");
    assert!(names(kept.last().unwrap(), &last));
}

/// Once placed, the preheated call takes its recorders itself.
#[test]
fn a_placed_preheat_notes_its_recorders() {
    let _server = MockServer::start();
    let mut slot = preheated(Some(test_call::call()));
    assert!(preheat_event(&mut slot, TAG, &reduced(BOT)));
    let p = slot.preheat.as_ref().unwrap();
    assert_eq!(p.call.as_ref().unwrap().reduced_bots(), [BOT]);
    assert!(p.early.is_empty(), "kept twice");
}

/// What the meeting says of itself before Join now (whether it hides names)
/// is the joined call's too: noted on the call once it is placed, and until
/// then kept for it (TASK-1221).
#[test]
fn a_preheat_keeps_the_meetings_capability_as_it_changes() {
    let _server = MockServer::start();
    let hides = conversation(json!({ "meetingDetails": { "meetingCapability": {
        "maskIdentitiesForRole": "Attendee"
    } } }));
    let mut slot = preheated(None);
    assert!(preheat_event(&mut slot, TAG, &hides));
    let early = &slot.preheat.as_ref().unwrap().early;
    assert_eq!(early.len(), 1);
    assert_eq!(
        early[0].1,
        serde_json::from_str::<Value>(&hides).unwrap(),
        "kept while it is placed"
    );

    let mut slot = preheated(Some(test_call::call()));
    let capability = |slot: &CallSlot| slot.preheat.as_ref()?.call.as_ref().map(|c| c.capability());
    assert!(!capability(&slot).unwrap().mask_identities);
    assert!(preheat_event(&mut slot, TAG, &hides));
    assert!(capability(&slot).unwrap().mask_identities);
    assert!(slot.preheat.as_ref().unwrap().early.is_empty());
}

/// Updates were lost while the preheat was still being placed: what came
/// before that is noted on the call once it is, but doesn't count as how the
/// meeting stands since; what came after it does (TASK-1221; Codex).
#[test]
fn what_a_preheat_kept_from_before_a_loss_doesnt_count_as_after_it() {
    use teams_cli::calling::after_loss::{losses, note_loss};
    let _server = MockServer::start();
    let says = |hides: bool| {
        conversation(json!({ "meetingDetails": { "meetingCapability": {
            "maskIdentitiesForRole": if hides { "Attendee" } else { "" }
        } } }))
    };
    let mut slot = preheated(None);
    let mut call = test_call::call();
    let placed = |slot: &mut CallSlot, call: &mut OutgoingCall| {
        note_early(
            call,
            std::mem::take(&mut slot.preheat.as_mut().unwrap().early),
        );
    };
    assert!(preheat_event(&mut slot, TAG, &reduced(BOT)));
    assert!(preheat_event(&mut slot, TAG, &says(true)));
    note_loss();
    // (The count is the whole process's: another test's loss may follow.)
    let now = losses();
    placed(&mut slot, &mut call);
    assert_eq!(call.reduced_bots(), [BOT]);
    assert!(call.capability().mask_identities, "noted all the same");
    assert!(!call.after_loss().word_known(now), "from before the loss");

    assert!(preheat_event(&mut slot, TAG, &says(false)));
    placed(&mut slot, &mut call);
    assert!(!call.capability().mask_identities);
    assert!(call.after_loss().word_known(now), "from after it");
}

/// The main meeting's kept conversation, over the test server.
async fn kept(server: &MockServer) -> outgoing::KeptConversation {
    struct NoEndpoint;
    impl Drop for NoEndpoint {
        fn drop(&mut self) {
            teams_cli::trouter::test_endpoint::set(None);
        }
    }
    let _clear = NoEndpoint;
    server.sign_in();
    teams_cli::trouter::test_endpoint::set(Some((test_call::SURL.into(), test_call::EP.into())));
    server.json(
        "POST",
        test_call::CONV,
        200,
        json!({ "links": { "leave": test_call::l("leave") } }),
    );
    let join = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_main%40thread.v2/0";
    let link = outgoing::MeetingLink::parse(join).expect("a meeting's link");
    outgoing::keep_conversation(join, &link, test_call::CONV)
        .await
        .expect("the conversation is kept")
}

/// The main meeting we keep while in a breakout room goes on through its
/// updates; ending, it is let go and the room we're in stays, as does a
/// call that rings.
#[tokio::test]
async fn the_kept_main_meeting_ends_without_the_room() {
    let server = MockServer::start();
    let main = kept(&server).await;
    let tag = main.call_tag().to_string();
    let mut slot = CallSlot {
        kept_main: Some(main),
        outgoing: Some(test_call::call()),
        ringing: Some(ringing()),
        ..Default::default()
    };
    // The room's own end isn't the main meeting's.
    assert!(!kept_main_event(&mut slot, TAG, &end()));
    assert!(slot.kept_main.is_some());
    for goes_on in [
        assigned(json!([room("a", true)])),
        assigned(json!("broken")),
        conversation(json!({ "meetingData": { "meetingCode": "987" } })),
        "broken".to_string(),
    ] {
        assert!(kept_main_event(&mut slot, &tag, &goes_on), "{goes_on}");
        assert!(slot.kept_main.is_some(), "{goes_on}");
    }
    assert!(kept_main_event(&mut slot, &tag, &end()));
    assert!(slot.kept_main.is_none());
    assert_eq!(slot.outgoing.as_ref().unwrap().call_tag(), TAG);
    assert!(slot.ringing.is_some());
    // Its later events are nobody's here.
    assert!(!kept_main_event(&mut slot, &tag, &end()));
}

/// The slot in a room, going back to a main meeting that has us wait.
fn waiting() -> CallSlot {
    CallSlot {
        outgoing: Some(test_call::call()),
        lobby_return: main_meeting(),
        ringing: Some(ringing()),
        ..Default::default()
    }
}

fn admission() -> String {
    conversation(json!({ "activeModalities": { "call": {} }, "links": {} }))
}

#[test]
fn another_calls_event_isnt_the_lobbys() {
    let _server = MockServer::start();
    let mut slot = waiting();
    assert!(lobby_return_event(&mut slot, "nobody", &admission()).is_none());
    assert!(slot.lobby_return.is_some() && slot.outgoing.is_some());
    slot.lobby_return = None;
    assert!(lobby_return_event(&mut slot, TAG, &admission()).is_none());
    assert!(slot.outgoing.is_some(), "the room was left for no meeting");
}

/// Waiting goes on until the update that lets us in; a recorder and the
/// leg's new links are kept with the meeting meanwhile.
#[tokio::test]
async fn waiting_in_the_lobby_keeps_what_the_meeting_sends() {
    let server = MockServer::start();
    server.sign_in();
    let mut slot = waiting();
    let moved = json!({ "callAgentPath": "call/mediaAcknowledgement/", "callTag": TAG,
        "body": { "links": { "callLeg": test_call::leg("new"), "hold": test_call::leg("newHold") } } })
    .to_string();
    for event in [
        moved,
        reduced(BOT),
        conversation(json!({ "activeModalities": { "groupChat": {} } })),
        "broken".to_string(),
    ] {
        assert!(
            matches!(
                lobby_return_event(&mut slot, TAG, &event),
                Some(LobbyReturn::Waits)
            ),
            "{event}"
        );
    }
    assert!(slot.outgoing.is_some() && slot.left_tags.is_empty());
    let (main, _, _) = slot.lobby_return.take().expect("we wait");
    assert_eq!(main.reduced_bots(), [BOT]);
    // Hanging it up goes to the leg we were moved to.
    let _ = main.hang_up().await;
    let sent = |leg: &str| server.requests_to(&test_call::leg(leg)).len();
    assert_eq!((sent("new"), sent("callLeg")), (1, 0));
}

/// Refused, or the meeting ended: we stay in the room, and nothing of it is
/// marked as left. An end that also carries an admission is an end.
#[test]
fn a_lobby_that_ends_leaves_us_in_the_room() {
    let _server = MockServer::start();
    let mut both: Value = serde_json::from_str(&admission()).unwrap();
    both["body"]["callEnd"] = json!({ "code": 0, "subCode": 5854 });
    for event in [end(), both.to_string()] {
        let mut slot = waiting();
        assert!(
            matches!(
                lobby_return_event(&mut slot, TAG, &event),
                Some(LobbyReturn::Ended)
            ),
            "{event}"
        );
        assert!(slot.lobby_return.is_none());
        assert!(slot.outgoing.is_some() && slot.ringing.is_some());
        assert!(slot.left_calls.is_empty() && slot.left_tags.is_empty());
    }
}

/// Let in: the main meeting takes over with its link and title, and the
/// room comes with it to be left, its later events and its end its own.
#[test]
fn let_in_the_main_meeting_takes_over_and_the_room_is_left() {
    let _server = MockServer::start();
    let mut slot = waiting();
    let Some(LobbyReturn::LetIn(main)) = lobby_return_event(&mut slot, TAG, &admission()) else {
        panic!("we were let in");
    };
    assert_eq!(main.url.to_string(), "https://example.com/main");
    assert_eq!(main.title.to_string(), "Main");
    assert!(!main.call.can_ask_unmute(), "its links are the update's");
    assert!(main.room.is_some());
    assert!(slot.outgoing.is_none() && slot.lobby_return.is_none());
    assert_eq!(slot.left_calls, [test_call::CALL_ID]);
    assert!(slot.is_left_call_event(Some(TAG)));
    assert!(slot.ringing.is_some(), "the call ringing went");
}

/// The room ended while we waited: there is none to leave.
#[test]
fn let_in_without_a_room_leaves_nothing() {
    let _server = MockServer::start();
    let mut slot = waiting();
    slot.outgoing = None;
    let Some(LobbyReturn::LetIn(main)) = lobby_return_event(&mut slot, TAG, &admission()) else {
        panic!("we were let in");
    };
    assert!(main.room.is_none());
    assert!(slot.left_calls.is_empty() && slot.left_tags.is_empty());
}

fn holding() -> CallSlot {
    CallSlot {
        outgoing: Some(test_call::call()),
        held_main: main_meeting(),
        ringing: Some(ringing()),
        ..Default::default()
    }
}

#[test]
fn the_held_main_meeting_is_told_by_its_tag() {
    let _server = MockServer::start();
    let mut slot = holding();
    assert!(is_held_main(&slot, TAG));
    assert!(!is_held_main(&slot, "nobody"));
    slot.held_main = None;
    assert!(!is_held_main(&slot, TAG), "the room's own tag isn't its");
}

/// The held main meeting ending while we're in the room, another call
/// ringing: only the held meeting goes.
#[test]
fn the_held_main_meeting_ends_without_the_room_or_the_ringing_call() {
    let _server = MockServer::start();
    let mut slot = holding();
    for goes_on in [reduced(BOT), conversation(json!({})), "broken".to_string()] {
        assert!(!held_main_ended(&mut slot, &goes_on), "{goes_on}");
        assert!(slot.held_main.is_some(), "{goes_on}");
    }
    assert!(held_main_ended(&mut slot, &end()));
    assert!(slot.held_main.is_none());
    assert!(slot.outgoing.is_some() && slot.ringing.is_some());
}

/// What the held meeting changes is kept with it, not with the room: a
/// meeting that began to hide names hides them on the way back.
#[test]
fn the_held_main_meeting_keeps_its_own_changes() {
    let _server = MockServer::start();
    let mut slot = holding();
    let event = |text: &str| serde_json::from_str::<Value>(text).unwrap();
    note_held_main(&mut slot, &event(&reduced(BOT)));
    note_held_main(
        &mut slot,
        &event(&conversation(
            json!({ "meetingDetails": { "meetingCapability": {
            "lockMeeting": true, "maskIdentitiesForRole": "Attendee"
        } } }),
        )),
    );
    let main = &slot.held_main.as_ref().unwrap().0;
    assert_eq!(main.reduced_bots(), [BOT]);
    assert!(main.capability().locked && main.capability().mask_identities);
    let room = slot.outgoing.as_ref().unwrap();
    assert!(room.reduced_bots().is_empty());
    assert!(!room.capability().locked && !room.capability().mask_identities);
    // Gone meanwhile: nothing to keep it with.
    slot.held_main = None;
    note_held_main(&mut slot, &event(&reduced(BOT)));
    assert!(slot.held_main.is_none());
}

/// The held meeting's recorders at their newest state: an older roster
/// entry that comes late changes nothing, one that left and is named again
/// is let go to be asked about, and an event without any, or a broken one,
/// leaves them.
#[test]
fn the_held_meetings_recorders_are_kept_at_their_newest() {
    use teams_cli::calling::compliance;
    // (Departures are counted by call for the whole process.)
    let tag = "held-recorders-test";
    let bot = "28:orgid:held-recorders-test";
    let held = std::sync::Mutex::new(String::new());
    let note = |event: Option<String>| {
        let event = event.map(|e| serde_json::from_str::<Value>(&e).unwrap());
        held_main_recorders(tag, event.as_ref(), || held.lock().unwrap());
        compliance::bots_from_window_json(&held.lock().unwrap())
            .into_iter()
            .map(|b| (b.state, b.version))
            .collect::<Vec<_>>()
    };
    *held.lock().unwrap() = compliance::window_json(&[compliance::ComplianceRecording {
        bot: bot.into(),
        state: "Active".into(),
        targets: Vec::new(),
        version: 5,
    }]);
    let active = [("Active".to_string(), 5)];
    assert_eq!(note(None), active, "a broken event");
    assert_eq!(note(Some(conversation(json!({})))), active);
    assert_eq!(note(Some(reduced(bot))), active, "it never left");
    assert_eq!(note(Some(left(bot, 4))), active, "older than its state");
    // Named again after that departure: what is kept says it records.
    assert_eq!(note(Some(reduced(bot))), active);
    assert_eq!(note(Some(left(bot, 6))), [("Inactive".to_string(), 6)]);
    assert_eq!(note(Some(reduced(bot))), [], "back: asked about again");
}

/// Only your own entry in the held meeting's roster is taken, and who you
/// are is asked only for a roster update.
#[test]
fn only_your_own_role_in_the_held_meeting_is_kept() {
    let me = "8:orgid:00000000-0000-0000-0000-00000000000a";
    let update = roster(json!({
        me: { "state": "active", "meetingRole": "attendee" },
        "8:orgid:00000000-0000-0000-0000-0000000000a1":
            { "state": "active", "meetingRole": "organizer" },
    }));
    let mine = held_main_self(&update, || me.to_uppercase());
    assert_eq!(mine.len(), 1);
    assert_eq!(
        (mine[0].id.as_str(), mine[0].role.as_str()),
        (me, "attendee")
    );
    assert!(held_main_self(&update, || "8:orgid:nobody".into()).is_empty());
    assert!(held_main_self(&update, String::new).is_empty(), "not known");
    for other in [conversation(json!({})), "broken".to_string()] {
        assert!(held_main_self(&other, || panic!("asked who you are")).is_empty());
    }
}

/// Updates were lost while the main meeting is held: your role in it counts
/// again once a roster update names it, not before, and the room's call
/// learns nothing from that (TASK-1221).
#[test]
fn your_role_in_the_held_meeting_counts_again_once_it_is_named() {
    use teams_cli::calling::after_loss::{losses, note_loss};
    let _server = MockServer::start();
    let mut slot = holding();
    note_loss();
    // (The count is the whole process's: another test's loss may follow.)
    let now = losses();
    let known = |slot: &CallSlot| {
        (
            slot.held_main
                .as_ref()
                .unwrap()
                .0
                .after_loss()
                .role_known(now),
            slot.outgoing.as_ref().unwrap().after_loss().role_known(now),
        )
    };
    let me = test_call::me_mri();
    let heard = |slot: &mut CallSlot, who: &str, says: Value| {
        let mine = held_main_self(&roster(json!({ who: says })), || me.clone());
        held_main_role_heard(slot, &mine);
    };
    assert_eq!(known(&slot), (false, false));
    let presenter = json!({ "state": "active", "meetingRole": "presenter" });
    heard(&mut slot, "8:orgid:someone", presenter.clone());
    assert_eq!(known(&slot), (false, false), "somebody else's");
    heard(&mut slot, &me, json!({ "state": "active" }));
    assert_eq!(known(&slot), (false, false), "it names no role");
    heard(&mut slot, &me, presenter);
    assert_eq!(known(&slot), (true, false));
    // Gone meanwhile: nothing to keep it with.
    slot.held_main = None;
    held_main_role_heard(&mut slot, &[]);
    assert!(slot.held_main.is_none());
}

/// The rooms the held meeting lists, open or not; none while it says
/// nothing of them, an empty list once they are gone.
#[test]
fn the_held_meetings_rooms_are_shown_when_it_lists_them() {
    let all = |rooms: Value| {
        conversation(json!({ "breakoutDetails": { "mainMeetingProperties": {
            "allBreakoutRooms": rooms
        } } }))
    };
    let text = held_main_rooms(&all(json!([room("a", true), { "name": "no link" }])))
        .expect("it lists its rooms");
    let rooms: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(rooms.as_array().unwrap().len(), 1);
    assert_eq!(rooms[0]["name"], "a");
    assert_eq!(rooms[0]["open"], true);
    assert_eq!(held_main_rooms(&all(json!([]))).as_deref(), Some("[]"));
    for none in [
        assigned(json!([room("a", true)])),
        all(json!("broken")),
        conversation(json!({})),
        "broken".to_string(),
    ] {
        assert_eq!(held_main_rooms(&none), None, "{none}");
    }
}
