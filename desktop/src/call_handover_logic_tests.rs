// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call that goes over to another one, another leg or someone else
//! (call_handover_logic.rs, TASK-0943.06), on calls with no media over the
//! engine's local test server.

use super::*;
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::{MockServer, Reply};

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

/// Whether there was a call to replace.
fn replaces_a_call(replaced: &Dropped) -> bool {
    replaced.active.is_some() || replaced.outgoing.is_some()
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

/// The person of an answered call replaced earlier isn't kept past the
/// next one: the end of a call with them would be taken for the old one's.
/// With no call left to replace they are (its end may still come).
#[test]
fn a_replaced_placed_call_forgets_the_last_ones_person() {
    let _server = MockServer::start();
    let mut slot = CallSlot::default();
    note_replaced(&mut slot, Some("8:orgid:ann".into()), Some("call-1".into()));
    assert!(!replaces_a_call(&take_replaced(&mut slot)));
    assert_eq!(slot.replaced_peer.as_deref(), Some("8:orgid:ann"));
    slot.outgoing = Some(test_call::call());
    assert!(replaces_a_call(&take_replaced(&mut slot)));
    assert_eq!(slot.replaced_peer, None);
    assert_eq!(slot.left_calls, ["call-1"], "a call left stays left");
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

/// Once the event is the shown call's (call_replacement_logic.rs), that call
/// is the one, also when the replacement comes from someone else. A held
/// call isn't.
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

/// A `call/mediaAcknowledgement/` moved our leg to `leg`: the call tagged
/// `tag`'s, when it says so.
fn leg_moves<'a>(
    slot: &'a mut CallSlot,
    leg: &str,
    tag: Option<&str>,
) -> Option<(&'a mut OutgoingCall, Sending)> {
    let event = json!({
        "callAgentPath": "call/mediaAcknowledgement/",
        "callTag": tag,
        "body": { "links": {
            "callLeg": test_call::leg(leg),
            "updateMediaDescriptions": test_call::leg("descriptions2"),
        } },
    })
    .to_string();
    let links = teams_cli::calling::outgoing::leg_retarget(&event).expect("a moved leg");
    leg_moved(slot, links, &event)
}

/// Hung up while the leg moved: there is no call to give the links to. An
/// answered call has nothing to describe to its new leg.
#[tokio::test]
async fn a_leg_that_moves_after_the_hang_up_changes_nothing() {
    let _server = MockServer::start();
    let mut slot = CallSlot::default();
    assert!(leg_moves(&mut slot, "callLeg2", None).is_none());
    slot.active = Some(answered());
    assert!(leg_moves(&mut slot, "callLeg2", None).is_none());
    assert!(slot.active.is_some());
}

/// An answered call follows its leg (TASK-1042): what is said to the leg
/// goes to the new one from then on. An event of another call moves it
/// nowhere.
#[tokio::test]
async fn an_answered_call_follows_its_own_leg_alone() {
    let server = MockServer::start();
    server.sign_in();
    let (first, second) = (test_call::leg("answered1"), test_call::leg("answered2"));
    server.json("POST", &first, 200, json!({}));
    server.json("POST", &second, 200, json!({}));
    let call = answered();
    let tag = call.call_tag().expect("its tag").to_string();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    // Each new push address is something its leg is told.
    let session = "https://pub-ent-usea-02-t.trouter.teams.microsoft.com/v4/f/def/";
    let mut told = Vec::new();
    for (leg, whose, epid) in [
        ("answered1", tag.as_str(), "ep-2"),
        ("answered2", "another", "ep-3"),
        ("answered2", tag.as_str(), "ep-4"),
    ] {
        assert!(leg_moves(&mut slot, leg, Some(whose)).is_none());
        let moves = links_moves::take(&mut slot, session, epid);
        moves.send_rest(|| true).await;
        told.push([&first, &second].map(|l| server.requests_to(l).len()));
    }
    assert_eq!(told, [[1, 0], [2, 0], [2, 1]]);
}

/// Let in from the lobby, a description the old leg refused is owed to the
/// new one: it's sent there. A move to the leg we're already on (the same
/// event again) owes nothing more, but the call still has its links.
#[tokio::test]
async fn a_moved_leg_is_described_once_and_the_same_leg_not_again() {
    let server = MockServer::start();
    server.sign_in();
    let (old, new) = (
        test_call::l("updateMediaDescriptions"),
        test_call::leg("descriptions2"),
    );
    server.json("POST", &old, 406, json!({}));
    server.json("POST", &new, 200, json!({}));
    let mut call = test_call::call();
    call.admit_from_lobby(&json!({ "links": {} }));
    call.describe_media_request(false, false)
        .await
        .expect("owed to the new leg");
    assert_eq!(server.requests_to(&old).len(), 1);
    let mut slot = CallSlot {
        outgoing: Some(call),
        ..Default::default()
    };
    let (call, sent) = leg_moves(&mut slot, "callLeg2", None).expect("owed");
    // Neither camera nor share is on: that is what the new leg is told.
    assert_eq!(sent, Sending::default());
    call.describe_media_request(sent.camera, sent.sharing)
        .await
        .unwrap();
    assert_eq!(server.requests_to(&new).len(), 1, "told on the new leg");

    assert!(
        leg_moves(&mut slot, "callLeg2", None).is_none(),
        "the leg we're already on isn't told again"
    );
    let call = slot.outgoing.as_ref().expect("the call goes on");
    call.describe_media_request(false, false).await.unwrap();
    assert_eq!(server.requests_to(&new).len(), 2, "still on the new leg");
    assert_eq!(server.requests_to(&old).len(), 1);
}

/// Leave meeting from a breakout room whose hang-up isn't answered: the held
/// main meeting's goes out all the same, and both are waited for (TASK-1360).
#[tokio::test]
async fn the_main_meetings_leave_waits_for_no_answer_to_the_rooms() {
    const WITHIN: std::time::Duration = std::time::Duration::from_secs(10);
    let server = MockServer::start();
    let (room_leg, main_leg) = (test_call::leg("callLeg2"), test_call::leg("callLeg"));
    // Answered only once the test says so.
    let (answer, told) = std::sync::mpsc::channel::<()>();
    let told = std::sync::Mutex::new(told);
    server.on("DELETE", &room_leg, move |_| {
        let _ = told.lock().unwrap().recv();
        Reply::json(200, json!({}))
    });
    server.json("DELETE", &main_leg, 200, json!({}));
    let mut slot = CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    };
    // (The room's leg, told apart from the main meeting's.)
    let _ = leg_moves(&mut slot, "callLeg2", None);
    let leaving = leave_room_and_main(slot.outgoing.take(), test_call::call());
    tokio::pin!(leaving);
    let both_sent = async {
        while server.requests_to(&room_leg).is_empty() || server.requests_to(&main_leg).is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    };
    tokio::select! {
        () = &mut leaving => panic!("done before the room's hang-up was answered"),
        sent = tokio::time::timeout(WITHIN, both_sent) => {
            sent.expect("the main meeting's hang-up went out, the room's still unanswered");
        }
    }
    let early = tokio::time::timeout(std::time::Duration::from_millis(100), &mut leaving).await;
    assert!(early.is_err(), "the room's answer is waited for");
    answer.send(()).expect("the room's hang-up is waiting");
    tokio::time::timeout(WITHIN, leaving)
        .await
        .expect("both answered");
    assert_eq!(server.requests_to(&room_leg).len(), 1);
    assert_eq!(server.requests_to(&main_leg).len(), 1);
}

