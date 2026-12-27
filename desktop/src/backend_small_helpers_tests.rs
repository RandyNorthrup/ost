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
