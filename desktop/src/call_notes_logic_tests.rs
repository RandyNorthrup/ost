// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The call window's Notes (call_notes_logic.rs) against the engine's test
//! server: whatever the window shows by the time their page is made, only
//! the meeting they were made for hears of it.

use super::*;
use call_waiting::{Held, restore_in_slot};
use serde_json::json;
use std::sync::Arc;
use teams_cli::api::meeting_notes::{CollabCaller, Meeting};
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::{MockServer, signed_in_config};

const COMMIT: &str = "https://teams.microsoft.com/api/mcps/us/collab/commitresource";
const PAGE: &str = "https://contoso-my.sharepoint.com/:fl:/g/personal/me/notes";

/// `test` on a runtime of its own, with the one call slot to itself: the
/// meeting the notes are made for (chain-1) shown in it.
fn in_a_meeting<T: std::future::Future<Output = ()>>(test: impl FnOnce(Arc<MockServer>) -> T) {
    let _serial = CALL_SLOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    MAKING.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let server = Arc::new(MockServer::start());
    server.mint_tokens();
    server.sign_in_with(signed_in_config());
    for link in ["updateMeetingStates", "updateMeetingSettings"] {
        for method in ["POST", "PUT"] {
            server.json(method, &test_call::l(link), 200, json!({}));
        }
    }
    server.json("PATCH", COMMIT, 200, json!({ "wasSuccessful": true }));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        shown(test_call::call()).await;
        test(server).await;
        *call_slot().lock().await = CallSlot::default();
    });
}

async fn shown(call: OutgoingCall) {
    *call_slot().lock().await = CallSlot {
        outgoing: Some(call),
        ..Default::default()
    };
}

/// The notes asked for in the call shown, none there: what the pane gives
/// back with the page it makes.
async fn told_to_make(claim: Option<NotesClaim>) -> String {
    let pressed = Pressed::now(&CallIds::of(&*call_slot().lock().await));
    let answer = make(&pressed, "Weekly", claim);
    assert_eq!(answer["create"], true);
    answer["for"].as_str().expect("named").to_string()
}

/// A scheduled meeting's claim.
fn claimed(title: &str) -> Option<NotesClaim> {
    let meeting = Meeting {
        meeting_title: title.into(),
        i_cal_uid: format!("uid of {title}"),
        ..Default::default()
    };
    let caller = CollabCaller {
        user: "me@tenant".into(),
        organizer_upn: "me@example.test".into(),
    };
    Some((meeting, caller, format!("secret of {title}"), "us".into()))
}

/// The page made for `id`, as the pane tells it. Whether it was shared.
async fn page_made(id: &str) -> bool {
    match made(id) {
        Some(making) if making.is_wanted().await => making.share(PAGE).await.is_ok(),
        _ => false,
    }
}

/// What the calls were asked, by their chain ids.
fn chains(server: &MockServer) -> Vec<String> {
    let all = server.requests();
    let chain = |r: &teams_cli::test_support::Request| {
        r.header("x-microsoft-skype-chain-id").map(str::to_string)
    };
    all.iter().filter_map(chain).collect()
}

/// The link goes to the meeting's people once; the same page told of again
/// changes nothing.
#[test]
fn the_notes_made_are_shared_with_their_meeting() {
    in_a_meeting(|server| async move {
        let id = told_to_make(None).await;
        assert!(page_made(&id).await);
        let sent = server.requests_to(&test_call::l("updateMeetingStates"));
        assert_eq!(sent.len(), 1);
        assert!(sent[0].json()["meetingStates"].to_string().contains(PAGE));
        assert!(!page_made(&id).await, "shared twice");
        assert!(!page_made("").await && !page_made("1000000").await);
        assert_eq!(chains(&server), [test_call::CALL_ID]);
    });
}

/// Another call taken over the meeting while the page is made: the meeting
/// on hold gets the link, the call shown nothing.
#[test]
fn a_meeting_on_hold_gets_its_own_notes() {
    in_a_meeting(|server| async move {
        let id = told_to_make(None).await;
        {
            let mut slot = call_slot().lock().await;
            Held::hold_shown_for_tests(&mut slot);
            slot.outgoing = Some(test_call::other_call());
        }
        assert!(page_made(&id).await);
        assert_eq!(chains(&server), [test_call::CALL_ID]);
    });
}

/// The meeting ended and the one on hold came back, or it was joined again:
/// nobody gets the link, and it isn't even made (`is_wanted`).
#[test]
fn the_notes_of_a_meeting_that_ended_go_to_no_other() {
    for again in [false, true] {
        in_a_meeting(|server| async move {
            let mut slot = CallSlot {
                outgoing: Some(test_call::other_call()),
                ..Default::default()
            };
            Held::hold_shown_for_tests(&mut slot);
            slot.outgoing = Some(test_call::call());
            *call_slot().lock().await = slot;
            let id = told_to_make(None).await;
            if again {
                shown(test_call::call()).await;
            } else {
                let mut slot = call_slot().lock().await;
                assert!(slot.outgoing.take().is_some());
                assert!(restore_in_slot(&mut slot), "one was on hold");
            }
            let making = made(&id).expect("told to make them");
            assert!(!making.is_wanted().await);
            assert!(making.share(PAGE).await.is_err());
            assert_eq!(chains(&server), [""; 0]);
        });
    }
}

/// A scheduled meeting's claim is for its own page: one made in another call
/// meanwhile isn't committed as that meeting's notes, but shared with its
/// own; and each is still told of.
#[test]
fn a_claim_is_only_used_for_its_own_meetings_notes() {
    in_a_meeting(|server| async move {
        let weekly = told_to_make(claimed("Weekly")).await;
        {
            let mut slot = call_slot().lock().await;
            Held::hold_shown_for_tests(&mut slot);
            slot.outgoing = Some(test_call::other_call());
        }
        let meet_now = told_to_make(None).await;
        assert_ne!(weekly, meet_now);
        assert!(page_made(&meet_now).await);
        assert_eq!(server.requests_to(COMMIT).len(), 0, "another page's link");
        assert_eq!(chains(&server), ["chain-2"]);

        assert!(page_made(&weekly).await);
        let sent = server.requests_to(COMMIT);
        assert_eq!(sent.len(), 1);
        assert!(sent[0].json().to_string().contains("uid of Weekly"));
        // The refresh after it too, though that meeting is on hold.
        assert_eq!(chains(&server), ["chain-2", test_call::CALL_ID]);
    });
}

/// Asked again in the same call ("Try again"): the page of the first answer
/// isn't shared any more, so a meeting gets one.
#[test]
fn a_call_makes_its_notes_once() {
    in_a_meeting(|server| async move {
        let first = told_to_make(None).await;
        let second = told_to_make(None).await;
        assert!(!page_made(&first).await);
        assert!(page_made(&second).await);
        assert_eq!(chains(&server).len(), 1);
    });
}

/// The whole request keeps to the call noted at the press: none of it asks
/// for the call shown.
#[test]
fn no_part_of_it_asks_the_call_shown() {
    let source = include_str!("backend_qobject.rs");
    let from = source.find("    pub fn call_notes_request(").unwrap();
    let body = &source[from..from + source[from..].find("\n    }\n").unwrap()];
    let noted = body.find("let pressed = calling::pressed();");
    assert!(noted.unwrap() < body.find("runtime().spawn(").unwrap());
    for any in ["call_slot()", "outgoing_request(", "outgoing_op("] {
        assert!(!body.contains(any), "{any}");
    }
}
