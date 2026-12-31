// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which call a press of Leave or End meeting, or what the window asks of
//! its meeting, is for (call_pressed_logic.rs): the one shown at the press,
//! whatever the slot holds by the press's turn.

use super::*;
use call_waiting::{Held, restore_in_slot};
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;

/// The meeting Leave or End meeting is pressed in, in the window.
fn in_meeting() -> CallSlot {
    CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    }
}

fn answered(tag: &str) -> ActiveCall {
    ActiveCall::invited_for_tests(json!({ "links": {} }), None).tagged_for_tests(Some(tag))
}

/// The meeting pressed, taken while `held` waited on hold (the last one the
/// newest).
fn over(held: Vec<(Option<ActiveCall>, Option<OutgoingCall>)>) -> CallSlot {
    let mut slot = CallSlot::default();
    for (active, outgoing) in held {
        slot.active = active;
        slot.outgoing = outgoing;
        Held::hold_shown_for_tests(&mut slot);
    }
    slot.outgoing = Some(test_call::call());
    slot
}

fn pressed(slot: &CallSlot) -> Pressed {
    Pressed::now(&CallIds::of(slot))
}

/// The meeting shown ends by itself: the call held behind it is shown
/// (on_call_event's call end).
fn ends_by_itself(slot: &mut CallSlot) {
    assert!(slot.outgoing.take().is_some());
    assert!(restore_in_slot(slot), "a call was held behind it");
}

fn tag_shown(slot: &CallSlot) -> Option<String> {
    let placed = slot.outgoing.as_ref().map(|c| c.call_tag().to_string());
    placed.or_else(|| Some(slot.active.as_ref()?.call_tag()?.to_string()))
}

fn held_tags(slot: &CallSlot) -> Vec<String> {
    call_waiting::held_calls(slot)
        .filter_map(Held::tag)
        .collect()
}

/// What End meeting sends, as `end_meeting` does with what it took.
async fn send(ending: EndMeeting) {
    match ending {
        EndMeeting::ForEveryone(call) => call.end_for_everyone().await.expect("ended"),
        EndMeeting::Leave(call) => call.hang_up().await.expect("left"),
        EndMeeting::HangUp(call) => hang_up_answered(*call).await,
        EndMeeting::Nothing => {}
    }
}

/// The meeting ended by itself just before the press had its turn, another
/// meeting on hold behind it: that one is back, and neither ended for
/// everyone nor left.
#[tokio::test]
async fn the_meeting_held_behind_one_that_ended_is_not_ended_in_its_place() {
    let server = MockServer::start();
    for url in [test_call::CONV, test_call::OTHER_CONV, test_call::OTHER_LEG] {
        server.json("DELETE", url, 200, json!({}));
    }
    let mut slot = over(vec![(None, Some(test_call::other_call()))]);
    let press = pressed(&slot);
    ends_by_itself(&mut slot);
    assert_eq!(press.at(&slot), At::Gone);

    send(press.take_ended(&mut slot, |_| panic!("no call went"))).await;
    assert_eq!(tag_shown(&slot).as_deref(), Some("5678"), "End took it");
    let (placed, active) = press.take_left(&mut slot, |_| panic!("no call went"));
    assert!(placed.is_none() && active.is_none(), "Leave took it");
    assert_eq!(tag_shown(&slot).as_deref(), Some("5678"));
    for url in [test_call::CONV, test_call::OTHER_CONV, test_call::OTHER_LEG] {
        assert!(server.requests_to(url).is_empty(), "asked: {url}");
    }
}

/// The same with an answered call on hold: it goes on.
#[test]
fn the_answered_call_held_behind_a_meeting_that_ended_goes_on() {
    let _server = MockServer::start();
    let mut slot = over(vec![(Some(answered("aaaaaaaaaaaa")), None)]);
    let press = pressed(&slot);
    ends_by_itself(&mut slot);
    let ending = press.take_ended(&mut slot, |_| panic!("no call went"));
    assert!(matches!(ending, EndMeeting::Nothing), "End hung it up");
    let (placed, active) = press.take_left(&mut slot, |_| panic!("no call went"));
    assert!(placed.is_none() && active.is_none(), "Leave hung it up");
    assert_eq!(tag_shown(&slot).as_deref(), Some("aaaaaaaaaaaa"));
}

