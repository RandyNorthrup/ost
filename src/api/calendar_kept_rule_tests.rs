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

/// A repeat by date as MeetingForm.qml sends it (its pattern made by
/// repeat_choices.mjs's rule): every `interval` months on day 4, until
/// `end`. A kept save takes only its count and end (the rule as read stays).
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
    assert!(
        e.downcast_ref::<ForThePerson>().is_some(),
        "not for the person"
    );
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

/// A series by date whose start moves in Set recurrence takes the new
/// start's day, as the form shows it ("on day 26"), with its range's kind
/// and count as read; for this and all following events (the start is the
/// event's day, not a new rule's) "day 31" stays day 31.
#[test]
fn a_series_by_date_takes_its_new_starts_day_and_keeps_its_count() {
    let monthly = |day: u64| {
        json!({
            "pattern": {"type": "absoluteMonthly", "interval": 1, "month": 0, "dayOfMonth": day,
                        "firstDayOfWeek": "sunday", "index": "first"},
            "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01",
                      "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 12}
        })
    };
    let form =
        |pattern: serde_json::Value, start: &str, m: (bool, bool), scope: &str| MeetingForm {
            subject: "Plan".into(),
            start: "2027-01-04T10:00:00-08:00".into(),
            end: "2027-01-04T10:30:00-08:00".into(),
            show_as: "Busy".into(),
            recurrence: Some(json!({"pattern": pattern, "range": {"startDate": start}})),
            recurrence_changed: true,
            recurrence_kept: true,
            recurrence_interval_set: m.0,
            recurrence_start_set: m.1,
            scope: scope.into(),
            ..Default::default()
        };
    // Every month on day 24, 12 times; Start 12/24 -> 12/26.
    let f = form(
        json!({"patternType": 3, "monthly": {"interval": 1, "dayOfMonth": 26}}),
        "2026-12-26T00:00:00-08:00",
        (false, true),
        "series",
    );
    let r = sent_recurrence(
        &update_event_request("M/1=", &master(monthly(24)), &f, "Pacific Standard Time").unwrap(),
    );
    assert_eq!(
        r["RecurrencePattern"]["__typename"],
        "AbsoluteMonthlyRecurrence"
    );
    assert_eq!(r["RecurrencePattern"]["DayOfMonth"], 26);
    assert_eq!(r["RecurrencePattern"]["Interval"], 1);
    assert_eq!(
        r["RecurrenceRange"],
        json!({"__type": "NumberedRecurrence:#Exchange", "__typename": "NumberedRecurrence",
               "NumberOfOccurrences": 12, "StartDate": "2026-12-26"})
    );
    // Day 31, this and following from an occurrence on the 30th, every 2
    // months: day 31 (the form's pattern says 30, from the event's day).
    let f = form(
        json!({"patternType": 3, "monthly": {"interval": 2, "dayOfMonth": 30}}),
        "2027-04-30T00:00:00-07:00",
        (true, false),
        "following",
    );
    let r = sent_recurrence(
        &update_event_request("M/1=", &master(monthly(31)), &f, "Pacific Standard Time").unwrap(),
    );
    assert_eq!(r["RecurrencePattern"]["DayOfMonth"], 31);
    assert_eq!(r["RecurrencePattern"]["Interval"], 2);
    // Every year on December 24; Start -> January 5: January 5.
    let yearly = json!({
        "pattern": {"type": "absoluteYearly", "interval": 1, "month": 12, "dayOfMonth": 24,
                    "firstDayOfWeek": "sunday", "index": "first"},
        "range": {"type": "noEnd", "startDate": "2026-12-24", "endDate": "0001-01-01",
                  "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 0}
    });
    let f = form(
        json!({"patternType": 5, "yearly": {"interval": 1, "month": 1, "dayOfMonth": 5}}),
        "2027-01-05T00:00:00-08:00",
        (false, true),
        "series",
    );
    let r = sent_recurrence(
        &update_event_request("M/1=", &master(yearly), &f, "Pacific Standard Time").unwrap(),
    );
    assert_eq!(
        r["RecurrencePattern"],
        json!({"__type": "AbsoluteYearlyRecurrence:#Exchange", "__typename": "AbsoluteYearlyRecurrence",
               "DayOfMonth": 5, "Month": "January"})
    );
    // A relative series takes the weekday and place the form's own pattern
    // names (MeetingForm's relativeMonthly, Sunday 0, First 0 ... Last 4);
    // its count as read. Monday January 11, 2027: the second Monday.
    let f = form(
        json!({"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": 1, "dayOfTheWeekIndex": 1}}),
        "2027-01-11T00:00:00-08:00",
        (false, true),
        "series",
    );
    let r = sent_recurrence(
        &update_event_request(
            "M/1=",
            &master(first_monday_12_times()),
            &f,
            "Pacific Standard Time",
        )
        .unwrap(),
    );
    assert_eq!(
        r["RecurrencePattern"],
        json!({"__type": "RelativeMonthlyRecurrence:#Exchange", "__typename": "RelativeMonthlyRecurrence",
               "DaysOfWeek": "Monday", "DayOfWeekIndex": "Second", "Interval": 1})
    );
    assert_eq!(r["RecurrenceRange"]["NumberOfOccurrences"], 12);
    // Teams' own moves of a fourth Thursday series, measured 2026-12-24
    // (calrel2, Teams desktop): Friday December 18 the third Friday,
    // Thursday December 31 (a fifth week) the last Thursday, Thursday
    // January 28, 2027, the fourth and last, the Fourth; the panel's text
    // for January 14 the second Thursday. February 28, 2027 (a 28-day
    // February): the fourth Sunday, the last too. The form works these out
    // (RepeatChoices.follow, repeat_choices.test.mjs) and names them in its
    // pattern; the save sends them as named.
    let fourth = json!({
        "pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth",
                    "firstDayOfWeek": "sunday", "month": 0, "dayOfMonth": 0},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01",
                  "numberOfOccurrences": 12, "recurrenceTimeZone": "Pacific Standard Time"}
    });
    for (start, (day, d), (place, i)) in [
        ("2026-12-18", ("Friday", 5), ("Third", 2)),
        ("2026-12-31", ("Thursday", 4), ("Last", 4)),
        ("2027-01-14", ("Thursday", 4), ("Second", 1)),
        ("2027-01-28", ("Thursday", 4), ("Fourth", 3)),
        ("2027-02-28", ("Sunday", 0), ("Fourth", 3)),
    ] {
        let f = form(
            json!({"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": d, "dayOfTheWeekIndex": i}}),
            &format!("{start}T00:00:00-08:00"),
            (false, true),
            "series",
        );
        let r = sent_recurrence(
            &update_event_request("M/1=", &master(fourth.clone()), &f, "Pacific Standard Time")
                .unwrap(),
        );
        assert_eq!(r["RecurrencePattern"]["DaysOfWeek"], day, "{start}");
        assert_eq!(r["RecurrencePattern"]["DayOfWeekIndex"], place, "{start}");
        assert_eq!(r["RecurrenceRange"]["NumberOfOccurrences"], 12, "{start}");
    }
}

