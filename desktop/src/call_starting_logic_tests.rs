// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call left while it is started (call_starting_logic.rs): accepted by
//! then or not, it is hung up as its media connects, never shown and never
//! heard, and what was held behind it, or placed after it, isn't touched.

use super::*;
use call_waiting::{Held, restore_in_slot};
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;
use tokio::sync::oneshot::Receiver;

/// The starting call's cancel and mute are the process's: the tests on them
/// one at a time.
fn alone() -> [std::sync::MutexGuard<'static, ()>; 2] {
    [&join_audio_tests::SHARED, &CANCEL_PLACING_TESTS]
        .map(|one| one.lock().unwrap_or_else(|e| e.into_inner()))
}

fn wait<T>(work: impl Future<Output = T>) -> T {
    let one = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    one.expect("a runtime").block_on(work)
}

/// A start as `place_and_show` begins it: its id, what withdraws it, and its
/// mute (the mic on).
fn starts() -> (
    u64,
    Receiver<()>,
    std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    let mute = begin_mute(false);
    let (cancel, withdrawn) = tokio::sync::oneshot::channel();
    (set_cancel_placing(cancel), withdrawn, mute)
}

/// How often the test call was asked to end (its leg), and the other one.
fn ends(server: &MockServer) -> [usize; 2] {
    let other = format!("{}/callLeg/", test_call::OTHER_LEG);
    [test_call::leg("callLeg"), other].map(|leg| server.requests_to(&leg).len())
}

fn server() -> MockServer {
    let server = MockServer::start();
    let other = format!("{}/callLeg/", test_call::OTHER_LEG);
    for leg in [test_call::leg("callLeg"), other] {
        server.json("DELETE", &leg, 200, json!({}));
    }
    server
}

fn tag_shown(slot: &CallSlot) -> Option<&str> {
    slot.outgoing.as_ref().map(OutgoingCall::call_tag)
}

/// Accepted, its media still connecting, as Leave is pressed: one hang-up
/// goes, the slot stays empty, and the mic was shut from the press on. The
/// same whether the engine still holds the cancel's receiver by then (the
/// send succeeds, and nobody reads it) or has dropped it.
#[test]
fn a_call_left_as_its_media_connects_is_hung_up_and_goes_into_no_slot() {
    let _alone = alone();
    for dropped in [false, true] {
        let server = server();
        let mut slot = CallSlot::default();
        let (id, withdrawn, mute) = starts();
        let withdrawn = (!dropped).then_some(withdrawn);

        let cancel = leave_pressed().expect("a call was being started");
        assert!(mute.load(Ordering::SeqCst), "still heard after Leave");
        assert!(starting_mute().is_none(), "a click opens its mic again");
        assert_eq!(cancel.send(()).is_ok(), withdrawn.is_some());

        // Its media is there: the end of the start.
        assert!(over(id).is_none(), "the call left is taken on");
        let call = left(&mut slot, Some(test_call::call()), restore_in_slot);
        assert!(slot.outgoing.is_none() && !slot.busy());
        assert!(slot.is_left_call_event(Some("1234")), "its events are ours");
        assert_eq!(ends(&server), [0, 0], "asked with the slot held");
        wait(hang_up(call));
        assert_eq!(ends(&server), [1, 0]);
    }
}

/// Withdrawn before it was accepted: there is no call to hang up.
#[test]
fn a_call_left_before_it_is_accepted_ends_with_nothing_to_hang_up() {
    let _alone = alone();
    let server = server();
    let mut slot = CallSlot::default();
    let (id, mut withdrawn, mute) = starts();
    let cancel = leave_pressed().expect("a call was being started");
    assert!(cancel.send(()).is_ok() && withdrawn.try_recv().is_ok());
    assert!(mute.load(Ordering::SeqCst));
    assert!(over(id).is_none());
    let call = left(&mut slot, None, restore_in_slot);
    assert!(call.is_none() && slot.left_tags.is_empty());
    wait(hang_up(call));
    assert_eq!(ends(&server), [0, 0]);
}