/// Two calls on hold: once the meeting ended by itself, the newer is shown
/// and the older still held behind it. Pressed in time, the meeting goes and
/// the newer comes back.
#[test]
fn of_two_held_calls_the_newer_comes_back_and_the_older_stays_held() {
    let _server = MockServer::start();
    let two = || {
        over(vec![
            (Some(answered("aaaaaaaaaaaa")), None),
            (Some(answered("bbbbbbbbbbbb")), None),
        ])
    };
    for by_itself in [true, false] {
        for end in [false, true] {
            let mut slot = two();
            let press = pressed(&slot);
            if by_itself {
                ends_by_itself(&mut slot);
            }
            let went = if end {
                match press.take_ended(&mut slot, restore_in_slot) {
                    EndMeeting::ForEveryone(call) => Some(call.call_tag().to_string()),
                    EndMeeting::Nothing => None,
                    _ => panic!("another call was left"),
                }
            } else {
                let (placed, active) = press.take_left(&mut slot, restore_in_slot);
                assert!(active.is_none(), "a held call was left");
                placed.map(|c| c.call_tag().to_string())
            };
            let what = format!("by itself: {by_itself}, End: {end}");
            assert_eq!(went.as_deref(), (!by_itself).then_some("1234"), "{what}");
            assert_eq!(tag_shown(&slot).as_deref(), Some("bbbbbbbbbbbb"), "{what}");
            assert_eq!(held_tags(&slot), ["aaaaaaaaaaaa"], "{what}");
        }
    }
}

/// Another call accepted over the meeting just before the press had its
/// turn: the meeting pressed goes, off hold, and that call stays, connected
/// or still being answered. An older held call stays held.
#[tokio::test]
async fn a_meeting_on_hold_by_then_is_still_the_one_to_go() {
    let server = MockServer::start();
    server.json("DELETE", test_call::CONV, 200, json!({}));
    for (connected, end) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut slot = over(vec![(Some(answered("aaaaaaaaaaaa")), None)]);
        let press = pressed(&slot);
        Held::hold_shown_for_tests(&mut slot);
        if connected {
            slot.active = Some(answered("cccccccccccc"));
        }
        assert_eq!(press.at(&slot), At::Held);
        let no_return = |_: &mut CallSlot| panic!("the call shown stays");
        let went = if end {
            match press.take_ended(&mut slot, no_return) {
                EndMeeting::ForEveryone(call) => *call,
                _ => panic!("the meeting on hold wasn't ended"),
            }
        } else {
            let (placed, active) = press.take_left(&mut slot, no_return);
            assert!(active.is_none(), "the call accepted was left");
            placed.expect("the meeting on hold wasn't left")
        };
        assert_eq!(went.call_tag(), "1234");
        let shown = connected.then_some("cccccccccccc");
        assert_eq!(tag_shown(&slot).as_deref(), shown);
        assert_eq!(held_tags(&slot), ["aaaaaaaaaaaa"]);
        // Its late events are its own.
        assert!(slot.is_left_call_event(Some("1234")));
        assert!(slot.left_calls.iter().any(|id| id == test_call::CALL_ID));
        if end {
            send(EndMeeting::ForEveryone(Box::new(went))).await;
        }
    }
    assert_eq!(server.requests_to(test_call::CONV).len(), 2);
}

