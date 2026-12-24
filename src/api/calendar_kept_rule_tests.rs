// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A series read from elsewhere whose count (Repeat every) or Until is
//! changed in OST's Set recurrence dialog or the time panel (TASK-1065): its own rule stays (relative
//! monthly and yearly with their index, the first day of the week), only the
//! interval or the range changes; a numbered range stays numbered until
//! Until is set or removed. A new unit or weekday is a new rule, the
//! form's. On your calendar (Outlook's UpdateCalendarEvent), a team's and a
//! personal account's (the middle tier).

use super::*;
use serde_json::json;

/// "The first Monday of every month, 12 times" as Graph reads it, from
/// Monday January 4, 2027.
fn first_monday_12_times() -> serde_json::Value {
    json!({
        "pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["monday"], "index": "first",
                    "firstDayOfWeek": "sunday", "month": 0, "dayOfMonth": 0},
        "range": {"type": "numbered", "startDate": "2027-01-04", "endDate": "0001-01-01",
                  "numberOfOccurrences": 12, "recurrenceTimeZone": "Pacific Standard Time"}
    })
}

/// Graph's series master with this repeat; the first event Monday January
/// 4, 2027, 10:00 Pacific.
fn master(recurrence: serde_json::Value) -> serde_json::Value {
    json!({
        "subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "seriesMaster",
        "start": {"dateTime": "2027-01-04T18:00:00.0000000", "timeZone": "UTC"},
        "end": {"dateTime": "2027-01-04T18:30:00.0000000", "timeZone": "UTC"},
        "location": {"displayName": ""},
        "attendees": [],
        "recurrence": recurrence
    })
}

/// The repeat as MeetingForm.qml leaves it (the form reads the first
/// Monday as "every month on day 4"): every `interval` months, until `end`.
fn form_repeat(interval: u64, end: Option<&str>) -> serde_json::Value {
    json!({"pattern": {"patternType": 3, "monthly": {"interval": interval, "dayOfMonth": 4}},
           "range": {"startDate": "2027-01-04T00:00:00-08:00", "endDate": end}})
}

/// What MeetingForm marked (MeetingForm's `read`, `rangeSet`,
/// `intervalSet`): the rule as read, Until set or removed, the count changed.
#[derive(Clone, Copy)]
struct Marks {
    kept: bool,
    range_set: bool,
    interval_set: bool,
}
/// A new unit or weekday: the rule is the form's.
const NEW_RULE: Marks = Marks {
    kept: false,
    range_set: false,
    interval_set: false,
};
/// Only the count changed.
const COUNT: Marks = Marks {
    kept: true,
    range_set: false,
    interval_set: true,
};
/// Only Until set or removed.
const UNTIL: Marks = Marks {
    kept: true,
    range_set: true,
    interval_set: false,
};
/// The rule as read, neither changed (only its dates moved).
const AS_READ: Marks = Marks {
    kept: true,
    range_set: false,
    interval_set: false,
};

/// The form for the whole series, its times as they were, its repeat
/// changed as `m` marks it.
fn edited(recurrence: serde_json::Value, m: Marks) -> MeetingForm {
    MeetingForm {
        subject: "Plan".into(),
        start: "2027-01-04T10:00:00-08:00".into(),
        end: "2027-01-04T10:30:00-08:00".into(),
        show_as: "Busy".into(),
        recurrence: Some(recurrence),
        recurrence_changed: true,
        recurrence_kept: m.kept,
        recurrence_range_set: m.range_set,
        recurrence_interval_set: m.interval_set,
        scope: "series".into(),
        ..Default::default()
    }
}

