// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Small backend helpers: your presence for the header, the policy's
//! refusal of the signed-in account, the system's zone, Edge on the PATH.

use super::*;

#[test]
fn your_presence_goes_to_the_header_as_json() {
    let p = teams_cli::api::presence::UserPresence {
        mri: "8:orgid:me".into(),
        availability: "Busy".into(),
        activity: "InACall".into(),
        note_html: String::new(),
        note_text: String::new(),
        note_pinned: false,
        note_expiry: String::new(),
        forced_until: String::new(),
        work_location: String::new(),
        work_location_source: String::new(),
        work_location_building: String::new(),
        work_location_building_id: String::new(),
        last_active: "2026-12-11T10:00:00Z".into(),
        out_of_office: true,
        focus: false,
    };
    let v: serde_json::Value = serde_json::from_str(&my_presence_json(&p)).unwrap();
    assert_eq!(v["availability"], "Busy");
    assert_eq!(v["activity"], "InACall");
    assert_eq!(v["outOfOffice"], true);
    assert_eq!(v["focus"], false);
    assert_eq!(v["lastActive"], "2026-12-11T10:00:00Z");
}

#[test]
fn a_signed_in_work_account_is_refused_only_by_policy() {
    let server = teams_cli::test_support::MockServer::start();
    let _c = server.sign_in();
    // The default policy lets a work account in.
    assert_eq!(account_policy_refusal(), None);
}

#[test]
fn the_systems_zone_and_edge_are_found_or_not() {
    let tz = system_time_zone();
    assert!(!tz.is_empty() && !tz.starts_with(':'), "{tz}");
    // (Edge isn't on a build box's PATH; when it is, it's one of its names.)
    if let Some(e) = edge_command() {
        assert!(e.starts_with("microsoft-edge"), "{e}");
    }
}

/// TASK-0707: with the chat endpoint kept across runs, a call event tagged
/// by an earlier run's call is dropped before it can touch this run's calls;
/// this run's calls' tagged events and untagged events go on.
#[test]
fn a_call_event_from_an_earlier_run_is_dropped() {
    let _turn = beyond_latest_tests::ACCOUNT_TURN
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let ours = teams_cli::calling::outgoing::new_call_tag();
    assert!(!event_of_another_run(Some(&ours)));
    assert!(event_of_another_run(Some("0123456789ab")));
    assert!(!event_of_another_run(None));
    let json = format!(r#"{{"callAgentPath":"conversation/conversationEnd/","callTag":"{ours}"}}"#);
    assert!(!event_of_another_run(event_call_tag(&json).as_deref()));
    let old = r#"{"callAgentPath":"conversation/conversationEnd/","callTag":"0123456789ab"}"#;
    assert!(event_of_another_run(event_call_tag(old).as_deref()));
}

/// TASK-1220: our hold waits for the re-offer of the share it ended two
/// seconds at most (offline, or a slow answer, never holds up Hold), and
/// not at all once it's answered; the re-offer goes on either way.
#[tokio::test(start_paused = true)]
async fn our_hold_waits_for_the_shares_re_offer_two_seconds_at_most() {
    assert_eq!(HOLD_SHARE_WAIT, std::time::Duration::from_secs(2));
    let answered = std::sync::Arc::new(AtomicBool::new(false));
    let slow = {
        let answered = answered.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            answered.store(true, Ordering::SeqCst);
        })
    };
    let start = tokio::time::Instant::now();
    assert!(outlasts(slow, HOLD_SHARE_WAIT).await);
    assert_eq!(start.elapsed(), HOLD_SHARE_WAIT);
    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    assert!(answered.load(Ordering::SeqCst), "the re-offer went on");

    let quick = tokio::spawn(tokio::time::sleep(std::time::Duration::from_millis(300)));
    let start = tokio::time::Instant::now();
    assert!(!outlasts(quick, HOLD_SHARE_WAIT).await);
    assert_eq!(start.elapsed(), std::time::Duration::from_millis(300));
}