/// The same through the middle tier: the form's day (and month) where the
/// pattern holds its own, the count as read; a by-date pattern that holds
/// no day is refused; a relative one takes the form's weekday and place, and
/// is refused when the form names none.
#[test]
fn a_middle_tier_series_by_date_takes_its_new_starts_day() {
    let numbered = json!({"type": "Numbered", "startDate": "2026-12-24T00:00:00-08:00", "numberOfOccurrences": 12});
    let form = MeetingForm {
        online: true,
        recurrence_changed: true,
        recurrence_kept: true,
        recurrence_start_set: true,
        ..Default::default()
    };
    let changes = |pattern: serde_json::Value| {
        json!({
            "subject": "Plan", "startTime": "2026-12-26T10:00:00-08:00", "endTime": "2026-12-26T10:30:00-08:00",
            "eventRecurrencePattern": pattern,
            "eventRecurrenceRange": {"startDate": "2026-12-26T00:00:00-08:00"}, "attendees": [],
        })
    };
    let series = |pattern: serde_json::Value| {
        json!({"subject": "Plan", "location": "Microsoft Teams Meeting", "attendees": [],
               "eventType": "RecurringMaster", "eventRecurrencePattern": pattern,
               "eventRecurrenceRange": numbered})
    };
    let to26 = json!({"patternType": 3, "monthly": {"interval": 1, "dayOfMonth": 26}});
    // Nested.
    let mut ev =
        series(json!({"patternType": 3, "absoluteMonthly": {"interval": 1, "dayOfMonth": 24}}));
    team_event_changes(&mut ev, &changes(to26.clone()), &form, "team@example.test").unwrap();
    assert_eq!(
        ev["eventRecurrencePattern"],
        json!({"patternType": 3, "absoluteMonthly": {"interval": 1, "dayOfMonth": 26}})
    );
    assert_eq!(ev["eventRecurrenceRange"]["numberOfOccurrences"], 12);
    assert_eq!(
        ev["eventRecurrenceRange"]["startDate"],
        "2026-12-26T00:00:00-08:00"
    );
    // At the top, yearly: December 24 -> January 5.
    let mut ev =
        series(json!({"type": "AbsoluteYearly", "interval": 1, "month": 12, "dayOfMonth": 24}));
    let to_jan5 = json!({"patternType": 5, "yearly": {"interval": 1, "month": 1, "dayOfMonth": 5}});
    team_event_changes(&mut ev, &changes(to_jan5), &form, "team@example.test").unwrap();
    assert_eq!(
        ev["eventRecurrencePattern"],
        json!({"type": "AbsoluteYearly", "interval": 1, "month": 1, "dayOfMonth": 5})
    );
    // By date, no day held: refused.
    let mut ev = series(json!({"type": "AbsoluteMonthly", "interval": 1}));
    let e = team_event_changes(&mut ev, &changes(to26.clone()), &form, "team@example.test")
        .unwrap_err();
    assert_eq!(e.to_string(), KEPT_REPEAT_REFUSED);
    // Relative: the weekday and place the form's pattern names (Saturday
    // December 26, 2026: the fourth Saturday, the last too, which Teams
    // sends as the Fourth), where the pattern holds them as Graph names
    // them; a shape that doesn't is refused, and so is a form that names no
    // place (its by-date pattern).
    let sat4 = json!({"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": 6, "dayOfTheWeekIndex": 3}});
    let relative = json!({"type": "RelativeMonthly", "interval": 1, "daysOfWeek": ["Monday"], "index": "First", "dayOfMonth": 0});
    let mut ev = series(relative.clone());
    team_event_changes(&mut ev, &changes(sat4.clone()), &form, "team@example.test").unwrap();
    assert_eq!(
        ev["eventRecurrencePattern"],
        json!({"type": "RelativeMonthly", "interval": 1, "daysOfWeek": ["Saturday"], "index": "Fourth", "dayOfMonth": 0})
    );
    // Read in lower case, written in lower case.
    let mut ev = series(
        json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["monday"], "index": "first", "dayOfMonth": 0}),
    );
    team_event_changes(&mut ev, &changes(sat4.clone()), &form, "team@example.test").unwrap();
    assert_eq!(
        ev["eventRecurrencePattern"],
        json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["saturday"], "index": "fourth", "dayOfMonth": 0})
    );
    let mut ev = series(
        json!({"patternType": 4, "relativeMonthly": {"interval": 1, "daysOfTheWeek": [1], "weekOfMonth": 1}}),
    );
    let e = team_event_changes(&mut ev, &changes(sat4), &form, "team@example.test").unwrap_err();
    assert_eq!(e.to_string(), KEPT_REPEAT_REFUSED);
    let mut ev = series(relative);
    let e = team_event_changes(&mut ev, &changes(to26), &form, "team@example.test").unwrap_err();
    assert_eq!(e.to_string(), KEPT_REPEAT_REFUSED);
}