/// Started over a call on hold (a waiting one answered): that one comes
/// back once, still on hold, and isn't hung up.
#[test]
fn the_call_held_behind_a_start_that_was_left_comes_back() {
    let _alone = alone();
    let server = server();
    for connects in [true, false] {
        let mut slot = CallSlot {
            outgoing: Some(test_call::other_call()),
            ..Default::default()
        };
        Held::hold_shown_for_tests(&mut slot);
        assert!(tag_shown(&slot).is_none());
        let (id, _withdrawn, _mute) = starts();
        assert!(goes_on_beside(&slot));
        drop(leave_pressed());
        assert!(over(id).is_none());
        let call = connects.then(test_call::call);
        wait(hang_up(left(&mut slot, call, restore_in_slot)));
        assert_eq!(tag_shown(&slot), Some("5678"), "the held call is gone");
        assert!(slot.waiting_held.is_none());
    }
    assert_eq!(ends(&server), [1, 0]);
}

/// A call placed right after a Leave, still being placed or shown by the
/// time the first one connects, keeps its cancel, its mic, its window and
/// its slot; what is held stays held behind it.
#[test]
fn a_call_placed_after_the_one_left_is_not_touched() {
    let _alone = alone();
    let server = server();
    for shown in [false, true] {
        let mut slot = CallSlot::default();
        let (first, _withdrawn, _mute) = starts();
        drop(leave_pressed());
        let (second, mut second_withdrawn, second_mute) = starts();
        let stands = shown.then(|| {
            let stands = over(second).expect("nobody left it");
            slot.outgoing = Some(test_call::other_call());
            stands
        });

        assert!(over(first).is_none(), "the call left takes its place");
        assert!(goes_on_beside(&slot));
        let call = left(&mut slot, Some(test_call::call()), |_| {
            panic!("a held call came back over it")
        });
        wait(hang_up(call));

        let shows = tag_shown(&slot).map(str::to_string);
        assert_eq!(shows.as_deref(), shown.then_some("5678"));
        assert!(!second_mute.load(Ordering::SeqCst), "its mic was shut");
        assert!(second_withdrawn.try_recv().is_err(), "it was withdrawn");
        let stands = stands.or_else(|| over(second)).expect("nobody left it");
        assert!(stands.still(), "its window isn't shown");
        end_start(&second_mute);
    }
    assert_eq!(ends(&server), [2, 0]);
}

/// Left as it went back to the main meeting's conversation, which didn't
/// take it: that conversation is left too, once. (Its Leave found it in no
/// slot, and nobody else would leave it.) The main meeting held behind a
/// room goes on beside the room's start.
#[tokio::test]
async fn a_conversation_kept_for_the_way_back_is_left_with_its_start() {
    struct NoEndpoint;
    impl Drop for NoEndpoint {
        fn drop(&mut self) {
            teams_cli::trouter::test_endpoint::set(None);
        }
    }
    let _clear = NoEndpoint;
    let server = MockServer::start();
    server.sign_in();
    let at = (test_call::SURL.into(), test_call::EP.into());
    teams_cli::trouter::test_endpoint::set(Some(at));
    let leave = test_call::l("leave");
    let links = json!({ "links": { "leave": leave } });
    server.json("POST", test_call::CONV, 200, links);
    server.json("POST", &leave, 200, json!({}));
    let join = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_main%40thread.v2/0";
    let link = outgoing::MeetingLink::parse(join).expect("a meeting's link");
    let kept = outgoing::keep_conversation(join, &link, test_call::CONV).await;
    leave_kept(None).await;
    assert_eq!(server.requests_to(&leave).len(), 0);
    leave_kept(Some(kept.expect("kept"))).await;
    assert_eq!(server.requests_to(&leave).len(), 1);
}

