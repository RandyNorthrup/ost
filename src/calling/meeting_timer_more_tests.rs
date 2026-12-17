// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The timer's other actions and the checks Teams makes of one that comes
//! in.

use super::*;

fn running(remaining: i64, total: i64) -> Timer {
    Timer(json!({
        "state": IN_PROGRESS,
        "remainingDuration": remaining,
        "lastEditTime": "2026-11-09T06:00:00Z",
        "sections": [{ "title": "", "originalDuration": total }],
    }))
}

#[test]
fn reset_resume_cancel_and_start_with_send_what_teams_sends() {
    let t = running(60_000, 300_000);
    let reset = t.reset();
    assert_eq!(reset.state(), IN_PROGRESS);
    assert_eq!(reset.remaining_ms(), 300_000);
    assert_eq!(reset.last_edit_ms(), None);
    assert_eq!(t.pause().resume().state(), IN_PROGRESS);
    let over = t.cancel_over_time();
    assert_eq!(over.state(), CANCELLED);
    assert_eq!(over.remaining_ms(), 0);
    let mut with_prev = t.clone();
    with_prev.0["previousState"] = PAUSED.into();
    let cancelled = with_prev.cancel();
    assert_eq!(cancelled.state(), CANCELLED);
    // Its length is kept as the next timer's.
    assert_eq!(cancelled.remaining_ms(), 300_000);
    assert!(cancelled.0.get("previousState").is_none());
    assert!(cancelled.0.get("lastEditTime").is_none());
    let new = Timer::default_adhoc().start_with(120_000);
    assert_eq!(new.state(), IN_PROGRESS);
    assert_eq!(new.total_ms(), 120_000);
    assert_eq!(new.remaining_ms(), 120_000);
    assert_eq!(new.adhoc_error(), None);
    // A cancelled timer gains the minutes on its full length.
    let more = Timer::default_adhoc().add_minutes(1, 0, 0);
    assert_eq!(more.remaining_ms(), DEFAULT_MS + 60_000);
    assert_eq!(more.total_ms(), DEFAULT_MS + 60_000);
    // A timer that isn't an object stays as it is.
    assert_eq!(Timer(json!(5)).pause(), Timer(json!(5)));
    assert_eq!(Timer(json!({})).total_ms(), 1);
    assert_eq!(Timer(json!({})).state(), CANCELLED);
    assert_eq!(Timer::default(), Timer::default_agenda());
}

#[test]
fn minutes_can_be_added_up_to_99_59() {
    let now = parse_time("2026-11-09T06:00:00Z").unwrap();
    // 98:00 left: one more minute fits, ten don't.
    let long = running(98 * 60_000, 98 * 60_000);
    assert!(long.can_add(1, now, 0));
    assert!(!long.can_add(10, now, 0));
    // Over time: always.
    let over = running(0, 60_000);
    assert!(over.over_time(now + 1_000, 0));
    assert!(over.can_add(10, now + 1_000, 0));
    // Cancelled: its configured length counts.
    let mut cancelled = Timer::default_adhoc();
    cancelled.0["sections"][0]["originalDuration"] = (99 * 60_000).into();
    assert!(!cancelled.can_add(1, now, 0));
    assert!(Timer::default_adhoc().can_add(10, now, 0));
}