/// The form's words for a series' kept repeat (TASK-1065): Teams' sentence
/// (meeting_info's recurrence_text) for the rule the save sends, from the
/// same inputs, never the form's lossy reading ("on day 4"); where the save
/// refuses, the rule as read.
#[test]
fn the_form_says_the_rule_its_save_sends() {
    let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
    let start: jiff::Timestamp = "2027-01-04T18:00:00Z".parse().unwrap();
    let words = |read: &serde_json::Value, form: serde_json::Value, marks: [bool; 3]| {
        kept_repeat_text(read, &form, marks, start, &pst).unwrap()
    };
    let said = |pattern: serde_json::Value, range: serde_json::Value| {
        crate::calling::meeting_info::recurrence_text(
            &json!({"pattern": pattern, "range": range}),
            start,
            &pst,
        )
        .unwrap()
    };
    let numbered = json!({"type": "numbered"});
    // Relative (the first Monday, 12 times): a new count, Until, a new start.
    let rel = first_monday_12_times();
    let first_monday = |n: u64| json!({"type": "relativeMonthly", "interval": n, "daysOfWeek": ["monday"], "index": "first"});
    let t = words(&rel, form_repeat(2, None), [true, false, false]);
    assert_eq!(t, said(first_monday(2), numbered.clone()));
    assert!(!t.contains("day 4"), "{t}");
    assert_eq!(
        words(
            &rel,
            form_repeat(1, Some("2027-06-07T00:00:00-07:00")),
            [false, true, false]
        ),
        said(
            first_monday(1),
            json!({"type": "endDate", "endDate": "2027-06-07"})
        )
    );
    // (A new start moves a relative rule with it, to the weekday and place
    // the form's pattern names: January 11 is the second Monday.)
    let relative = |from: &str, day: u64, place: u64| {
        json!({"pattern": {"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": day, "dayOfTheWeekIndex": place}},
               "range": {"startDate": from, "endDate": null}})
    };
    let later = relative("2027-01-11T00:00:00-08:00", 1, 1);
    assert_eq!(
        words(&rel, later, [false, false, true]),
        said(
            json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["monday"], "index": "second"}),
            numbered.clone()
        )
    );
    // A fourth Thursday series moved where Teams moved it (2026-12-24): the
    // form says what the save sends, the Fourth for a fourth and last day.
    let fourth_thursday = json!({
        "pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth",
                    "firstDayOfWeek": "sunday", "month": 0, "dayOfMonth": 0},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01", "numberOfOccurrences": 12}
    });
    for (from, (day, d), (place, i)) in [
        ("2026-12-18T00:00:00-08:00", ("friday", 5), ("third", 2)),
        ("2026-12-31T00:00:00-08:00", ("thursday", 4), ("last", 4)),
        ("2027-01-14T00:00:00-08:00", ("thursday", 4), ("second", 1)),
        ("2027-01-28T00:00:00-08:00", ("thursday", 4), ("fourth", 3)),
        ("2027-02-28T00:00:00-08:00", ("sunday", 0), ("fourth", 3)),
    ] {
        let moved = relative(from, d, i);
        assert_eq!(
            words(&fourth_thursday, moved, [false, false, true]),
            said(
                json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": [day], "index": place}),
                numbered.clone()
            ),
            "{from}"
        );
    }
    // By date (day 24, 12 times): a new count, Until, a new start (the 26th).
    let day24 = json!({
        "pattern": {"type": "absoluteMonthly", "interval": 1, "dayOfMonth": 24, "firstDayOfWeek": "sunday",
                    "index": "first", "month": 0, "daysOfWeek": []},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01", "numberOfOccurrences": 12}
    });
    let by_date = |n: u64, day: u64, from: &str, end: Option<&str>| {
        json!({"pattern": {"patternType": 3, "monthly": {"interval": n, "dayOfMonth": day}},
               "range": {"startDate": from, "endDate": end}})
    };
    let on =
        |n: u64, day: u64| json!({"type": "absoluteMonthly", "interval": n, "dayOfMonth": day});
    assert_eq!(
        words(
            &day24,
            by_date(2, 24, "2026-12-24T00:00:00-08:00", None),
            [true, false, false]
        ),
        said(on(2, 24), numbered.clone())
    );
    assert_eq!(
        words(
            &day24,
            by_date(
                1,
                24,
                "2026-12-24T00:00:00-08:00",
                Some("2027-03-24T00:00:00-07:00")
            ),
            [false, true, false]
        ),
        said(
            on(1, 24),
            json!({"type": "endDate", "endDate": "2027-03-24"})
        )
    );
    assert_eq!(
        words(
            &day24,
            by_date(1, 26, "2026-12-26T00:00:00-08:00", None),
            [false, false, true]
        ),
        said(on(1, 26), numbered.clone())
    );
    // Refused (yearly every 2 years can't be sent as read): the rule as read,
    // not the form's.
    let yearly = json!({"pattern": {"type": "absoluteYearly", "interval": 1, "dayOfMonth": 24, "month": 12},
                        "range": {"type": "noEnd", "startDate": "2026-12-24"}});
    let every_2_years = json!({"pattern": {"patternType": 5, "yearly": {"interval": 2, "month": 12, "dayOfMonth": 24}},
                               "range": {"startDate": "2026-12-24T00:00:00-08:00", "endDate": null}});
    assert_eq!(
        words(&yearly, every_2_years, [true, false, false]),
        said(
            json!({"type": "absoluteYearly", "interval": 1, "dayOfMonth": 24, "month": 12}),
            json!({"type": "noEnd"})
        )
    );
}

/// A "last Thursday" series whose start isn't changed stays the last
/// Thursday, whatever its start's day (December 24, 2026, also the fourth):
/// only a new start takes the start's place (TASK-1065).
#[test]
fn a_last_weekday_series_stays_last_while_its_start_stays() {
    let last = json!({
        "pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "last",
                    "firstDayOfWeek": "sunday", "month": 0, "dayOfMonth": 0},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01",
                  "numberOfOccurrences": 12, "recurrenceTimeZone": "Pacific Standard Time"}
    });
    let form = MeetingForm {
        subject: "Plan".into(),
        start: "2026-12-24T10:00:00-08:00".into(),
        end: "2026-12-24T10:30:00-08:00".into(),
        show_as: "Busy".into(),
        recurrence: Some(json!({
            "pattern": {"patternType": 3, "monthly": {"interval": 2, "dayOfMonth": 24}},
            "range": {"startDate": "2026-12-24T00:00:00-08:00"}
        })),
        recurrence_changed: true,
        recurrence_kept: true,
        recurrence_interval_set: true,
        scope: "series".into(),
        ..Default::default()
    };
    let r = sent_recurrence(
        &update_event_request(
            "M/1=",
            &master(last.clone()),
            &form,
            "Pacific Standard Time",
        )
        .unwrap(),
    );
    assert_eq!(r["RecurrencePattern"]["DaysOfWeek"], "Thursday");
    assert_eq!(r["RecurrencePattern"]["DayOfWeekIndex"], "Last");
    assert_eq!(r["RecurrencePattern"]["Interval"], 2);
    let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
    let start: jiff::Timestamp = "2026-12-24T18:00:00Z".parse().unwrap();
    let said =
        |r: &serde_json::Value| crate::calling::meeting_info::recurrence_text(r, start, &pst);
    assert_eq!(
        kept_repeat_text(
            &last,
            form.recurrence.as_ref().unwrap(),
            [true, false, false],
            start,
            &pst
        ),
        said(&json!({
            "pattern": {"type": "relativeMonthly", "interval": 2, "daysOfWeek": ["thursday"], "index": "last"},
            "range": {"type": "numbered"}
        }))
    );
}