/// In a breakout room, the main meeting on hold behind it. (On the heap: a
/// slot holds its calls whole.)
fn in_a_room() -> Box<CallSlot> {
    let mut slot = Box::<CallSlot>::default();
    slot.outgoing = Some(test_call::call());
    slot.held_main = Some((
        test_call::call(),
        QString::from("https://example.com/main"),
        QString::from("Main"),
    ));
    slot
}

/// The callback tag of the main meeting in [`in_a_room`].
fn main_tag(slot: &CallSlot) -> String {
    let (main, _, _) = slot.held_main.as_ref().expect("held");
    main.call_tag().to_string()
}

/// Leave room: the room is left, and the main meeting stays in the slot, on
/// hold, until the room has answered; then it's taken with its link and
/// title. A second click meanwhile has nothing more to leave (TASK-1361).
#[test]
fn the_main_meeting_stays_in_the_slot_until_the_room_answered() {
    let _server = MockServer::start();
    let mut slot = in_a_room();
    let tag = main_tag(&slot);
    assert!(!on_the_way_back(&slot), "Leave room isn't pressed yet");
    let (room, main) = leave_from_room(&mut slot, true);
    let room = room.expect("the room is left");
    assert!(main.is_none(), "the main meeting isn't left");
    assert!(slot.is_left_call_event(Some(room.call_tag())));
    assert!(slot.held_main.is_some(), "an exit finds it here");
    assert!(slot.busy(), "a call coming in doesn't take the window");
    assert!(on_the_way_back(&slot), "a second click does nothing");
    // Another way back's meeting isn't this one.
    assert!(comes_back(&mut slot, "another").is_none());
    assert!(on_the_way_back(&slot) && slot.held_main.is_some());

    let (main, url, title) = comes_back(&mut slot, &tag).expect("the way back");
    assert_eq!(main.call_tag(), tag);
    assert_eq!(url.to_string(), "https://example.com/main");
    assert_eq!(title.to_string(), "Main");
    assert!(!on_the_way_back(&slot) && !slot.busy());
}