/// TASK-1220: our hold ends the share's capture in the call slot's lock,
/// before anything is awaited, and the window says so before the
/// re-offer (which may fail) is sent; every hold of ours goes through it
/// before its request.
#[test]
fn our_hold_ends_the_share_locally_before_its_re_offer() {
    let src = include_str!("backend.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let end = body("async fn end_share_for_hold(");
    let pos = |s: &str| end.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(pos("call.stop_share()") < pos("set_call_sharing(false)"));
    assert!(pos("set_call_sharing(false)") < pos("stop_screen_on(queue)"));
    // Only the slot's lock is awaited before it.
    assert_eq!(end[..pos("call.stop_share()")].matches(".await").count(), 1);
    assert!(end[..pos("call.stop_share()")].contains("call_slot().lock().await"));
    let set = body("async fn set_first_held_in(");
    assert!(set.find("end_share_for_hold(").unwrap() < set.find("media_op(").unwrap());
}

/// TASK-1220: a breakout room's main meeting (a local hold) ends our share
/// and really turns our camera off before its media is held.
#[test]
fn a_breakout_rooms_main_meeting_ends_our_share_and_camera_before_its_hold() {
    let src = include_str!("backend_calling.rs");
    let at = src.find("pub fn join_room_holding_main(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    let pos = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(pos("call.stop_share()") < pos("call.set_held(true)"));
    assert!(pos("call.set_camera(false, None)") < pos("call.set_held(true)"));
    assert!(pos("calling::set_call_sharing(false)") > pos("call.set_held(true)"));
}

/// TASK-1220: the share's end goes to the call our hold ended it on, found
/// by its operations' queue wherever it is by then (held, a consult's first
/// call): never to the call shown when its task gets the lock (a consult's,
/// a waiting one's, one switched to), whose share it would end.
#[test]
fn the_shares_end_goes_to_the_held_call_wherever_it_is() {
    let src = include_str!("backend.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let end = body("async fn end_share_for_hold(");
    assert!(end.contains("stop_screen_on(queue)"));
    assert!(!end.contains("stop_screen()"));
    let on = body("async fn stop_screen_on(");
    assert_eq!(on.matches("media_by_queue(").count(), 2);
    assert!(on.contains("media_op_for(queue,"));
    assert!(on.contains("describe_call(&call)"));
    // Called by those names, not as the end of another's (the queue's own
    // call is asked by `offer_media_op(`).
    let calls = |name: &str| {
        on.match_indices(name)
            .any(|(i, _)| !on[..i].ends_with(|c: char| c == '_' || c.is_alphanumeric()))
    };
    for shown in [
        "MediaCall::of(",
        "shown_media(",
        "describe_of(",
        "media_op(",
    ] {
        assert!(!calls(shown), "{shown}");
    }
}

/// TASK-1220: a Hold press holds our media (the session's held flag: its
/// mic as silence, its video senders and gates shut) before anything is
/// awaited but the call slot, ahead of the share's end, the press lock,
/// the token and the service's answer; for every way in (the Hold button,
/// a consult, a waiting call: they all come through here).
#[test]
fn a_hold_press_holds_our_media_before_anything_is_awaited() {
    let src = include_str!("backend.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let set = body("async fn set_first_held_in(");
    let pos = |s: &str| set.find(s).unwrap_or_else(|| panic!("{s}"));
    let first_await = pos(".await");
    assert!(set[..first_await].ends_with("hold_media_at_press(expected)"));
    for later in [
        "HOLD_PRESS.lock()",
        "end_share_for_hold(",
        "answered_call_auth()",
        "media_op(",
    ] {
        assert!(pos("hold_media_at_press(") < pos(later), "{later}");
    }
    let press = body("async fn hold_media_at_press(");
    let p = |s: &str| press.find(s).unwrap_or_else(|| panic!("{s}"));
    assert_eq!(
        press[..p("call.set_held(true)")].matches(".await").count(),
        1
    );
    assert!(press[..p("call.set_held(true)")].contains("call_slot().lock().await"));
    // Pressed while a Resume was out (the call still held): looked at once
    // more when the Resume has answered, before the share's end.
    let again =
        set[pos("HOLD_PRESS.lock()")..].find("None if held => hold_media_at_press(expected).await");
    assert!(again.is_some_and(|i| pos("HOLD_PRESS.lock()") + i < pos("end_share_for_hold(")));
    // Refused or failed: what the press held goes again.
    assert!(pos("put_back_hold(press).await") > pos("media_op("));
    assert!(set.contains("if result.is_err()"));
    let back = body("async fn put_back_hold(");
    assert!(back.find("press.puts_back()").unwrap() < back.find("call.set_held(false)").unwrap());
    // A Resume never prepares while our hold is out.
    for resume in ["async fn set_first_held_in(", "async fn resume_if_idle("] {
        let b = body(resume);
        assert!(
            b.find("HOLD_PRESS.lock().await").unwrap() < b.find("media_op").unwrap(),
            "{resume}"
        );
    }
}

/// TASK-1220: a refused hold lets our media go again only when nothing held
/// the call meanwhile: a waiting call taken in between keeps it held.
#[test]
fn a_refused_hold_lets_our_media_go_unless_the_call_was_held_meanwhile() {
    let queue = OpQueue::default();
    let press = PressHold {
        queue: queue.clone(),
        epoch: queue.hold_epoch(),
    };
    assert!(press.puts_back());
    queue.force_hold();
    assert!(!press.puts_back());
}