/// Outlook's time line for a kept repeat (TASK-1159): the rule a save sends,
/// with the day of a numbered relative one's last meeting, Outlook's "until"
/// (Teams 26334, tl1 2026-12-26: the fourth Thursday 12 times from Thu
/// 2027-01-28 says "until Thu 12/23/2027").
#[test]
fn a_kept_rule_for_the_time_line_names_its_last_meeting() {
    let rule = |ty: &str,
                index: &str,
                day: &str,
                month: u64,
                interval: u64,
                start: &str,
                n: u64| {
        json!({
            "pattern": {"type": ty, "interval": interval, "daysOfWeek": [day], "index": index, "month": month,
                        "dayOfMonth": 0, "firstDayOfWeek": "sunday"},
            "range": {"type": "numbered", "startDate": start, "endDate": "0001-01-01", "numberOfOccurrences": n}
        })
    };
    let last =
        |read: &serde_json::Value| kept_series_rule(read, &json!({}), [false; 3])["last"].clone();
    let thursday = |index: &str, start: &str, interval: u64, n: u64| {
        last(&rule(
            "relativeMonthly",
            index,
            "thursday",
            0,
            interval,
            start,
            n,
        ))
    };
    assert_eq!(
        thursday("fourth", "2027-01-28", 1, 12),
        json!("2027-12-23"),
        "tl1's r5"
    );
    // Jan 28, Feb 25, Mar 25; a start after its month's meeting: Feb 25, Mar 25.
    assert_eq!(thursday("last", "2027-01-28", 1, 3), json!("2027-03-25"));
    assert_eq!(thursday("fourth", "2027-01-29", 1, 2), json!("2027-03-25"));
    // Every 2 months: Jan 28, Mar 25, May 27.
    assert_eq!(thursday("fourth", "2027-01-28", 2, 3), json!("2027-05-27"));
    assert_eq!(
        thursday("fourth", "2026-12-24", 1, 12),
        json!("2027-11-25"),
        "O1's series"
    );
    // Yearly, the fourth Thursday of January: 2027-01-28, 2028-01-27, 2029-01-25.
    assert_eq!(
        last(&rule(
            "relativeYearly",
            "fourth",
            "thursday",
            1,
            1,
            "2027-01-28",
            3
        )),
        json!("2029-01-25")
    );
    // The rule as read comes back whole, `last` added.
    let read = first_monday_12_times();
    let mut back = kept_series_rule(&read, &json!({}), [false; 3]);
    assert_eq!(back["last"], json!("2027-12-06"));
    back.as_object_mut().unwrap().remove("last");
    assert_eq!(back, read);
    // A new count (every 2 months) is the rule a save sends: the 12th meeting moves.
    let sent = kept_series_rule(&read, &form_repeat(2, None), [true, false, false]);
    assert_eq!(sent["pattern"]["type"], json!("relativeMonthly"));
    assert_eq!(sent["pattern"]["interval"], json!(2));
    assert_eq!(sent["pattern"]["index"], json!("first"));
    assert_eq!(sent["last"], json!("2028-11-06"));
    // No last: no count, two weekdays, a rule by the day of the month.
    let mut no_end = rule(
        "relativeMonthly",
        "fourth",
        "thursday",
        0,
        1,
        "2027-01-28",
        12,
    );
    no_end["range"] = json!({"type": "noEnd", "startDate": "2027-01-28"});
    assert!(
        kept_series_rule(&no_end, &json!({}), [false; 3])
            .get("last")
            .is_none()
    );
    let mut two = rule("relativeMonthly", "first", "monday", 0, 1, "2027-02-01", 6);
    two["pattern"]["daysOfWeek"] = json!(["monday", "wednesday"]);
    assert!(
        kept_series_rule(&two, &json!({}), [false; 3])
            .get("last")
            .is_none()
    );
    let by_day = json!({"pattern": {"type": "absoluteMonthly", "interval": 1, "dayOfMonth": 28},
                        "range": {"type": "numbered", "startDate": "2027-01-28", "numberOfOccurrences": 12}});
    assert!(
        kept_series_rule(&by_day, &json!({}), [false; 3])
            .get("last")
            .is_none()
    );
}