/// The room refused us: there is no call of it to leave, the main meeting
/// comes back at once.
#[test]
fn back_from_a_room_that_refused_us() {
    let _server = MockServer::start();
    let mut slot = in_a_room();
    slot.outgoing = None;
    let tag = main_tag(&slot);
    let (room, main) = leave_from_room(&mut slot, true);
    assert!(room.is_none() && main.is_none());
    assert!(slot.left_tags.is_empty());
    assert!(comes_back(&mut slot, &tag).is_some());
}

/// Leave meeting takes both, also when Leave room was pressed first and the
/// room hasn't answered: nothing comes back then.
#[test]
fn leave_meeting_takes_the_main_meeting_also_on_the_way_back() {
    let _server = MockServer::start();
    let mut slot = in_a_room();
    let (room, main) = leave_from_room(&mut slot, false);
    assert!(room.is_some() && main.is_some());
    assert!(!on_the_way_back(&slot) && !slot.busy());

    let mut slot = in_a_room();
    let tag = main_tag(&slot);
    let (room, _) = leave_from_room(&mut slot, true);
    assert!(room.is_some());
    let (room, main) = leave_from_room(&mut slot, false);
    assert!(room.is_none(), "it's being left already");
    assert!(main.is_some(), "the main meeting is left now");
    assert!(comes_back(&mut slot, &tag).is_none());
    assert!(!slot.busy(), "the window ends");
}

/// The main meeting ends while the room's answer is out: its end reaches it
/// in the slot, and there is nothing to go back to.
#[test]
fn the_main_meeting_that_ends_meanwhile_doesnt_come_back() {
    let _server = MockServer::start();
    let mut slot = in_a_room();
    let tag = main_tag(&slot);
    let _ = leave_from_room(&mut slot, true);
    let end = json!({ "callAgentPath": "conversation/conversationEnd/", "callTag": tag });
    assert!(tagged_call_logic::is_held_main(&slot, &tag));
    assert!(tagged_call_logic::held_main_ended(
        &mut slot,
        &end.to_string()
    ));
    assert!(comes_back(&mut slot, &tag).is_none());
    assert!(!on_the_way_back(&slot) && !slot.busy(), "the window ends");
}

/// A transfer that goes through while the room's answer is out: its call is
/// the one shown and isn't dropped for the main meeting, which stays on
/// hold. Leave room then leaves that call and goes back.
#[test]
fn a_transfer_that_goes_through_meanwhile_keeps_the_window() {
    let _server = MockServer::start();
    let mut slot = in_a_room();
    let tag = main_tag(&slot);
    let _ = leave_from_room(&mut slot, true);
    slot.transfer_hand_over(&AtomicBool::new(false));
    assert!(slot.held_main.is_some(), "not the call transferred");
    slot.outgoing = Some(test_call::call());
    assert!(comes_back(&mut slot, &tag).is_none());
    assert!(slot.outgoing.is_some() && slot.held_main.is_some());
    assert!(!on_the_way_back(&slot));
    let (transferred, main) = leave_from_room(&mut slot, true);
    assert!(transferred.is_some() && main.is_none());
    assert!(comes_back(&mut slot, &tag).is_some());
}