#[test]
fn ad_hoc_timers_teams_would_refuse_are_named() {
    let ok = running(60_000, 300_000);
    assert_eq!(ok.adhoc_error(), None);
    let mut cases: Vec<(Timer, &str)> = Vec::new();
    let edit = |f: &dyn Fn(&mut serde_json::Value)| {
        let mut t = ok.clone();
        f(&mut t.0);
        t
    };
    cases.push((edit(&|v| v["state"] = "Running".into()), "InvalidState"));
    cases.push((
        edit(&|v| v["lastEditTime"] = 5.into()),
        "InvalidLastEditTime",
    ));
    cases.push((
        edit(&|v| v["remainingDuration"] = "x".into()),
        "InvalidRemainingDuration",
    ));
    cases.push((
        edit(&|v| v["remainingDuration"] = (MAX_MS + 1).into()),
        "RemainingDurationTooLong",
    ));
    cases.push((edit(&|v| v["sections"] = json!({})), "InvalidSections"));
    cases.push((
        edit(&|v| v["sections"] = json!([{ "title": "", "originalDuration": 1 }, { "title": "" }])),
        "AdhocTimerMultipleSections",
    ));
    cases.push((
        edit(&|v| v["sections"][0]["title"] = "Agenda".into()),
        "AdhocTimerNonEmptyTitle",
    ));
    cases.push((
        edit(&|v| v["sections"][0]["originalDuration"] = (-1).into()),
        "InvalidSectionDuration",
    ));
    cases.push((
        edit(&|v| v["remainingDuration"] = 400_000.into()),
        "RemainingTimeGreaterThanTotalDuration",
    ));
    for (t, err) in cases {
        assert_eq!(t.adhoc_error(), Some(err), "{}", t.0);
    }
    assert_eq!(Timer(json!([])).adhoc_error(), None);
}

#[test]
fn states_arrive_as_strings_objects_or_not_at_all() {
    let mut agenda = running(1_000, 2_000);
    agenda.0["previousState"] = IN_PROGRESS.into();
    let data = json!({ "agendaTimer": agenda.0, "rosTimer": "x" });
    let state = json!({ "sequenceNumber": 4, "value": { "lastEditTime": "2026-11-09T06:00:01Z", "data": data.clone() } });
    let t = Timers::from_state(&state, &Timers::default()).unwrap();
    assert_eq!(t.sequence, 4);
    assert_eq!(t.stamp_ms, parse_time("2026-11-09T06:00:01Z"));
    // The agenda ran a second since its last edit.
    assert_eq!(t.agenda.remaining_ms(), 0);
    assert_eq!(t.agenda.last_edit_ms(), t.stamp_ms);
    // What the update leaves out (or names wrong) stays as it was.
    assert_eq!(t.adhoc, Timer::default_adhoc());
    assert_eq!(t.ros, Timer::default_adhoc());
    let as_string =
        json!({ "sequenceNumber": 5, "value": json!({ "data": data.to_string() }).to_string() });
    let t2 = Timers::from_state(&as_string, &t).unwrap();
    assert_eq!(t2.sequence, 5);
    assert_eq!(t2.stamp_ms, None);
    for bad in [
        json!({ "value": {} }),
        json!({ "sequenceNumber": 1 }),
        json!({ "sequenceNumber": 1, "value": "not json" }),
        json!({ "sequenceNumber": 1, "value": {} }),
        json!({ "sequenceNumber": 1, "value": { "data": "not json" } }),
    ] {
        assert!(Timers::from_state(&bad, &t).is_none(), "{bad}");
    }
    for at in [
        json!({ "body": { "meetingStates": { "timer": 1 } } }),
        json!({ "meetingStates": { "timer": 1 } }),
        json!({ "conversationResponse": { "meetingStates": { "timer": 1 } } }),
    ] {
        assert_eq!(Timers::find(&at), Some(&json!(1)));
    }
    assert_eq!(Timers::find(&json!({})), None);
    // An agenda edit keeps the ad-hoc and Run of Show timers.
    let body = t.publish_agenda(&Timer::default_agenda());
    assert_eq!(body["timer"]["sequenceNumber"], 4);
    let sent: serde_json::Value =
        serde_json::from_str(body["timer"]["value"]["data"].as_str().unwrap()).unwrap();
    assert_eq!(sent["adhocTimer"], t.adhoc.0);
    assert_eq!(sent["agendaTimer"], Timer::default_agenda().0);
    // A stamp that isn't a time changes nothing.
    assert_eq!(normalise(&ok_timer(), "later"), ok_timer());
    assert_eq!(spoken(0), "0 sec");
}

fn ok_timer() -> Timer {
    running(5_000, 10_000)
}