/// A kept series moved by the Start date alone, with what MeetingForm sends
/// for it (TASK-1098): the day choice followed to the new start (its
/// `relativeMonthly` or `monthly` pattern) and only the start marked. The
/// update sends the new start's place, as the form's radio shows it and as
/// Teams sent it (calrel2): the last Thursday for December 31, the fourth
/// for January 28; a series by date the new start's day. The form's words
/// say the same rule.
#[test]
fn a_series_moved_by_its_start_date_sends_the_day_the_form_shows() {
    let fourth = json!({
        "pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth",
                    "firstDayOfWeek": "sunday", "month": 0, "dayOfMonth": 0},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01",
                  "numberOfOccurrences": 12, "recurrenceTimeZone": "Pacific Standard Time"}
    });
    let by_date = json!({
        "pattern": {"type": "absoluteMonthly", "interval": 1, "dayOfMonth": 24,
                    "firstDayOfWeek": "sunday", "month": 0, "index": "first"},
        "range": {"type": "numbered", "startDate": "2026-12-24", "endDate": "0001-01-01",
                  "numberOfOccurrences": 12, "recurrenceTimeZone": "Pacific Standard Time"}
    });
    let moved = |day: &str, pattern: serde_json::Value| MeetingForm {
        subject: "Plan".into(),
        start: format!("{day}T10:00:00-08:00"),
        end: format!("{day}T10:30:00-08:00"),
        show_as: "Busy".into(),
        recurrence: Some(
            json!({"pattern": pattern, "range": {"startDate": format!("{day}T00:00:00-08:00")}}),
        ),
        recurrence_changed: true,
        recurrence_kept: true,
        recurrence_start_set: true,
        scope: "series".into(),
        ..Default::default()
    };
    let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
    for (day, place, name) in [("2026-12-31", 4, "Last"), ("2027-01-28", 3, "Fourth")] {
        let f = moved(
            day,
            json!({"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": 4, "dayOfTheWeekIndex": place}}),
        );
        let r = sent_recurrence(
            &update_event_request("M/1=", &master(fourth.clone()), &f, "Pacific Standard Time")
                .unwrap(),
        );
        assert_eq!(
            r["RecurrencePattern"],
            json!({"__type": "RelativeMonthlyRecurrence:#Exchange", "__typename": "RelativeMonthlyRecurrence",
                   "DaysOfWeek": "Thursday", "DayOfWeekIndex": name, "Interval": 1}),
            "{day}"
        );
        assert_eq!(r["RecurrenceRange"]["StartDate"], day, "{day}");
        assert_eq!(r["RecurrenceRange"]["NumberOfOccurrences"], 12, "{day}");
        let start: jiff::Timestamp = format!("{day}T18:00:00Z").parse().unwrap();
        let said = kept_repeat_text(
            &fourth,
            f.recurrence.as_ref().unwrap(),
            [false, false, true],
            start,
            &pst,
        );
        let want = crate::calling::meeting_info::recurrence_text(
            &json!({"pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": name.to_ascii_lowercase()},
                    "range": {"type": "numbered", "numberOfOccurrences": 12}}),
            start,
            &pst,
        );
        assert_eq!(said, want, "{day}");
    }
    let f = moved(
        "2026-12-26",
        json!({"patternType": 3, "monthly": {"interval": 1, "dayOfMonth": 26}}),
    );
    let r = sent_recurrence(
        &update_event_request("M/1=", &master(by_date), &f, "Pacific Standard Time").unwrap(),
    );
    assert_eq!(r["RecurrencePattern"]["DayOfMonth"], 26);
    assert_eq!(r["RecurrenceRange"]["StartDate"], "2026-12-26");
    assert_eq!(r["RecurrenceRange"]["NumberOfOccurrences"], 12);
}