/// A call answered meanwhile keeps the window too.
#[test]
fn a_call_answered_meanwhile_keeps_the_window() {
    let _server = MockServer::start();
    let mut slot = in_a_room();
    let tag = main_tag(&slot);
    let _ = leave_from_room(&mut slot, true);
    slot.active = Some(answered());
    assert!(comes_back(&mut slot, &tag).is_none());
    assert!(slot.active.is_some() && slot.held_main.is_some());
}

/// Leave room leaves the room first. The main meeting then goes into the
/// slot under one lock, with the mute and the audio the window shows.
#[test]
fn leave_room_goes_back_only_once_the_room_answered() {
    let calling = include_str!("backend_calling.rs");
    let leave = &calling[calling.find("    pub fn leave_room(").unwrap()..];
    let leave = &leave[..leave.find("\n    }\n").unwrap()];
    let mut from = 0;
    for step in [
        "call_handover_logic::on_the_way_back(&slot)",
        "call_handover_logic::leave_from_room(&mut slot, resume);",
        "drop(slot);",
        "call_handover_logic::leave_room_call(room).await;",
        "let mut slot = call_slot().lock().await;",
        "call_handover_logic::comes_back(&mut slot, &back_to)",
        "as_window_shows(&main, true);",
        "window_shows_audio(main.audio_on());",
        "slot.outgoing = Some(main);",
    ] {
        let at = leave[from..]
            .find(step)
            .unwrap_or_else(|| panic!("missing, or too early: {step}"));
        from += at + step.len();
    }
}

const ASKED: Turns = Turns {
    camera: 4,
    share: 7,
};
const BOTH: Sending = Sending {
    camera: true,
    sharing: true,
};

/// The new leg wasn't told: what we sent then stops, but not a camera or
/// share switched since.
#[test]
fn a_failed_description_stops_only_what_it_was_of() {
    let newer_camera = Turns { camera: 5, ..ASKED };
    let newer_share = Turns { share: 8, ..ASKED };
    let camera = Sending {
        camera: true,
        sharing: false,
    };
    let sharing = Sending {
        camera: false,
        sharing: true,
    };
    for (sent, now, off) in [
        (BOTH, ASKED, BOTH),
        (BOTH, newer_camera, sharing),
        (BOTH, newer_share, camera),
        (camera, newer_share, camera),
        (camera, newer_camera, Sending::default()),
        (sharing, newer_share, Sending::default()),
        // What wasn't on isn't stopped.
        (Sending::default(), ASKED, Sending::default()),
    ] {
        assert_eq!(sent.unless_newer(ASKED, now), off, "{sent:?} {now:?}");
        assert_eq!(sent.shown_off(true, ASKED, now), off, "{sent:?} {now:?}");
        // Hung up, or another call shown: the window is that one's.
        assert_eq!(sent.shown_off(false, ASKED, now), Sending::default());
    }
}

/// The turns are the camera's and the share's, each its own.
#[test]
fn the_turns_are_read_each_from_its_own_count() {
    // (Other tests may take turns meanwhile: they only grow.)
    let before = Turns::now();
    CAMERA_TURNS.fetch_add(1_000, Ordering::SeqCst);
    let camera = Turns::now();
    assert!(camera.camera >= before.camera + 1_000);
    assert!(camera.share < before.share + 1_000);
    SHARE_TURNS.fetch_add(1_000, Ordering::SeqCst);
    let both = Turns::now();
    assert!(both.share >= before.share + 1_000);
    assert!(both.camera < camera.camera + 1_000);
}

#[test]
fn the_status_line_says_the_share_before_the_camera() {
    let text = |camera, sharing| Sending { camera, sharing }.failure_text();
    let share = Some(tr("Couldn't share your content"));
    assert_eq!(text(true, true), share);
    assert_eq!(text(false, true), share);
    assert_eq!(text(true, false), Some(tr("Your camera failed")));
    assert_eq!(text(false, false), None);
}

fn completion(v: serde_json::Value) -> Option<TransferEvent> {
    TransferEvent::read(
        &json!({
            "callAgentPath": "call/transferCompletion/",
            "body": { "transferCompletion": v },
        })
        .to_string(),
    )
}

fn failed(phrase: &str) -> Option<TransferEvent> {
    Some(TransferEvent::Outcome(Err(phrase.into())))
}

const TAKEN: Option<TransferEvent> = Some(TransferEvent::Outcome(Ok(())));