/// The Recurrence update Outlook's UpdateCalendarEvent carries.
fn sent_recurrence(r: &serde_json::Value) -> serde_json::Value {
    r["Body"]["ItemChange"]["Updates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["Path"]["FieldURI"] == "Recurrence")
        .map(|u| u["Item"]["Recurrence"].clone())
        .unwrap_or_default()
}

fn ews(form: &MeetingForm) -> serde_json::Value {
    let m = master(first_monday_12_times());
    sent_recurrence(&update_event_request("M/1=", &m, form, "Pacific Standard Time").unwrap())
}

#[test]
fn a_changed_count_keeps_the_first_monday_12_times_on_your_calendar() {
    // 1 to 2: the first Monday of every second month, still 12 times.
    let r = ews(&edited(form_repeat(2, None), COUNT));
    assert_eq!(
        r,
        json!({
            "__type": "RecurrenceType:#Exchange",
            "RecurrencePattern": {"__type": "RelativeMonthlyRecurrence:#Exchange", "__typename": "RelativeMonthlyRecurrence",
                                  "DaysOfWeek": "Monday", "DayOfWeekIndex": "First", "Interval": 2},
            "RecurrenceRange": {"__type": "NumberedRecurrence:#Exchange", "__typename": "NumberedRecurrence",
                                "NumberOfOccurrences": 12, "StartDate": "2027-01-04"}
        })
    );
    // Until set: the first Monday still, now until June 30 (no count).
    let r = ews(&edited(
        form_repeat(1, Some("2027-06-30T00:00:00-07:00")),
        UNTIL,
    ));
    assert_eq!(
        r["RecurrencePattern"],
        json!({"__type": "RelativeMonthlyRecurrence:#Exchange", "__typename": "RelativeMonthlyRecurrence",
               "DaysOfWeek": "Monday", "DayOfWeekIndex": "First", "Interval": 1})
    );
    assert_eq!(
        r["RecurrenceRange"],
        json!({"__type": "EndDateRecurrence:#Exchange", "__typename": "EndDateRecurrence",
               "EndDate": "2027-06-30", "StartDate": "2027-01-04"})
    );
    // The form's count unchanged (its reading of the rule may differ): the
    // rule's own count stays.
    let r = ews(&edited(form_repeat(3, None), AS_READ));
    assert_eq!(r["RecurrencePattern"]["Interval"], 1);
    assert_eq!(r["RecurrenceRange"]["NumberOfOccurrences"], 12);
    // A new unit (MeetingForm drops `read`): the form's rule, as asked.
    let r = ews(&edited(form_repeat(2, None), NEW_RULE));
    assert_eq!(
        r["RecurrencePattern"]["__typename"],
        "AbsoluteMonthlyRecurrence"
    );
    assert_eq!(r["RecurrenceRange"]["__typename"], "NoEndRecurrence");
}

#[test]
fn until_removed_from_an_end_dated_rule_ends_never_on_your_calendar() {
    let mut rec = first_monday_12_times();
    rec["range"] = json!({"type": "endDate", "startDate": "2027-01-04", "endDate": "2027-12-31",
                          "recurrenceTimeZone": "Pacific Standard Time"});
    let m = master(rec);
    let form = edited(form_repeat(1, None), UNTIL);
    let r =
        sent_recurrence(&update_event_request("M/1=", &m, &form, "Pacific Standard Time").unwrap());
    assert_eq!(
        r["RecurrencePattern"]["__typename"],
        "RelativeMonthlyRecurrence"
    );
    assert_eq!(
        r["RecurrenceRange"],
        json!({"__type": "NoEndRecurrence:#Exchange", "__typename": "NoEndRecurrence", "StartDate": "2027-01-04"})
    );
    // Not set or removed (only the count): its end date stays.
    let form = edited(form_repeat(3, Some("2027-12-31T00:00:00-08:00")), COUNT);
    let r =
        sent_recurrence(&update_event_request("M/1=", &m, &form, "Pacific Standard Time").unwrap());
    assert_eq!(r["RecurrencePattern"]["Interval"], 3);
    assert_eq!(r["RecurrenceRange"]["EndDate"], "2027-12-31");
}

#[test]
fn a_yearly_rule_with_a_new_count_is_refused_on_your_calendar() {
    // Outlook's yearly repeats have no count: every other year can't be
    // sent as read, so nothing is sent.
    let m = master(json!({
        "pattern": {"type": "relativeYearly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth", "month": 11},
        "range": {"type": "noEnd", "startDate": "2027-01-04"}
    }));
    let form = edited(
        json!({"pattern": {"patternType": 5, "yearly": {"interval": 2, "month": 1, "dayOfMonth": 4}},
               "range": {"startDate": "2027-01-04T00:00:00-08:00", "endDate": null}}),
        COUNT,
    );
    let e = update_event_request("M/1=", &m, &form, "Pacific Standard Time")
        .expect_err("sent")
        .to_string();
    assert_eq!(e, KEPT_REPEAT_REFUSED);
}

/// A team event's series (the middle tier's shapes) with this repeat, and
/// the changes the form makes of it.
fn team_series(
    range: serde_json::Value,
    interval: u64,
    end: Option<&str>,
) -> (serde_json::Value, serde_json::Value) {
    let ev = json!({"subject": "Plan", "location": "Microsoft Teams Meeting", "attendees": [],
                    "eventType": "RecurringMaster",
                    "eventRecurrencePattern": {"type": "RelativeMonthly", "interval": 1, "daysOfWeek": ["Monday"], "index": "First"},
                    "eventRecurrenceRange": range});
    let f = form_repeat(interval, end);
    let changes = json!({
        "subject": "Plan", "startTime": "2027-01-04T10:00:00-08:00", "endTime": "2027-01-04T10:30:00-08:00",
        "eventRecurrencePattern": f["pattern"], "eventRecurrenceRange": f["range"], "attendees": [],
    });
    (ev, changes)
}

#[test]
fn a_team_series_keeps_its_rule_for_a_new_count_or_until() {
    let numbered = json!({"type": "Numbered", "startDate": "2027-01-04T00:00:00-08:00", "numberOfOccurrences": 12});
    let form = |m: Marks| MeetingForm {
        online: true,
        recurrence_changed: true,
        recurrence_kept: m.kept,
        recurrence_range_set: m.range_set,
        recurrence_interval_set: m.interval_set,
        ..Default::default()
    };
    // The count: the first Monday every second month, 12 times.
    let (mut ev, changes) = team_series(numbered.clone(), 2, None);
    team_event_changes(&mut ev, &changes, &form(COUNT), "team@example.test").unwrap();
    assert_eq!(
        ev["eventRecurrencePattern"],
        json!({"type": "RelativeMonthly", "interval": 2, "daysOfWeek": ["Monday"], "index": "First"})
    );
    assert_eq!(ev["eventRecurrenceRange"], numbered);
    // Until set: the rule as read, the form's range.
    let (mut ev, changes) = team_series(numbered.clone(), 1, Some("2027-06-30T00:00:00-07:00"));
    team_event_changes(&mut ev, &changes, &form(UNTIL), "team@example.test").unwrap();
    assert_eq!(ev["eventRecurrencePattern"]["type"], "RelativeMonthly");
    assert_eq!(ev["eventRecurrencePattern"]["index"], "First");
    assert_eq!(ev["eventRecurrenceRange"], changes["eventRecurrenceRange"]);
    // The count unchanged in the form: the rule's own.
    let (mut ev, changes) = team_series(numbered.clone(), 3, None);
    team_event_changes(&mut ev, &changes, &form(AS_READ), "team@example.test").unwrap();
    assert_eq!(ev["eventRecurrencePattern"]["interval"], 1);
    // A new unit or weekday: the form's.
    let (mut ev, changes) = team_series(numbered, 2, None);
    team_event_changes(&mut ev, &changes, &form(NEW_RULE), "team@example.test").unwrap();
    assert_eq!(
        ev["eventRecurrencePattern"],
        changes["eventRecurrencePattern"]
    );
}

#[test]
fn a_personal_series_keeps_its_rule_for_a_new_count_or_until() {
    let pattern = json!({"type": "RelativeMonthly", "interval": 1, "daysOfWeek": ["Monday"], "index": "First"});
    let range = json!({"type": "Numbered", "startDate": "2027-01-04T00:00:00-08:00", "numberOfOccurrences": 12});
    let cur = json!({
        "subject": "Plan", "objectId": "AQMk1", "eventType": "RecurringMaster",
        "startTime": "2027-01-04T10:00:00-08:00", "endTime": "2027-01-04T10:30:00-08:00",
        "eventRecurrencePattern": pattern, "eventRecurrenceRange": range,
        "attendees": [{"type": "Organizer", "name": "OST Personal 1"}]
    });
    let me = Me {
        name: "OST Personal 1".into(),
        mail: "p1@outlook.com".into(),
        mri: "8:live:.cid.1".into(),
    };
    // The count: every second month, still the first Monday, 12 times.
    let b = personal_update_body(&edited(form_repeat(2, None), COUNT), &me, &cur).unwrap();
    let e = &b["updatedCalendarEvent"];
    assert_eq!(e["eventType"], "RecurringMaster");
    assert_eq!(
        e["eventRecurrencePattern"],
        json!({"type": "RelativeMonthly", "interval": 2, "daysOfWeek": ["Monday"], "index": "First"})
    );
    assert_eq!(e["eventRecurrenceRange"], range);
    // The count unchanged in the form: the rule's own.
    let b = personal_update_body(&edited(form_repeat(3, None), AS_READ), &me, &cur).unwrap();
    assert_eq!(b["updatedCalendarEvent"]["eventRecurrencePattern"], pattern);
    // Until set: the first Monday until June 30, from the form.
    let f = form_repeat(1, Some("2027-06-30T00:00:00-07:00"));
    let b = personal_update_body(&edited(f.clone(), UNTIL), &me, &cur).unwrap();
    let e = &b["updatedCalendarEvent"];
    assert_eq!(e["eventRecurrencePattern"], pattern);
    assert_eq!(e["eventRecurrenceRange"], f["range"]);
    // A new unit or weekday: the form's.
    let b = personal_update_body(&edited(form_repeat(2, None), NEW_RULE), &me, &cur).unwrap();
    assert_eq!(
        b["updatedCalendarEvent"]["eventRecurrencePattern"],
        form_repeat(2, None)["pattern"]
    );
}

/// Teams 26334's own edits of the same kind (TASK-1015's slot cov1015,
/// 2026-12-24, testpc2, OST Test 2): a series made through Graph, its
/// Repeat every changed from 1 to 2 and saved through Edit series. Teams'
/// UpdateCalendarEvent carried exactly these Recurrence values; OST, given
/// the same series and the same change, sends the same.
#[test]
fn a_new_count_sends_what_teams_sent_for_the_fourth_thursday_and_weekly_x10() {
    let at = |start: &str| {
        json!({
            "subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "seriesMaster",
            "start": {"dateTime": format!("{start}T19:00:00.0000000"), "timeZone": "UTC"},
            "end": {"dateTime": format!("{start}T19:30:00.0000000"), "timeZone": "UTC"},
            "location": {"displayName": ""}, "attendees": []
        })
    };
    let form = |pattern: serde_json::Value| MeetingForm {
        subject: "Plan".into(),
        start: "2026-12-24T11:00:00-08:00".into(),
        end: "2026-12-24T11:30:00-08:00".into(),
        show_as: "Busy".into(),
        recurrence: Some(json!({"pattern": pattern,
            "range": {"startDate": "2026-12-24T00:00:00-08:00", "endDate": null}})),
        recurrence_changed: true,
        recurrence_kept: true,
        recurrence_interval_set: true,
        scope: "series".into(),
        ..Default::default()
    };
    // Leg R: the fourth Thursday of every month, 12 times (OST reads it as
    // "every month on day 24, no end").
    let mut m = at("2026-12-24");
    m["recurrence"] = json!({
        "pattern": {"type": "relativeMonthly", "interval": 1, "month": 0, "dayOfMonth": 0,
                    "daysOfWeek": ["thursday"], "firstDayOfWeek": "sunday", "index": "fourth"},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01",
                  "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 12}
    });
    let f = form(json!({"patternType": 3, "monthly": {"interval": 2, "dayOfMonth": 24}}));
    let r =
        sent_recurrence(&update_event_request("M/1=", &m, &f, "Pacific Standard Time").unwrap());
    assert_eq!(
        r["RecurrencePattern"],
        json!({"__type": "RelativeMonthlyRecurrence:#Exchange", "__typename": "RelativeMonthlyRecurrence",
               "DayOfWeekIndex": "Fourth", "DaysOfWeek": "Thursday", "Interval": 2})
    );
    assert_eq!(
        r["RecurrenceRange"],
        json!({"__type": "NumberedRecurrence:#Exchange", "__typename": "NumberedRecurrence",
               "NumberOfOccurrences": 12, "StartDate": "2026-12-24"})
    );
    // Leg N: every Thursday, 10 times.
    m["recurrence"] = json!({
        "pattern": {"type": "weekly", "interval": 1, "month": 0, "dayOfMonth": 0,
                    "daysOfWeek": ["thursday"], "firstDayOfWeek": "sunday", "index": "first"},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01",
                  "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 10}
    });
    let f = form(json!({"patternType": 2, "weekly": {"interval": 2, "daysOfTheWeek": [4]}}));
    let r =
        sent_recurrence(&update_event_request("M/1=", &m, &f, "Pacific Standard Time").unwrap());
    assert_eq!(
        r["RecurrencePattern"],
        json!({"__type": "WeeklyRecurrence:#Exchange", "__typename": "WeeklyRecurrence",
               "DaysOfWeek": "Thursday", "FirstDayOfWeek": "Sunday", "Interval": 2})
    );
    assert_eq!(
        r["RecurrenceRange"],
        json!({"__type": "NumberedRecurrence:#Exchange", "__typename": "NumberedRecurrence",
               "NumberOfOccurrences": 10, "StartDate": "2026-12-24"})
    );
}

/// The middle tier's pattern may hold its count at the top (`{type,
/// interval}`) or inside its part (`{patternType: 4, relativeMonthly:
/// {interval}}`, as OST itself writes one): a new count goes where the read
/// one is, and a pattern with no count of its own is refused, never sent
/// with the new count lost.
#[test]
fn a_new_count_goes_where_the_middle_tiers_pattern_keeps_its_own() {
    let range = json!({"type": "Numbered", "startDate": "2027-01-04T00:00:00-08:00", "numberOfOccurrences": 12});
    let form = MeetingForm {
        online: true,
        recurrence_changed: true,
        recurrence_kept: true,
        recurrence_interval_set: true,
        ..Default::default()
    };
    let changes = |interval: u64| {
        let f = form_repeat(interval, None);
        json!({
            "subject": "Plan", "startTime": "2027-01-04T10:00:00-08:00", "endTime": "2027-01-04T10:30:00-08:00",
            "eventRecurrencePattern": f["pattern"], "eventRecurrenceRange": f["range"], "attendees": [],
        })
    };
    let series = |pattern: serde_json::Value| {
        json!({"subject": "Plan", "location": "Microsoft Teams Meeting", "attendees": [],
               "eventType": "RecurringMaster", "eventRecurrencePattern": pattern,
               "eventRecurrenceRange": range})
    };
    // Nested.
    let mut ev = series(
        json!({"patternType": 4, "relativeMonthly": {"interval": 1, "daysOfTheWeek": [1], "weekOfMonth": 1}}),
    );
    team_event_changes(&mut ev, &changes(2), &form, "team@example.test").unwrap();
    assert_eq!(
        ev["eventRecurrencePattern"],
        json!({"patternType": 4, "relativeMonthly": {"interval": 2, "daysOfTheWeek": [1], "weekOfMonth": 1}})
    );
    assert_eq!(ev["eventRecurrenceRange"], range);
    // At the top.
    let mut ev = series(
        json!({"type": "RelativeMonthly", "interval": 1, "daysOfWeek": ["Monday"], "index": "First"}),
    );
    team_event_changes(&mut ev, &changes(3), &form, "team@example.test").unwrap();
    assert_eq!(ev["eventRecurrencePattern"]["interval"], 3);
    // Nowhere: refused, nothing changed.
    let mut ev =
        series(json!({"type": "RelativeMonthly", "daysOfWeek": ["Monday"], "index": "First"}));
    let e = team_event_changes(&mut ev, &changes(2), &form, "team@example.test").unwrap_err();
    assert_eq!(e.to_string(), KEPT_REPEAT_REFUSED);
}

/// An end removed from a numbered series through the middle tier (a team's
/// and a personal account's): the range ends never, with no count left, and
/// the pattern stays as read.
#[test]
fn an_end_removed_from_a_numbered_middle_tier_series_ends_never() {
    let pattern = json!({"type": "RelativeMonthly", "interval": 1, "daysOfWeek": ["Monday"], "index": "First"});
    let numbered = json!({"type": "Numbered", "startDate": "2027-01-04T00:00:00-08:00", "numberOfOccurrences": 12});
    let f = form_repeat(1, None);
    // A team's.
    let (mut ev, changes) = team_series(numbered.clone(), 1, None);
    let form = MeetingForm {
        online: true,
        recurrence_changed: true,
        recurrence_kept: true,
        recurrence_range_set: true,
        ..Default::default()
    };
    team_event_changes(&mut ev, &changes, &form, "team@example.test").unwrap();
    assert_eq!(ev["eventRecurrencePattern"], pattern);
    assert_eq!(ev["eventRecurrenceRange"], f["range"]);
    assert!(
        ev["eventRecurrenceRange"]
            .get("numberOfOccurrences")
            .is_none()
    );
    // A personal account's.
    let cur = json!({
        "subject": "Plan", "objectId": "AQMk1", "eventType": "RecurringMaster",
        "startTime": "2027-01-04T10:00:00-08:00", "endTime": "2027-01-04T10:30:00-08:00",
        "eventRecurrencePattern": pattern, "eventRecurrenceRange": numbered,
        "attendees": [{"type": "Organizer", "name": "OST Personal 1"}]
    });
    let me = Me {
        name: "OST Personal 1".into(),
        mail: "p1@outlook.com".into(),
        mri: "8:live:.cid.1".into(),
    };
    let b = personal_update_body(&edited(f.clone(), UNTIL), &me, &cur).unwrap();
    let e = &b["updatedCalendarEvent"];
    assert_eq!(e["eventRecurrencePattern"], pattern);
    assert_eq!(e["eventRecurrenceRange"], f["range"]);
    assert!(
        e["eventRecurrenceRange"]
            .get("numberOfOccurrences")
            .is_none()
    );
}