/// A relative series moved by its start, on both save paths (Outlook's
/// UpdateCalendarEvent and the middle tier), sends the weekday, place and
/// month the form's own pattern names, never one worked out again from the
/// start: a "last Thursday" series (Codex's case) moved to Thursday January
/// 28, 2027, the fourth and last, goes as the Last when the form names the
/// Last and as the Fourth when it names the Fourth; December 31, 2026 (a
/// fifth week) as the Last; yearly likewise, in the form's month.
#[test]
fn a_moved_relative_series_sends_the_place_its_form_names() {
    let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
    // (Monthly or yearly, the start, the form's place (First 0 ... Last 4)
    // and the word for it, the month (yearly) as a number and as Outlook
    // names it.)
    let rows = [
        (false, "2027-01-28", 3, "Fourth", 1, "January"),
        (false, "2027-01-28", 4, "Last", 1, "January"),
        (false, "2026-12-31", 4, "Last", 12, "December"),
        (true, "2027-01-28", 3, "Fourth", 1, "January"),
        (true, "2027-01-28", 4, "Last", 1, "January"),
        (true, "2026-12-31", 4, "Last", 12, "December"),
    ];
    for (yearly, start, place, word, month, month_name) in rows {
        let case = format!("{start} {word} yearly={yearly}");
        let pattern = if yearly {
            json!({"patternType": 6, "relativeYearly": {"interval": 1, "dayOfTheWeek": 4, "dayOfTheWeekIndex": place, "month": month}})
        } else {
            json!({"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": 4, "dayOfTheWeekIndex": place}})
        };
        let from = format!("{start}T00:00:00-08:00");
        // Outlook's path: a last Thursday series (of November, yearly) as
        // Graph reads it.
        let read = if yearly {
            json!({"pattern": {"type": "relativeYearly", "interval": 1, "daysOfWeek": ["thursday"], "index": "last",
                               "month": 11, "firstDayOfWeek": "sunday", "dayOfMonth": 0},
                   "range": {"type": "noEnd", "startDate": "2026-11-26", "endDate": "0001-01-01",
                             "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 0}})
        } else {
            json!({"pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "last",
                               "firstDayOfWeek": "sunday", "month": 0, "dayOfMonth": 0},
                   "range": {"type": "numbered", "startDate": "2026-11-26", "endDate": "0001-01-01",
                             "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 12}})
        };
        let form = MeetingForm {
            subject: "Plan".into(),
            start: format!("{start}T10:00:00-08:00"),
            end: format!("{start}T10:30:00-08:00"),
            show_as: "Busy".into(),
            recurrence: Some(json!({"pattern": pattern, "range": {"startDate": from}})),
            recurrence_changed: true,
            recurrence_kept: true,
            recurrence_start_set: true,
            scope: "series".into(),
            ..Default::default()
        };
        let r = sent_recurrence(
            &update_event_request(
                "M/1=",
                &master(read.clone()),
                &form,
                "Pacific Standard Time",
            )
            .unwrap(),
        );
        let want = if yearly {
            json!({"__type": "RelativeYearlyRecurrence:#Exchange", "__typename": "RelativeYearlyRecurrence",
                   "DaysOfWeek": "Thursday", "DayOfWeekIndex": word, "Month": month_name})
        } else {
            json!({"__type": "RelativeMonthlyRecurrence:#Exchange", "__typename": "RelativeMonthlyRecurrence",
                   "DaysOfWeek": "Thursday", "DayOfWeekIndex": word, "Interval": 1})
        };
        assert_eq!(r["RecurrencePattern"], want, "Outlook {case}");
        assert_eq!(r["RecurrenceRange"]["StartDate"], start, "Outlook {case}");
        // (The form's words say the same rule.)
        let at: jiff::Timestamp = format!("{start}T18:00:00Z").parse().unwrap();
        let mut said = read.clone();
        said["pattern"]["index"] = json!(word.to_ascii_lowercase());
        if yearly {
            said["pattern"]["month"] = json!(month);
        }
        said["range"]["startDate"] = json!(start);
        assert_eq!(
            kept_repeat_text(
                &read,
                form.recurrence.as_ref().unwrap(),
                [false, false, true],
                at,
                &pst
            ),
            crate::calling::meeting_info::recurrence_text(&said, at, &pst),
            "words {case}"
        );
        // The middle tier's path: the same series as it reads it.
        let mt = if yearly {
            json!({"type": "RelativeYearly", "interval": 1, "daysOfWeek": ["Thursday"], "index": "Last", "month": 11, "dayOfMonth": 0})
        } else {
            json!({"type": "RelativeMonthly", "interval": 1, "daysOfWeek": ["Thursday"], "index": "Last", "dayOfMonth": 0})
        };
        let mut ev = json!({"subject": "Plan", "location": "Microsoft Teams Meeting", "attendees": [],
                            "eventType": "RecurringMaster", "eventRecurrencePattern": mt,
                            "eventRecurrenceRange": {"type": "Numbered", "startDate": "2026-11-26T00:00:00-08:00", "numberOfOccurrences": 12}});
        let changes = json!({
            "subject": "Plan", "startTime": format!("{start}T10:00:00-08:00"), "endTime": format!("{start}T10:30:00-08:00"),
            "eventRecurrencePattern": form.recurrence.as_ref().unwrap()["pattern"],
            "eventRecurrenceRange": {"startDate": from}, "attendees": [],
        });
        let online = MeetingForm {
            online: true,
            ..form.clone()
        };
        team_event_changes(&mut ev, &changes, &online, "team@example.test").unwrap();
        let mut want = json!({"type": if yearly { "RelativeYearly" } else { "RelativeMonthly" }, "interval": 1,
                              "daysOfWeek": ["Thursday"], "index": word, "dayOfMonth": 0});
        if yearly {
            want["month"] = json!(month);
        }
        assert_eq!(ev["eventRecurrencePattern"], want, "middle tier {case}");
    }
}

/// What Outlook is sent for every changed row of MeetingForm's table
/// (tst_calendar_repeat_choices.qml's
/// test_a_month_or_year_series_and_what_is_done_to_it): a month's or year's
/// series by date or relative, every 1 or 2, read on its own day or one it
/// was clamped to (day 31 on April 30, February 29 on February 28), with a
/// new count, another day choice, the Start date a week on or a new unit,
/// as the form sends each (its rule and marks). Outlook's yearly repeats
/// have no count: a yearly rule every 2 years, kept or new, is refused, never
/// sent as every year; one set back to every year goes.
#[test]
fn a_series_as_the_form_sends_it_goes_or_is_refused() {
    fn graph(kind: &str, n: u64, clamped: bool) -> (serde_json::Value, &'static str) {
        let (pattern, start, at) = match (kind, clamped) {
            ("absM", false) => (
                json!({"type": "absoluteMonthly", "dayOfMonth": 24, "month": 0, "daysOfWeek": [], "index": "first"}),
                "2026-12-24",
                "2026-12-24",
            ),
            ("absM", true) => (
                json!({"type": "absoluteMonthly", "dayOfMonth": 31, "month": 0, "daysOfWeek": [], "index": "first"}),
                "2027-01-31",
                "2027-04-30",
            ),
            ("relM", _) => (
                json!({"type": "relativeMonthly", "dayOfMonth": 0, "month": 0, "daysOfWeek": ["thursday"], "index": "fourth"}),
                "2026-12-24",
                "2026-12-24",
            ),
            ("absY", false) => (
                json!({"type": "absoluteYearly", "dayOfMonth": 24, "month": 12, "daysOfWeek": [], "index": "first"}),
                "2026-12-24",
                "2026-12-24",
            ),
            ("absY", true) => (
                json!({"type": "absoluteYearly", "dayOfMonth": 29, "month": 2, "daysOfWeek": [], "index": "first"}),
                "2024-02-29",
                "2027-02-28",
            ),
            _ => (
                json!({"type": "relativeYearly", "dayOfMonth": 0, "month": 12, "daysOfWeek": ["thursday"], "index": "fourth"}),
                "2026-12-24",
                "2026-12-24",
            ),
        };
        let mut p = pattern;
        p["interval"] = json!(n);
        p["firstDayOfWeek"] = json!("sunday");
        (
            json!({"pattern": p, "range": {"type": "noEnd", "startDate": start, "endDate": "0001-01-01",
                                            "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 0}}),
            at,
        )
    }
    let m = |n: u64, d: u64| json!({"patternType": 3, "monthly": {"interval": n, "dayOfMonth": d}});
    let rm = |n: u64, p: u64| json!({"patternType": 4, "relativeMonthly": {"interval": n, "dayOfTheWeek": 4, "dayOfTheWeekIndex": p}});
    let y = |n: u64, mo: u64, d: u64| json!({"patternType": 5, "yearly": {"interval": n, "month": mo, "dayOfMonth": d}});
    let ry = |n: u64, p: u64| json!({"patternType": 6, "relativeYearly": {"interval": n, "month": 12, "dayOfTheWeek": 4, "dayOfTheWeekIndex": p}});
    let abs_m = |d: u64, n: u64| json!({"__type": "AbsoluteMonthlyRecurrence:#Exchange", "__typename": "AbsoluteMonthlyRecurrence", "DayOfMonth": d, "Interval": n});
    let rel_m = |place: &str, n: u64| json!({"__type": "RelativeMonthlyRecurrence:#Exchange", "__typename": "RelativeMonthlyRecurrence", "DaysOfWeek": "Thursday", "DayOfWeekIndex": place, "Interval": n});
    let abs_y = |d: u64, mo: &str| json!({"__type": "AbsoluteYearlyRecurrence:#Exchange", "__typename": "AbsoluteYearlyRecurrence", "DayOfMonth": d, "Month": mo});
    let rel_y = |place: &str| json!({"__type": "RelativeYearlyRecurrence:#Exchange", "__typename": "RelativeYearlyRecurrence", "DaysOfWeek": "Thursday", "DayOfWeekIndex": place, "Month": "December"});
    // (kind, clamped, n, what was done, the form's rule, its marks ("kept"
    // with i: count, s: start, or "new"), the event's day, what Outlook is
    // sent or Null: refused.)
    let mut rows = Vec::new();
    for n in [1u64, 2] {
        let o = if n == 1 { 2 } else { 1 };
        let yearly_or_refused =
            |v: serde_json::Value| if n == 1 { v } else { serde_json::Value::Null };
        rows.extend([
            (
                "absM",
                false,
                n,
                "count",
                m(o, 24),
                "kept i",
                "2026-12-24",
                abs_m(24, o),
            ),
            (
                "absM",
                false,
                n,
                "choice",
                rm(n, 3),
                "new",
                "2026-12-24",
                rel_m("Fourth", n),
            ),
            (
                "absM",
                false,
                n,
                "start",
                m(n, 31),
                "kept s",
                "2026-12-31",
                abs_m(31, n),
            ),
            (
                "absM",
                false,
                n,
                "unit",
                y(1, 12, 24),
                "new",
                "2026-12-24",
                abs_y(24, "December"),
            ),
            (
                "absM",
                true,
                n,
                "count",
                m(o, 30),
                "kept i",
                "2027-04-30",
                abs_m(31, o),
            ),
            (
                "absM",
                true,
                n,
                "choice",
                m(n, 30),
                "new",
                "2027-04-30",
                abs_m(30, n),
            ),
            (
                "absM",
                true,
                n,
                "start",
                m(n, 7),
                "kept",
                "2027-05-07",
                abs_m(31, n),
            ),
            (
                "absM",
                true,
                n,
                "unit",
                y(1, 4, 30),
                "new",
                "2027-04-30",
                abs_y(30, "April"),
            ),
            (
                "relM",
                false,
                n,
                "count",
                rm(o, 3),
                "kept i",
                "2026-12-24",
                rel_m("Fourth", o),
            ),
            (
                "relM",
                false,
                n,
                "choice",
                m(n, 24),
                "new",
                "2026-12-24",
                abs_m(24, n),
            ),
            (
                "relM",
                false,
                n,
                "start",
                rm(n, 4),
                "kept s",
                "2026-12-31",
                rel_m("Last", n),
            ),
            (
                "relM",
                false,
                n,
                "unit",
                y(1, 12, 24),
                "new",
                "2026-12-24",
                abs_y(24, "December"),
            ),
            (
                "absY",
                false,
                n,
                "choice",
                ry(n, 3),
                "new",
                "2026-12-24",
                yearly_or_refused(rel_y("Fourth")),
            ),
            (
                "absY",
                false,
                n,
                "start",
                y(n, 12, 31),
                "kept s",
                "2026-12-31",
                yearly_or_refused(abs_y(31, "December")),
            ),
            (
                "absY",
                false,
                n,
                "unit",
                m(n, 24),
                "new",
                "2026-12-24",
                abs_m(24, n),
            ),
            (
                "relY",
                false,
                n,
                "choice",
                y(n, 12, 24),
                "new",
                "2026-12-24",
                yearly_or_refused(abs_y(24, "December")),
            ),
            (
                "relY",
                false,
                n,
                "start",
                ry(n, 4),
                "kept s",
                "2026-12-31",
                yearly_or_refused(rel_y("Last")),
            ),
            (
                "relY",
                false,
                n,
                "unit",
                m(n, 24),
                "new",
                "2026-12-24",
                abs_m(24, n),
            ),
            (
                "absY",
                true,
                n,
                "choice",
                y(n, 2, 28),
                "new",
                "2027-02-28",
                yearly_or_refused(abs_y(28, "February")),
            ),
            (
                "absY",
                true,
                n,
                "start",
                y(n, 3, 7),
                "kept",
                "2027-03-07",
                yearly_or_refused(abs_y(29, "February")),
            ),
            (
                "absY",
                true,
                n,
                "unit",
                m(n, 28),
                "new",
                "2027-02-28",
                abs_m(28, n),
            ),
        ]);
        if n == 2 {
            rows.extend([
                (
                    "absY",
                    false,
                    n,
                    "count",
                    y(1, 12, 24),
                    "kept i",
                    "2026-12-24",
                    abs_y(24, "December"),
                ),
                (
                    "relY",
                    false,
                    n,
                    "count",
                    ry(1, 3),
                    "kept i",
                    "2026-12-24",
                    rel_y("Fourth"),
                ),
                (
                    "absY",
                    true,
                    n,
                    "count",
                    y(1, 2, 28),
                    "kept i",
                    "2027-02-28",
                    abs_y(29, "February"),
                ),
            ]);
        }
    }
    for (kind, clamped, n, act, pattern, marks, day, want) in rows {
        let case = format!("{kind} clamped={clamped} every {n}: {act}");
        let (read, _) = graph(kind, n, clamped);
        let range_start = if act == "start" {
            day
        } else {
            read["range"]["startDate"].as_str().unwrap()
        };
        let form = MeetingForm {
            subject: "Plan".into(),
            start: format!("{day}T10:00:00-08:00"),
            end: format!("{day}T10:30:00-08:00"),
            show_as: "Busy".into(),
            recurrence: Some(
                json!({"pattern": pattern, "range": {"startDate": format!("{range_start}T00:00:00-08:00")}}),
            ),
            recurrence_changed: true,
            recurrence_kept: marks.starts_with("kept"),
            recurrence_interval_set: marks.contains(" i"),
            recurrence_start_set: marks.contains(" s"),
            scope: "series".into(),
            ..Default::default()
        };
        let sent = update_event_request("M/1=", &master(read), &form, "Pacific Standard Time");
        if want.is_null() {
            let err = sent.map(|r| sent_recurrence(&r)).unwrap_err();
            // (Words for the person, shown as they are: TASK-1174.)
            assert!(
                err.downcast_ref::<ForThePerson>().is_some(),
                "{case}: not for the person"
            );
            assert_eq!(err.to_string(), KEPT_REPEAT_REFUSED, "{case}");
            continue;
        }
        let r = sent_recurrence(&sent.unwrap_or_else(|e| panic!("{case}: {e}")));
        assert_eq!(r["RecurrencePattern"], want, "{case}");
        if act == "start" {
            assert_eq!(r["RecurrenceRange"]["StartDate"], day, "{case}");
        }
    }
}

/// A channel meeting's words for its kept repeat (TASK-1038) are those of
/// the rule its save sends through the middle tier, not Outlook's: a series
/// every two years with its Until set keeps every two years there and ends
/// on the new date, where Outlook's path keeps nothing and its words stay
/// the rule as read. A relative rule with a new count says the same on both
/// paths; where the middle tier refuses, the rule as read.
#[test]
fn a_channel_meeting_says_the_rule_the_middle_tier_sends() {
    let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
    let start: jiff::Timestamp = "2027-01-04T18:00:00Z".parse().unwrap();
    let said = |r: serde_json::Value| {
        crate::calling::meeting_info::recurrence_text(&r, start, &pst).unwrap()
    };
    let every_2_years = json!({
        "pattern": {"type": "absoluteYearly", "interval": 2, "month": 1, "dayOfMonth": 4,
                    "firstDayOfWeek": "sunday", "index": "first", "daysOfWeek": []},
        "range": {"type": "noEnd", "startDate": "2027-01-04", "endDate": "0001-01-01",
                  "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 0}
    });
    let until_june = json!({
        "pattern": {"patternType": 5, "yearly": {"interval": 2, "month": 1, "dayOfMonth": 4}},
        "range": {"startDate": "2027-01-04T00:00:00-08:00", "endDate": "2035-06-29T00:00:00-08:00"}
    });
    let until = [false, true, false];
    let mt = kept_repeat_text_mt(&every_2_years, &until_june, until, start, &pst).unwrap();
    assert_eq!(
        mt,
        said(json!({"pattern": every_2_years["pattern"],
                    "range": {"type": "endDate", "startDate": "2027-01-04", "endDate": "2035-06-29"}}))
    );
    assert!(mt.contains("June 29"), "{mt}");
    let outlook = kept_repeat_text(&every_2_years, &until_june, until, start, &pst).unwrap();
    assert_eq!(
        outlook,
        said(every_2_years.clone()),
        "Outlook's path keeps nothing"
    );
    assert!(!outlook.contains("June 29"), "{outlook}");

    // The fourth Thursday, every two months: the same words on both paths.
    let fourth = json!({
        "pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth"},
        "range": {"type": "noEnd", "startDate": "2026-12-24"}
    });
    let two_months = json!({
        "pattern": {"patternType": 3, "monthly": {"interval": 2, "dayOfMonth": 24}},
        "range": {"startDate": "2026-12-24T00:00:00-08:00"}
    });
    let interval = [true, false, false];
    let mt = kept_repeat_text_mt(&fourth, &two_months, interval, start, &pst).unwrap();
    assert_eq!(
        mt,
        kept_repeat_text(&fourth, &two_months, interval, start, &pst).unwrap()
    );
    assert!(
        mt.contains("every other month") && mt.contains("Fourth Thursday"),
        "{mt}"
    );

    // A pattern the middle tier can't write the count into: the rule as read.
    let no_count = json!({"pattern": {"type": "relativeMonthly", "daysOfWeek": ["thursday"], "index": "fourth"},
                          "range": {"type": "noEnd", "startDate": "2026-12-24"}});
    assert_eq!(
        kept_repeat_text_mt(&no_count, &two_months, interval, start, &pst).unwrap(),
        said(no_count.clone())
    );
}

/// A series that already repeats every two years (made in Outlook or
/// through Graph; Teams' form has no number for a yearly repeat) keeps
/// that when it is edited, wherever it lives. Outlook's UpdateCalendarEvent
/// has no interval for a yearly repeat, so there an edit of its repeat
/// sends nothing and says so; an edit that leaves the repeat alone sends
/// no Recurrence. The middle tier (a team's, a personal account's) keeps
/// the series' own interval unless the count itself was changed.
#[test]
fn a_series_every_two_years_keeps_it_when_edited() {
    let every_2_years = json!({
        "pattern": {"type": "absoluteYearly", "interval": 2, "month": 1, "dayOfMonth": 4,
                    "firstDayOfWeek": "sunday", "index": "first", "daysOfWeek": []},
        "range": {"type": "noEnd", "startDate": "2027-01-04", "endDate": "0001-01-01",
                  "recurrenceTimeZone": "Pacific Standard Time", "numberOfOccurrences": 0}
    });
    // The form's reading of it: every `interval` years on January 4, until `end`.
    let yearly = |interval: u64, end: Option<&str>| {
        json!({"pattern": {"patternType": 5, "yearly": {"interval": interval, "month": 1, "dayOfMonth": 4}},
               "range": {"startDate": "2027-01-04T00:00:00-08:00", "endDate": end}})
    };
    let m = master(every_2_years);
    // Your calendar: Until set, the dates moved, or (as Teams' form would
    // leave it) the number gone: nothing is sent, never every year.
    for (f, marks) in [
        (yearly(2, Some("2035-01-04T00:00:00-08:00")), UNTIL),
        (yearly(2, None), AS_READ),
        (yearly(1, None), AS_READ),
    ] {
        let e = update_event_request("M/1=", &m, &edited(f, marks), "Pacific Standard Time")
            .expect_err("sent")
            .to_string();
        assert_eq!(e, KEPT_REPEAT_REFUSED);
    }
    // Only its title changed: no Recurrence goes.
    let mut f = edited(yearly(2, None), AS_READ);
    f.recurrence_changed = false;
    f.subject = "Plan B".into();
    let r = update_event_request("M/1=", &m, &f, "Pacific Standard Time").unwrap();
    assert_eq!(sent_recurrence(&r), serde_json::Value::Null);

    // A team's series: Until set, or the form's year without a number,
    // keeps every two years.
    let pattern = json!({"type": "AbsoluteYearly", "interval": 2, "month": 1, "dayOfMonth": 4});
    let range = json!({"type": "NoEnd", "startDate": "2027-01-04T00:00:00-08:00"});
    let form = |m: Marks| MeetingForm {
        online: true,
        recurrence_changed: true,
        recurrence_kept: m.kept,
        recurrence_range_set: m.range_set,
        recurrence_interval_set: m.interval_set,
        ..Default::default()
    };
    for (f, marks) in [
        (yearly(2, Some("2035-01-04T00:00:00-08:00")), UNTIL),
        (yearly(1, None), AS_READ),
    ] {
        let mut ev = json!({"subject": "Plan", "location": "Microsoft Teams Meeting", "attendees": [],
                            "eventType": "RecurringMaster",
                            "eventRecurrencePattern": pattern, "eventRecurrenceRange": range});
        let changes = json!({
            "subject": "Plan", "startTime": "2027-01-04T10:00:00-08:00", "endTime": "2027-01-04T10:30:00-08:00",
            "eventRecurrencePattern": f["pattern"], "eventRecurrenceRange": f["range"], "attendees": [],
        });
        team_event_changes(&mut ev, &changes, &form(marks), "team@example.test").unwrap();
        assert_eq!(ev["eventRecurrencePattern"]["interval"], 2);
        assert_eq!(ev["eventRecurrencePattern"]["type"], "AbsoluteYearly");
    }

    // A personal account's series: the same.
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
    for (f, marks) in [
        (yearly(2, Some("2035-01-04T00:00:00-08:00")), UNTIL),
        (yearly(1, None), AS_READ),
    ] {
        let b = personal_update_body(&edited(f, marks), &me, &cur).unwrap();
        assert_eq!(b["updatedCalendarEvent"]["eventRecurrencePattern"], pattern);
    }
}
