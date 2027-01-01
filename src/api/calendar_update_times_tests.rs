// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An event's update for Outlook (`update_event_request`): when its
//! times and its all-day flag go.

use super::*;
use serde_json::json;

/// A 10:00-10:30 UTC event as Graph reads it (`outlook.timezone="UTC"`).
fn timed(all_day: bool) -> serde_json::Value {
    json!({
        "subject": "Plan", "isAllDay": all_day, "showAs": "busy",
        "start": {"dateTime": "2026-12-18T10:00:00.0000000", "timeZone": "UTC"},
        "end": {"dateTime": "2026-12-18T10:30:00.0000000", "timeZone": "UTC"},
        "location": {"displayName": ""}, "attendees": []
    })
}

fn form(all_day: bool) -> MeetingForm {
    MeetingForm {
        subject: "Plan".into(),
        start: "2026-12-18T02:00:00-08:00".into(),
        end: "2026-12-18T02:30:00-08:00".into(),
        all_day,
        show_as: "Busy".into(),
        ..Default::default()
    }
}

fn fields(r: &serde_json::Value) -> Vec<String> {
    r["Body"]["ItemChange"]["Updates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["Path"]["FieldURI"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn only_the_all_day_switch_still_sends_the_times_with_it() {
    // Nothing changed: no times, only the title again (so the attendees
    // still get the update).
    let r = update_event_request("ID/1=", &timed(false), &form(false), "UTC").unwrap();
    assert_eq!(fields(&r), ["Subject"]);
    // The same times, now all day (and back): the times and the flag go
    // together, as Outlook's form sends them.
    for (was, now) in [(false, true), (true, false)] {
        let r = update_event_request("ID/1=", &timed(was), &form(now), "UTC").unwrap();
        assert_eq!(
            fields(&r),
            ["Start", "End", "IsAllDayEvent"],
            "{was} -> {now}"
        );
        let ups = r["Body"]["ItemChange"]["Updates"].as_array().unwrap();
        assert_eq!(ups[0]["Item"]["Start"], "2026-12-18T02:00:00.000-08:00");
        assert_eq!(ups[2]["Item"]["IsAllDayEvent"], now);
    }
}