/// The completion's code says whether they took the call; its phrase, why
/// not, whatever the code.
#[test]
fn a_transfers_outcome_is_its_completions_code_and_phrase() {
    assert_eq!(completion(json!({ "code": 0 })), TAKEN);
    // Only 0 says they took it (Teams); without it the call stays with us.
    assert_eq!(
        completion(json!({ "code": 200, "phrase": "OK" })),
        failed("OK")
    );
    assert_eq!(completion(json!({})), failed("Transfer failed"));
    assert_eq!(
        completion(json!({ "code": 486, "phrase": "Busy" })),
        failed("Busy")
    );
    // Failed without a reason: a phrase of our own.
    assert_eq!(
        completion(json!({ "code": 486 })),
        failed("Transfer failed")
    );
    // A code nobody knows is a failure like the others.
    assert_eq!(
        completion(json!({ "code": 300 })),
        failed("Transfer failed")
    );
    assert_eq!(
        completion(json!({ "code": 987_654, "phrase": "New one" })),
        failed("New one")
    );
}

/// An outcome tagged for a call that has ended says nothing of the call
/// shown now; an untagged one is the shown call's, as ever.
#[test]
fn an_outcome_counts_for_its_own_call() {
    let _server = MockServer::start();
    let _serial = CANCEL_PLACING_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let with = |active, outgoing| CallSlot {
        active,
        outgoing,
        ..Default::default()
    };
    // (Their tags: "a1b2c3d4e5f6" and "1234".)
    let shown_answered = with(Some(answered()), None);
    let shown_placed = with(None, Some(test_call::call()));
    for (slot, own, other) in [
        (&shown_answered, "a1b2c3d4e5f6", "1234"),
        (&shown_placed, "1234", "a1b2c3d4e5f6"),
    ] {
        assert!(outcome_counts(slot, Some(own)), "{own}");
        assert!(outcome_counts(slot, None), "untagged, {own}");
        assert!(!outcome_counts(slot, Some(other)), "{own} ended by {other}");
    }
    // The call has ended already: its outcome is still told, unless
    // another one rings.
    let mut slot = CallSlot::default();
    assert!(outcome_counts(&slot, Some("1234")));
    ring_replacement(&mut slot, replacement("r-1", "8:orgid:bob", "Bob"));
    assert!(!outcome_counts(&slot, Some("1234")), "a call that rings");
    assert!(outcome_counts(&slot, None));
}

/// A hold for a merge or a consult of ours isn't yours, and a call without
/// media (a test's) is on none.
#[test]
fn only_your_own_hold_leaves_a_replacement() {
    assert!(is_your_hold(true, true));
    for (counts, held) in [(true, false), (false, true), (false, false)] {
        assert!(!is_your_hold(counts, held), "{counts} {held}");
    }
    let _server = MockServer::start();
    let mut slot = CallSlot::default();
    assert!(!on_your_hold(&mut slot));
    slot.active = Some(answered());
    assert!(!on_your_hold(&mut slot));
}

/// Where on_call_event asks: before anything of the call shown is touched,
/// in the same lock.
#[test]
fn holds_and_outcomes_are_asked_about_first() {
    let source = include_str!("backend.rs");
    let from = |what: &str| {
        let at = source.find(what).unwrap_or_else(|| panic!("{what}"));
        &source[at..]
    };
    let asked_first = |part: &str, asks: &str, then: &str| {
        let lock = part.find("call_slot().lock().await;").expect("the lock");
        let asks = part
            .find(asks)
            .unwrap_or_else(|| panic!("not asked: {asks}"));
        let then = part.find(then).unwrap_or_else(|| panic!("{then}"));
        assert!(lock < asks && asks < then, "{asks} {then}");
        assert!(part[asks..then].contains("return;"));
        assert!(!part[asks..then].contains(".lock()"));
    };
    let replaces = include_str!("call_replacement_logic.rs");
    let hold = replaces.find("on_your_hold(slot)").expect("a hold");
    let taken = replaces.find("take_replaced(slot)").expect("the take");
    // (Before its events count as a left call's: it goes on.)
    let left = replaces
        .find("    leave_behind(slot, call, tag);")
        .expect("left");
    assert!(hold < left && left < taken);
    assert!(replaces[hold..left].contains("return Replacement::Left;"));
    let outcome = "outcome_counts(&slot, call_tag.as_deref())";
    asked_first(
        from("park_pickup_code(json) {\n"),
        outcome,
        "slot.drop_shown()",
    );
    asked_first(
        from("TransferEvent::Accepted) => {\n"),
        outcome,
        "Some(Ok(()))",
    );
    let outcomes = from("if let Some(outcome) = outcome {\n");
    asked_first(outcomes, outcome, "slot.drop_shown()");
    asked_first(
        &outcomes[outcomes.find("Err(phrase) => {").unwrap()..],
        outcome,
        "transfer_failed(&mut slot)",
    );
}