/// A call that took the pressed one's place without having been on hold (a
/// transfer's replacement) goes with it, and the held call comes back; but
/// End meeting only leaves it: it isn't the meeting End was pressed in.
#[tokio::test]
async fn a_call_in_its_place_is_left_but_not_ended_for_everyone() {
    let server = MockServer::start();
    let leg = format!("{}/callLeg/", test_call::OTHER_LEG);
    server.json("DELETE", &leg, 200, json!({}));
    let held = || vec![(Some(answered("aaaaaaaaaaaa")), None)];

    let mut slot = over(held());
    let press = pressed(&slot);
    slot.outgoing = Some(test_call::other_call());
    assert_eq!(press.at(&slot), At::Replaced);
    let ending = press.take_ended(&mut slot, restore_in_slot);
    assert!(matches!(ending, EndMeeting::Leave(_)));
    send(ending).await;
    assert_eq!(server.requests_to(&leg).len(), 1);
    assert!(server.requests_to(test_call::OTHER_CONV).is_empty());
    assert_eq!(tag_shown(&slot).as_deref(), Some("aaaaaaaaaaaa"));

    // One we answer: hung up, and the held call is back all the same.
    for end in [true, false] {
        let mut slot = over(held());
        let press = pressed(&slot);
        slot.outgoing = None;
        slot.active = Some(answered("dddddddddddd"));
        let left = if end {
            match press.take_ended(&mut slot, restore_in_slot) {
                EndMeeting::HangUp(call) => *call,
                _ => panic!("the replacement goes on"),
            }
        } else {
            let (_, active) = press.take_left(&mut slot, restore_in_slot);
            active.expect("the replacement goes on")
        };
        assert_eq!(left.call_tag(), Some("dddddddddddd"));
        assert_eq!(tag_shown(&slot).as_deref(), Some("aaaaaaaaaaaa"));
        assert!(held_tags(&slot).is_empty());
        assert!(slot.is_left_call_event(Some("dddddddddddd")));
    }
}

/// Pressed with no call in the slot yet: the call being answered goes once
/// it is there, but not the one it was accepted over, back on the screen
/// because the answer failed. A meeting published ahead of its place in the
/// slot is known by its id.
#[test]
fn a_press_before_the_call_is_in_the_slot() {
    let _server = MockServer::start();
    let mut slot = in_meeting();
    Held::hold_shown_for_tests(&mut slot);
    let press = pressed(&slot);
    // The answer failed: back to the meeting.
    assert!(restore_in_slot(&mut slot));
    assert_eq!(press.at(&slot), At::Gone);
    // It came: left, and the meeting is back.
    Held::hold_shown_for_tests(&mut slot);
    slot.active = Some(answered("cccccccccccc"));
    assert_eq!(press.at(&slot), At::Replaced);
    let (placed, active) = press.take_left(&mut slot, restore_in_slot);
    assert!(placed.is_none() && active.is_some());
    assert_eq!(tag_shown(&slot).as_deref(), Some("1234"));

    let ahead = CallIds {
        placed: Some(placed_ids(&test_call::call())),
        ..Default::default()
    };
    let press = Pressed::now(&ahead);
    assert_eq!(press.at(&in_meeting()), At::Shown);
    let mut other = in_meeting();
    other.outgoing = Some(test_call::other_call());
    assert_eq!(press.at(&other), At::Replaced);
    assert_eq!(press.at(&CallSlot::default()), At::Replaced);
}

/// Leave on all devices asks for the call pressed: shown, or on hold by
/// then; not for a call that came back in its place. An answered call has
/// nothing to ask: it is left only while the window still shows it.
#[test]
fn leave_on_all_devices_asks_for_the_call_pressed() {
    let _server = MockServer::start();
    let mut slot = over(vec![(None, Some(test_call::other_call()))]);
    let press = pressed(&slot);
    let id = |slot: &mut CallSlot| press.placed(slot).map(|c| c.call_id().to_string());
    assert_eq!(id(&mut slot).as_deref(), Some(test_call::CALL_ID));
    assert!(press.is_windows(&CallIds::of(&slot)));
    Held::hold_shown_for_tests(&mut slot);
    slot.active = Some(answered("cccccccccccc"));
    assert_eq!(id(&mut slot).as_deref(), Some(test_call::CALL_ID));
    let mut slot = over(vec![(None, Some(test_call::other_call()))]);
    let press = pressed(&slot);
    ends_by_itself(&mut slot);
    assert!(press.placed(&mut slot).is_none(), "asked for another call");
    assert!(!press.is_windows(&CallIds::of(&slot)));
}

/// The window's mirror of the held calls, the newest first, by their
/// queues.
#[test]
fn the_mirror_has_the_held_calls_queues() {
    let _server = MockServer::start();
    let (a, b) = (answered("aaaaaaaaaaaa"), test_call::other_call());
    let queues = [b.queue().clone(), a.queue().clone()];
    let slot = over(vec![(Some(a), None), (None, Some(b))]);
    assert_eq!(CallIds::of(&slot).held_calls, queues);
}