#[test]
fn a_main_meeting_on_hold_goes_on_beside_its_rooms_start() {
    let _alone = alone();
    let _server = server();
    let mut slot = CallSlot::default();
    assert!(!goes_on_beside(&slot));
    let main = (test_call::call(), QString::default(), QString::default());
    slot.held_main = Some(main);
    assert!(goes_on_beside(&slot));
}

/// An answer left as its media connects: its late events are nobody's.
#[test]
fn an_answered_call_that_was_left_has_no_events_of_ours() {
    let _alone = alone();
    let mut slot = CallSlot::default();
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let call = call.tagged_for_tests(Some("a1b2c3d4e5f6"));
    let (id, _withdrawn, mute) = starts();
    drop(leave_pressed());
    assert!(over(id).is_none() && mute.load(Ordering::SeqCst));
    left_answered(&mut slot, &call);
    assert!(slot.is_left_call_event(Some("a1b2c3d4e5f6")));
    assert!(!back_to_held(&mut slot, restore_in_slot), "none was held");
}

/// A start nobody left: its call is taken on, and its own mute is as it was.
/// Leave or End meeting pressed after that, before the window shows it: the
/// window doesn't show it any more.
#[test]
fn a_call_left_before_the_window_shows_it_is_not_shown() {
    let _alone = alone();
    let presses: [fn(); 2] = [|| drop(leave_pressed()), note_leave];
    for press in presses {
        let (id, _withdrawn, mute) = starts();
        let stands = over(id).expect("nobody left it");
        end_start(&mute);
        assert!(!mute.load(Ordering::SeqCst) && cancel_placing().is_none());
        assert!(stands.still());
        press();
        assert!(!stands.still(), "shown after it was left");
        assert!(!mute.load(Ordering::SeqCst), "not a start's any more");
        assert!(over(id).is_none(), "it is over once");
    }
}