#[test]
fn an_acceptance_is_told_from_the_outcome_and_other_events() {
    let read = |v: serde_json::Value| TransferEvent::read(&v.to_string());
    let acceptance = json!({
        "callAgentPath": "call/transferAcceptance/",
        "body": { "transferAcceptance": {} },
    });
    assert_eq!(read(acceptance), Some(TransferEvent::Accepted));
    // Both in one: the outcome counts.
    let both = json!({ "transferAcceptance": {}, "transferCompletion": { "code": 0 } });
    assert_eq!(read(both), TAKEN);
    let end = json!({ "callAgentPath": "call/end/", "body": { "callEnd": { "code": 0 } } });
    assert_eq!(read(end), None);
    assert_eq!(TransferEvent::read("not JSON"), None);
}

/// Only a blind transfer that is out ends with its acceptance; a consult's
/// or voicemail's waits for the completion, and a failed one's comes too
/// late.
#[test]
fn an_acceptance_ends_only_a_blind_transfer_that_is_out() {
    let mut slot = CallSlot::default();
    assert!(!acceptance_ends(&slot));
    slot.blind_transfer_out = true;
    assert!(acceptance_ends(&slot));
    transfer_failed(&mut slot);
    assert!(!acceptance_ends(&slot), "it failed: no longer out");
}

fn target() -> teams_cli::calling::consult::Person {
    teams_cli::calling::consult::Person {
        mri: "8:orgid:ann".into(),
        name: "Ann".into(),
    }
}

/// They took the call: the consult call it replaced is over with it and is
/// left.
#[test]
fn a_transfer_taken_ends_the_consult_call() {
    use teams_cli::calling::consult::Consult;
    let _server = MockServer::start();
    let mut slot = CallSlot {
        consult: Some(test_call::call()),
        consult_tag: Some("1234".into()),
        consult_state: Consult::Transferring { target: target() },
        ..Default::default()
    };
    let left = consult_replaced(&mut slot).expect("the consult call, to be hung up");
    assert_eq!(left.call_tag(), "1234");
    assert!(slot.consult.is_none());
    assert_eq!(slot.consult_tag, None);
    assert_eq!(slot.consult_state, Consult::Idle);
}

/// The consult call goes on when its transfer (or merge) failed; one that
/// still rings goes on ringing (a failure that comes before the answer).
#[test]
fn a_failed_transfer_leaves_the_consult_call_as_it_can() {
    use teams_cli::calling::consult::Consult;
    let connected = || Consult::Connected { target: target() };
    let placing = || Consult::Placing { target: target() };
    for (state, then) in [
        (Consult::Transferring { target: target() }, connected()),
        (Consult::Merging { target: target() }, connected()),
        (connected(), connected()),
        (placing(), placing()),
        (Consult::Idle, Consult::Idle),
    ] {
        let mut slot = CallSlot {
            consult_tag: Some("1234".into()),
            consult_state: state,
            blind_transfer_out: true,
            ..Default::default()
        };
        transfer_failed(&mut slot);
        assert_eq!(slot.consult_state, then);
        assert_eq!(slot.consult_tag.as_deref(), Some("1234"));
        assert!(!slot.blind_transfer_out);
    }
}

/// An outcome after the call's end: no call or consult is left to end, and
/// a failure isn't said over a window that shows no transfer.
#[test]
fn an_outcome_after_the_end_finds_nothing_to_leave() {
    let mut slot = CallSlot::default();
    let dropped = slot.drop_shown();
    assert!(dropped.active.is_none() && dropped.outgoing.is_none());
    assert!(consult_replaced(&mut slot).is_none());
    assert!(slot.left_tags.is_empty());

    assert!(failure_shows("transferring"));
    for shown in ["", "failed"] {
        assert!(!failure_shows(shown), "{shown:?}");
    }
}