/// Leave, End meeting and Leave on all devices note the call on the Qt
/// thread, before the window closes and before any wait; Leave clears what
/// the slot keeps of the call shown only when that call goes; and a call
/// brought back is in the window's mirror in the same turn as in the window.
#[test]
fn the_call_is_noted_at_the_press() {
    let body = |source: &'static str, from: &str, to: &str| {
        let at = source.find(from).unwrap_or_else(|| panic!("{from}"));
        &source[at..at + source[at..].find(to).unwrap()]
    };
    let in_order = |body: &str, steps: &[&str]| {
        let mut from = 0;
        for step in steps {
            let at = body[from..].find(step);
            from += at.unwrap_or_else(|| panic!("missing, or too early: {step}"));
        }
    };
    let calling = include_str!("backend_calling.rs");
    let noted = "let pressed = Pressed::now(&self.rust().call_ids);";
    for (press, then) in [
        ("    pub fn hang_up(mut self", "end_call_ui();"),
        ("    pub fn end_meeting(mut self", "end_call_ui();"),
        ("    pub fn leave_on_all_devices(self", "runtime().spawn("),
    ] {
        in_order(body(calling, press, "\n    }\n"), &[noted, then]);
    }
    in_order(
        body(calling, "    pub fn hang_up(mut self", "\n    }\n"),
        &[
            "let at = pressed.at(&slot);",
            "if at.takes_shown() {",
            "slot.superseded_untagged = false;",
            "slot.replaced_peer = None;",
            "call_consult::take_consult(&mut slot)",
            "slot.kept_main.take()",
            "\n            }\n",
            "if at != At::Held {",
            "slot.held_main.take()",
            "\n            }\n",
            "pressed.take_left(",
        ],
    );
    let back = body(include_str!("call_waiting.rs"), "\nfn bring_back(", "\n}\n");
    in_order(
        back,
        &[
            "slot.outgoing = held.outgoing;",
            "let ids = call_ids_with_window(slot);",
            "qt.queue(",
            "show_call_ids(this.as_mut(), ids);",
            "this.restore_held_call(ui);",
        ],
    );
}

/// What the window asks of its meeting for everyone or about someone, sent
/// with the press's own way: [the link asked, was it sent].
async fn ask_everything(press: &Pressed) -> [bool; 5] {
    [
        press.request(|c| c.mute_all_request()).await.is_some(),
        press
            .op(|c| c.update_meeting_settings_op(json!({ "lockMeeting": true })))
            .await
            .is_some(),
        press.request(|c| c.admit_all_request()).await.is_some(),
        press
            .request(|c| c.admit_request("8:orgid:bea", "Bea", false))
            .await
            .is_some(),
        press
            .request(|c| c.remove_request("8:orgid:cid", "Cid"))
            .await
            .is_some(),
    ]
}

const ASKED: [&str; 5] = [
    "mute",
    "updateMeetingSettings",
    "admitAll",
    "admit",
    "removeParticipant",
];

/// The requests to `link`, and no other whose name begins as it does.
fn sent_to(server: &MockServer, link: &str) -> Vec<teams_cli::test_support::Request> {
    let url = test_call::l(link);
    let mut all = server.requests_to(&url);
    all.retain(|r| r.url.trim_end_matches('/') == url.trim_end_matches('/'));
    all
}