/// Each start (placed, a group's or channel's, joined, the pre-join's call,
/// answered) asks whether it was left under the slot's lock its call is
/// stored in, and again as the window is to show it; and Leave, End meeting,
/// End consult and Leave room do their part at the press.
#[test]
fn every_start_asks_and_every_press_tells() {
    let calling = include_str!("backend_calling.rs");
    let body = |from: &str| {
        let at = calling.find(from).unwrap_or_else(|| panic!("{from}"));
        &calling[at..at + calling[at..].find("\n    }\n").unwrap()]
    };
    let in_order = |from: &str, steps: &[&str]| {
        let (body, mut at) = (body(from), 0);
        for step in steps {
            let next = body[at..].find(step);
            at += next.unwrap_or_else(|| panic!("{from}: missing, or too early: {step}"))
                + step.len();
        }
    };
    let lock = "let mut slot = call_slot().lock().await;";
    for (start, id, stored, shown) in [
        (
            "    pub(super) fn place_and_show(",
            "placing_id",
            "slot.outgoing = Some(call);",
            r#"set_call_state(QString::from("connected"));"#,
        ),
        (
            "    pub(super) fn start_group_call_as(",
            "placing_id",
            "slot.outgoing = Some(call);",
            r#"set_call_state(QString::from("connected"));"#,
        ),
        (
            "    pub(super) fn start_meeting_join(",
            "placing_id",
            "slot.outgoing = Some(call);",
            "show_joined(view, in_lobby);",
        ),
        (
            "    pub(super) fn join_meeting_picked(",
            "placing_id",
            "slot.outgoing = Some(call);",
            "show_joined(view, in_lobby);",
        ),
        (
            "    pub(super) fn answer_rung(",
            "answering_id",
            "slot.active = Some(active);",
            r#"set_call_state(QString::from("connected"));"#,
        ),
    ] {
        let asked = format!("call_starting::over({id})");
        let still = match start {
            "    pub(super) fn answer_rung(" => "Stands::still)",
            _ => "!stands.still()",
        };
        in_order(start, &[asked.as_str(), stored, still, shown]);
        // (No other lock between the question and the store.)
        let body = body(start);
        let (asked, stored) = (body.find(&asked).unwrap(), body.find(stored).unwrap());
        assert!(body[..asked].contains(lock), "{start}");
        assert!(!body[asked..stored].contains(lock), "{start}");
    }
    let begun = calling.matches("= set_cancel_placing(").count();
    assert_eq!(begun, 5, "a start that isn't looked at here");

    in_order(
        "    pub(super) fn start_meeting_join(",
        &[
            "let begun = call_starting::Stands::now();",
            "&& renew_cancel_placing(placing_id, retry_tx)",
            "&call_tag, how, retry_rx)",
            "let unused = kept.filter(|_| result.is_err());",
            "call_starting::over(placing_id) else {",
            "!begun.still() && call_waiting::restore(",
            "call_starting::hang_up(call).await;",
            "call_starting::leave_kept(unused).await;",
            "return;",
            "slot.kept_main = Some(k);",
            "match result {",
        ],
    );
    in_order(
        "    pub fn hang_up(mut self",
        &[
            "let placing = call_starting::leave_pressed();",
            "runtime().spawn(",
            "if let Some(cancel) = placing {",
            "return;",
            "pressed.take_left(",
        ],
    );
    in_order(
        "    pub fn end_meeting(mut self",
        &[
            "if cancel_placing().is_some() {",
            "self.hang_up();",
            "return;",
            "call_starting::note_leave();",
            "runtime().spawn(",
        ],
    );
    in_order(
        "    pub fn leave_room(",
        &[
            "let joining = cancel_placing().take();",
            "if joining.is_some() {",
            "call_starting::shut_mute();",
            "let stands = call_starting::Stands::now();",
            "runtime().spawn(",
            "slot.moved_from.take()",
            "let held = slot.held_main.take();",
            // (Let go of only while a room is hung up.)
            "if let Some(room) = room {",
            "drop(slot);",
            "slot = call_slot().lock().await;",
            "let Some((mut main, url, title)) = held else {",
            "if !resume {",
            "drop(slot);",
            "return;",
            "if !stands.still() {",
            "slot.outgoing = Some(main);",
            "if !stands.still() {",
            "show_joined(view, false);",
        ],
    );
    for (moves, then) in [
        ("    pub fn move_meeting(", "start_meeting_join("),
        ("    pub fn join_room_holding_main(", "start_meeting_join("),
    ] {
        in_order(
            moves,
            &[
                "let stands = call_starting::Stands::now();",
                "runtime().spawn(",
                "if !stands.still() {",
                "return;",
                then,
            ],
        );
    }
    in_order(
        "    pub fn consult_end(",
        &["call_starting::shut_mute();", "runtime().spawn("],
    );
    let ours = "if slot.consult_tag.as_deref() != Some(tag.as_str()) {";
    in_order(
        "    pub fn consult_call(",
        &[
            "if !call_consult::goes_out(&mut slot, &tag, &first, generation) {",
            "return;",
            "begin_mute(",
            ours,
            "call_starting::left(",
            "return;",
            "slot.consult = Some(call);",
        ],
    );
}

/// Let in from the main meeting's lobby, or put there as the room ends: the
/// room is taken out and the main meeting put in within one hold of the
/// slot, so a Leave finds one of them.
#[test]
fn the_meeting_that_takes_over_from_its_room_is_never_in_no_slot() {
    let backend = include_str!("backend.rs");
    for (from, shown) in [
        (
            "let in from the main meeting's lobby;",
            "show_joined(view, false);",
        ),
        (
            "the room ended; waiting in the main meeting's lobby",
            "show_joined(view, true);",
        ),
    ] {
        let way = &backend[backend.find(from).unwrap()..];
        let stored = way.find("slot.outgoing = Some(call);").unwrap();
        assert!(!way[..stored].contains("drop(slot);"), "{from}");
        assert!(!way[..stored].contains("call_slot()"), "{from}");
        let shown = way.find(shown).unwrap();
        let asked = way[..shown].matches("if call_starting::window_over() {");
        assert_eq!(asked.count(), 2, "{from}");
    }
}
