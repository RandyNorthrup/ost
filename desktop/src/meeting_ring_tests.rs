// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call into a meeting (meeting_ring.rs): taken unanswered, its Join page
//! opened once, and a call going on left alone.

use super::*;
use teams_cli::calling::outgoing::test_call;

const MEETING: &str = "19:meeting_Zm9vYmFy@thread.v2";

/// The call `id` into the conversation of `thread`.
fn into(thread: &str, id: &str) -> IncomingCall {
    let event = json!({
        "callNotification": {
            "from": { "id": "8:orgid:ada", "displayName": "Ada" },
            "links": { "attach": "https://x" },
            "conversationType": "groupCall",
        },
        "conversationInvitation": { "isMultiParty": true },
        "groupChat": { "threadId": thread, "messageId": "17" },
        "debugContent": { "callId": id },
    });
    IncomingCall::parse(&event.to_string()).unwrap()
}

/// The call accepted, and no other, is taken from where it rings, and its
/// end (by its id, its tag, or untagged with no call on) is noted as not
/// ours. Over a call, that call stays and its untagged end stays its own.
#[test]
fn a_call_into_a_meeting_is_taken_unanswered() {
    let ring = MeetingRing::of(&into(MEETING, "c1")).expect("into a meeting");
    let tag = into(MEETING, "c1").callback_tag().unwrap();
    let mut slot = CallSlot {
        ringing: Some(into(MEETING, "c2")),
        ..Default::default()
    };
    assert!(ring.take(&mut slot).is_none(), "another call rings");
    assert!(slot.ringing.is_some() && slot.left_calls.is_empty());
    assert!(slot.group_invite_at.is_none());

    slot.ringing = Some(into(MEETING, "c1"));
    assert!(ring.take(&mut slot).is_some());
    assert!(slot.ringing.is_none() && slot.answering.is_none());
    assert_eq!(slot.left_calls, ["c1"]);
    assert_eq!(slot.left_tags, [tag.as_str()]);
    assert!(slot.group_invite_at.is_some());

    let _server = teams_cli::test_support::MockServer::start();
    let mut slot = CallSlot {
        outgoing: Some(test_call::call()),
        waiting: Some(into(MEETING, "c1")),
        unanswered_while_busy: ["c0".to_string(), "c1".to_string()].into(),
        ..Default::default()
    };
    assert!(ring.take(&mut slot).is_some());
    assert!(slot.waiting.is_none() && slot.outgoing.is_some());
    assert_eq!(slot.unanswered_while_busy, ["c0"]);
    assert_eq!(slot.left_calls, ["c1"]);
    assert!(slot.group_invite_at.is_none(), "the call's end is its own");

    // Called in again under that call id: this ring's end is its own.
    slot.left_calls.push("c9".into());
    rings_again(&mut slot, &into("19:grp@thread.v2", "c9"));
    assert_eq!(slot.left_calls, ["c1", "c9"]);
    rings_again(&mut slot, &into(MEETING, "c1"));
    assert_eq!(slot.left_calls, ["c9"]);
}

/// Accept finds the ring (or the waiting call) into a meeting in the ids
/// mirrored for the window; a group chat's call is still joined as one.
#[test]
fn accept_knows_a_call_into_a_meeting() {
    let of = |ringing: Option<IncomingCall>, waiting: Option<IncomingCall>| {
        CallIds::of(&CallSlot {
            ringing,
            waiting,
            ..Default::default()
        })
    };
    let ring = MeetingRing::of(&into(MEETING, "c1"));
    let ids = of(Some(into(MEETING, "c1")), None);
    assert_eq!(ids.into_meeting, [ring.clone(), None]);
    assert_eq!(ids.ringing_group, None);
    let ids = of(None, Some(into(MEETING, "c1")));
    assert_eq!(ids.into_meeting, [None, ring]);
    let ids = of(Some(into("19:grp@thread.v2", "c1")), None);
    assert_eq!(ids.into_meeting, [None, None]);
    assert_eq!(ids.ringing_group.as_deref(), Some("19:grp@thread.v2"));

    // It's looked at before anything is answered, held or muted.
    let calling = include_str!("backend_calling.rs");
    let accept = &calling[calling.find("    pub fn accept_call(").unwrap()..];
    let accept = &accept[..accept.find("\n    }\n").unwrap()];
    let waiting = include_str!("call_waiting.rs");
    let second = &waiting[waiting.find("    pub fn accept_waiting_call(").unwrap()..];
    for (way, ring, then) in [
        (accept, "into_meeting[0]", "self.answer_rung("),
        (second, "into_meeting[1]", "unmute_pending = None;"),
    ] {
        let at = way.find(ring).expect(ring);
        let open = at + way[at..].find("self.open_rung_meeting(ring);").expect(ring);
        let done = open + way[open..].find("return;").expect(ring);
        assert!(done < way.find(then).expect(then), "{then}");
    }
}

/// In that meeting already (being joined, in its lobby or in it), Accept
/// opens nothing; from another call, or once it ended, it does.
#[test]
fn a_meeting_we_are_in_is_not_opened_again() {
    let ring = MeetingRing::of(&into(MEETING, "c1")).unwrap();
    for state in ["connecting", "lobby", "connected"] {
        assert!(ring.shown(state, MEETING, ""), "{state}");
        assert!(!ring.shown(state, "19:grp@thread.v2", ""), "{state}");
    }
    assert!(!ring.shown("", MEETING, "") && !ring.shown("ended", MEETING, ""));
    // A channel's meetings share its thread.
    let channel = "19:c0ffee@thread.tacv2";
    let ring = MeetingRing::of(&into(channel, "c1")).unwrap();
    let link = |post: &str| {
        format!("https://teams.microsoft.com/l/meetup-join/19%3ac0ffee%40thread.tacv2/{post}")
    };
    assert!(ring.shown("connected", channel, &link("17")));
    assert!(!ring.shown("connected", channel, &link("18")));
}

/// The ring is found in the slot, and dropped, before the page is asked
/// for; a page already open for the meeting only comes to the front.
#[test]
fn the_join_page_opens_once() {
    let src = include_str!("meeting_ring.rs");
    let open = &src[src.find("fn open_rung_meeting(").unwrap()..];
    let mut last = 0;
    for step in [
        "ringing_probe().lock().await",
        "ring.take(&mut *call_slot().lock().await)",
        "if there {",
        "probe_video(&mut rung)",
        "rung.join_page()",
        "_ if this.shows(&ring) => {}",
        "prejoin_requested(",
    ] {
        let at = open.find(step).unwrap_or_else(|| panic!("{step}"));
        assert!(last < at, "{step}");
        last = at;
    }
    // Nothing goes out to the caller: neither an answer nor a decline.
    let code = &src[..src.find("#[cfg(test)]").unwrap()];
    for sends in [".answer", ".decline(", ".leave(", ".hang_up(", "reject"] {
        assert!(!code.contains(sends), "{sends}");
    }
    // (Teams Rooms answers as itself.)
    assert!(code.contains("(!teams_cli::calling::room_mode::is_active()).then("));
    let window = include_str!("../qml/Main.qml");
    let asked = &window[window.find("function onPrejoinRequested(").unwrap()..];
    let asked = &asked[..asked.find("\n        }\n").unwrap()];
    let same = asked
        .find("p.visible && p.joinUrl === url && !p.retryReason")
        .unwrap();
    assert!(same < asked.find("p.raise()").unwrap());
    assert!(asked.contains("else p.openFor("));
}