/// Mute all, Lock, Admit all, Admit and Remove go to the meeting they were
/// pressed in while it's shown or on hold, each once; once it ended or was
/// left, to nobody: not to a meeting that was on hold and is back, nor to the
/// same one joined again.
#[test]
fn what_the_window_asks_of_a_meeting_goes_to_no_other() {
    let _serial = CALL_SLOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    runtime.unwrap().block_on(async {
        let server = MockServer::start();
        server.sign_in_with(teams_cli::test_support::signed_in_config());
        for link in ASKED {
            for method in ["POST", "PUT"] {
                server.json(method, &test_call::l(link), 200, json!({}));
            }
        }
        let count = |server: &MockServer| ASKED.map(|link| sent_to(server, link).len());
        let chains = |server: &MockServer| -> Vec<_> {
            let all = server.requests();
            let chain = |r: &teams_cli::test_support::Request| {
                r.header("x-microsoft-skype-chain-id").map(str::to_string)
            };
            all.iter().filter_map(chain).collect()
        };

        // Shown.
        let slot = over(vec![(None, Some(test_call::other_call()))]);
        let press = pressed(&slot);
        *call_slot().lock().await = slot;
        assert_eq!(ask_everything(&press).await, [true; 5]);
        assert_eq!(count(&server), [1; 5]);

        // On hold for another meeting.
        {
            let mut slot = call_slot().lock().await;
            Held::hold_shown_for_tests(&mut slot);
            slot.outgoing = Some(test_call::other_call());
        }
        assert_eq!(ask_everything(&press).await, [true; 5]);
        assert_eq!(count(&server), [2; 5]);
        assert!(chains(&server).iter().all(|c| c == test_call::CALL_ID));

        // Admit and Remove name the one person they were pressed for, so
        // even a late one could let nobody else in. Admit all names nobody:
        // it's for whoever waits in the lobby it reaches.
        for (link, who) in [
            ("admit", "8:orgid:bea"),
            ("removeParticipant", "8:orgid:cid"),
        ] {
            for r in sent_to(&server, link) {
                let to = &r.json()["participants"]["to"];
                assert_eq!(to.as_array().map(Vec::len), Some(1), "{to}");
                assert_eq!(to[0]["id"], who);
            }
        }
        for r in sent_to(&server, "admitAll") {
            assert!(r.json()["participants"]["to"].is_null());
        }

        // The main meeting, on hold while we're in one of its rooms.
        *call_slot().lock().await = CallSlot {
            outgoing: Some(test_call::call()),
            ..Default::default()
        };
        let press = pressed(&*call_slot().lock().await);
        {
            let mut slot = call_slot().lock().await;
            let main = slot.outgoing.take().unwrap();
            slot.held_main = Some((main, QString::default(), QString::default()));
            slot.outgoing = Some(test_call::other_call());
        }
        assert_eq!(ask_everything(&press).await, [true; 5]);
        assert_eq!(count(&server), [3; 5]);
        assert!(chains(&server).iter().all(|c| c == test_call::CALL_ID));

        // Over: the one held behind it is back.
        let mut slot = over(vec![(None, Some(test_call::other_call()))]);
        let press = pressed(&slot);
        ends_by_itself(&mut slot);
        *call_slot().lock().await = slot;
        assert_eq!(ask_everything(&press).await, [false; 5]);
        // Left, and joined again.
        *call_slot().lock().await = in_meeting();
        assert_eq!(ask_everything(&press).await, [false; 5]);
        assert_eq!(count(&server), [3; 5], "another meeting was asked");
        *call_slot().lock().await = CallSlot::default();
    });
}

/// What the window asks of its meeting is tied to the call shown at the
/// press, in the window's code too: noted on the Qt thread before anything
/// is waited for, and nothing asked of whatever call is shown later.
#[test]
fn the_windows_requests_are_noted_at_the_press() {
    let calling = include_str!("backend_calling.rs");
    let body = |name: &str| {
        let from = format!("    pub fn {name}(");
        let at = calling.find(&from).unwrap_or_else(|| panic!("{name}"));
        &calling[at..at + calling[at..].find("\n    }\n").unwrap()]
    };
    for name in [
        "recorder_command",
        "set_captions",
        "set_captions_language",
        "interpreter_action",
        "mute_all",
        "meeting_action",
        "set_attendee_restrictions",
        "participant_action",
        "admit_from_lobby",
        "deny_from_lobby",
        "admit_all_from_lobby",
        "set_event_live",
        "restart_event",
        "send_live",
        "agenda_edit",
        "add_room_to_meeting",
        "call_me_back",
    ] {
        let press = body(name);
        let noted = press.find("Pressed::now(&self.rust().call_ids)");
        let waits = press.find("runtime().spawn(").expect("sent off the window");
        assert!(noted.is_some_and(|at| at < waits), "{name}: noted too late");
    }
    // The others are about ourselves only (the transcript's history, shown in
    // the meeting it's from, our hand, reactions and sign language state), or
    // check their call (the meeting's own unmute).
    for (any, bare) in [("outgoing_request(", 3), ("outgoing_op(", 2)] {
        let found = calling.matches(&format!(" {any}")).count();
        assert_eq!(found, bare, "{any}: goes to whatever call is shown");
    }
}
