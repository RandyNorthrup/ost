// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! This and all following events of a series with a number of meetings
//! (TASK-1039): the new series gets the number left from the occurrence's
//! own day, so the series ended before it and the new one still make the
//! number read, as Exchange's own split keeps it (cal61, T1 D1). Teams
//! 26334 sends no end there instead (T1 D2: "the fourth Thursday, 12
//! times" from January 28 moved to February 4 went as the first Thursday
//! with NoEndRecurrence); OST keeps the end somebody set, on purpose. With
//! the Start date past the series' last meeting none would be left, and
//! nothing is sent.

use super::*;
use crate::test_support::{MockServer, Request};
use jiff::civil::date;
use serde_json::{Value, json};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const OWA: &str = "https://outlook.office.com/owa/service.svc?action=";

fn read(pattern: Value, start: &str, count: u64) -> Value {
    json!({ "pattern": pattern, "range": { "type": "numbered", "startDate": start, "numberOfOccurrences": count } })
}

fn days(read: &Value, count: usize) -> Vec<jiff::civil::Date> {
    series_days(read, count).unwrap()
}

#[test]
fn a_series_days_are_counted_as_exchange_counts_them() {
    // Every 2 days from Thu Dec 31.
    let r = read(json!({"type": "daily", "interval": 2}), "2026-12-31", 3);
    assert_eq!(
        days(&r, 3),
        [date(2026, 12, 31), date(2027, 1, 2), date(2027, 1, 4)]
    );
    // Every 2 weeks on Monday and Friday, weeks from Sunday, from Wed Jan 6:
    // that week's Friday, then the week after next.
    let r = read(
        json!({"type": "weekly", "interval": 2, "daysOfWeek": ["monday", "friday"], "firstDayOfWeek": "sunday"}),
        "2027-01-06",
        4,
    );
    assert_eq!(
        days(&r, 4),
        [
            date(2027, 1, 8),
            date(2027, 1, 18),
            date(2027, 1, 22),
            date(2027, 2, 1)
        ]
    );
    // Day 31: a month without one has its last day.
    let r = read(
        json!({"type": "absoluteMonthly", "interval": 1, "dayOfMonth": 31}),
        "2027-01-31",
        3,
    );
    assert_eq!(
        days(&r, 3),
        [date(2027, 1, 31), date(2027, 2, 28), date(2027, 3, 31)]
    );
    // The fourth Thursday, from Dec 24 (T1 D1/D2's series): its 12th is Nov 25.
    let r = read(
        json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth"}),
        "2026-12-24",
        12,
    );
    let d = days(&r, 12);
    assert_eq!(
        d[..3],
        [date(2026, 12, 24), date(2027, 1, 28), date(2027, 2, 25)]
    );
    assert_eq!(d[11], date(2027, 11, 25));
    // The last weekday of every 2 months.
    let r = read(
        json!({"type": "relativeMonthly", "interval": 2, "index": "last",
               "daysOfWeek": ["monday", "tuesday", "wednesday", "thursday", "friday"]}),
        "2027-01-01",
        2,
    );
    assert_eq!(days(&r, 2), [date(2027, 1, 29), date(2027, 3, 31)]);
    // Feb 29 every year: Feb 28 where there is none.
    let r = read(
        json!({"type": "absoluteYearly", "interval": 1, "month": 2, "dayOfMonth": 29}),
        "2028-02-29",
        2,
    );
    assert_eq!(days(&r, 2), [date(2028, 2, 29), date(2029, 2, 28)]);
    // The first Monday of September.
    let r = read(
        json!({"type": "relativeYearly", "interval": 1, "month": 9, "daysOfWeek": ["monday"], "index": "first"}),
        "2027-01-01",
        2,
    );
    assert_eq!(days(&r, 2), [date(2027, 9, 6), date(2028, 9, 4)]);
    // A pattern it can't read.
    assert!(series_days(&read(json!({"type": "hourly"}), "2027-01-01", 2), 2).is_none());
}

#[test]
fn the_number_left_is_the_series_number_less_those_before_the_split() {
    let r = read(
        json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth"}),
        "2026-12-24",
        12,
    );
    // From January 28 (one before it), wherever the Start goes up to the
    // last meeting.
    assert_eq!(
        numbered_left(&r, date(2027, 1, 28), date(2027, 2, 4)),
        Some(11)
    );
    assert_eq!(
        numbered_left(&r, date(2027, 1, 28), date(2027, 1, 28)),
        Some(11)
    );
    assert_eq!(
        numbered_left(&r, date(2027, 1, 28), date(2027, 11, 25)),
        Some(11)
    );
    // From the first one: all 12; from the last: 1.
    assert_eq!(
        numbered_left(&r, date(2026, 12, 24), date(2026, 12, 24)),
        Some(12)
    );
    assert_eq!(
        numbered_left(&r, date(2027, 11, 25), date(2027, 11, 25)),
        Some(1)
    );
    // The Start past the last meeting: none left.
    assert_eq!(
        numbered_left(&r, date(2027, 1, 28), date(2027, 11, 26)),
        Some(0)
    );
    // No number, or days it can't tell: None.
    assert_eq!(
        numbered_left(
            &json!({"pattern": {"type": "daily"}, "range": {"type": "noEnd", "startDate": "2027-01-01"}}),
            date(2027, 1, 2),
            date(2027, 1, 2)
        ),
        None
    );
}

/// T1 D2's series in Graph's words, its occurrence of January 28 (1:00 PM
/// Pacific) edited this and following.
fn serve_d2(server: &MockServer) {
    server.json(
        "GET",
        &format!("{GRAPH}/me/events/OCC1?"),
        200,
        json!({"subject": "Plan", "isAllDay": false, "showAs": "busy", "seriesMasterId": "MASTER1",
               "type": "occurrence", "originalStart": "2027-01-28T21:00:00Z",
               "originalStartTimeZone": "Pacific Standard Time",
               "start": {"dateTime": "2027-01-28T21:00:00.0000000", "timeZone": "UTC"},
               "end": {"dateTime": "2027-01-28T21:30:00.0000000", "timeZone": "UTC"},
               "location": {"displayName": ""}, "attendees": []}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/me/events/MASTER1?"),
        200,
        json!({"subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "seriesMaster",
               "originalStartTimeZone": "Pacific Standard Time",
               "start": {"dateTime": "2026-12-24T21:00:00.0000000", "timeZone": "UTC"},
               "end": {"dateTime": "2026-12-24T21:30:00.0000000", "timeZone": "UTC"},
               "location": {"displayName": ""}, "attendees": [],
               "recurrence": read(json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth"}), "2026-12-24", 12)}),
    );
    server.json("POST", &format!("{OWA}UpdateCalendarEvent"), 200, json!({"Body": {"ResponseClass": "Success", "ResponseMessages": {"Items": [{"ResponseCode": "NoError"}]}}}));
}

/// The form as MeetingForm sends this and following with the Start date
/// moved to `day` (a Thursday, 1:00 PM Pacific), its rule kept as read and
/// marked as a new start, which names that day's place (TASK-1098).
fn moved_to(day: &str) -> MeetingForm {
    let d: u64 = day[8..].parse().unwrap();
    MeetingForm {
        subject: "Plan".into(),
        start: format!("{day}T13:00:00-08:00"),
        end: format!("{day}T13:30:00-08:00"),
        time_zone: "PacificSt".into(),
        show_as: "Busy".into(),
        scope: "following".into(),
        recurrence: Some(
            json!({"pattern": {"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": 4, "dayOfTheWeekIndex": (d - 1) / 7}},
                                "range": {"startDate": format!("{day}T00:00:00-08:00"), "endDate": null}}),
        ),
        recurrence_changed: true,
        recurrence_kept: true,
        recurrence_start_set: true,
        ..Default::default()
    }
}

fn sent_recurrence(r: &Request) -> Value {
    let b = match r.header("x-owa-urlpostdata") {
        Some(d) => serde_json::from_str(&crate::text::percent_decode_strict(d).unwrap()).unwrap(),
        None => r.json(),
    };
    assert_eq!(b["Body"]["EventScope"], 2);
    b["Body"]["ItemChange"]["Updates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["Path"]["FieldURI"] == "Recurrence")
        .map(|u| u["Item"]["Recurrence"].clone())
        .unwrap_or_default()
}

#[tokio::test]
async fn this_and_following_from_january_28_moved_to_february_4_sends_11_meetings() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in_with(crate::test_support::signed_in_web_config());
    serve_d2(&server);
    send_event_update(&client, "OCC1", &moved_to("2027-02-04"))
        .await
        .unwrap();
    let posts: Vec<Request> = server
        .requests_to(&format!("{OWA}UpdateCalendarEvent"))
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect();
    assert_eq!(posts.len(), 1);
    // (What the count is told from, and the people kept, is asked for: the
    // server here answers with more than that.)
    let asked = server.requests_to(&format!("{GRAPH}/me/events/OCC1?"));
    let fields = asked[0].query("$select").unwrap_or_default();
    for field in [
        "originalStart",
        "originalStartTimeZone",
        "organizer",
        "attendees",
    ] {
        assert!(
            fields.split(',').any(|f| f == field),
            "{field} isn't asked for: {fields}"
        );
    }
    let rec = sent_recurrence(&posts[0]);
    // The new start's place, as Teams sends it (TASK-1098) ...
    assert_eq!(rec["RecurrencePattern"]["DayOfWeekIndex"], "First");
    assert_eq!(rec["RecurrencePattern"]["DaysOfWeek"], "Thursday");
    // ... and the 11 left of 12, not 12 again (13 in all) nor no end.
    assert_eq!(rec["RecurrenceRange"]["__typename"], "NumberedRecurrence");
    assert_eq!(rec["RecurrenceRange"]["NumberOfOccurrences"], 11);
    assert_eq!(rec["RecurrenceRange"]["StartDate"], "2027-02-04");
}

#[tokio::test]
async fn this_and_following_moved_past_the_last_meeting_sends_nothing() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in_with(crate::test_support::signed_in_web_config());
    serve_d2(&server);
    let err = send_event_update(&client, "OCC1", &moved_to("2027-12-02"))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), KEPT_COUNT_GONE);
    assert!(
        server
            .requests_to(&format!("{OWA}UpdateCalendarEvent"))
            .is_empty(),
        "nothing sent"
    );
}

#[test]
fn an_all_day_occurrence_splits_on_its_own_date() {
    let pacific = super::super::events_tz::zone_named("Pacific Standard Time").unwrap();
    let berlin = super::super::events_tz::zone_named("W. Europe Standard Time").unwrap();
    // An all-day one at 00:00 UTC: its date, west and east of UTC.
    assert_eq!(
        split_day("2027-01-03T00:00:00Z", true, &pacific),
        Some(date(2027, 1, 3))
    );
    assert_eq!(
        split_day("2027-01-03T00:00:00Z", true, &berlin),
        Some(date(2027, 1, 3))
    );
    // At its zone's midnight: that date too.
    assert_eq!(
        split_day("2027-01-03T08:00:00Z", true, &pacific),
        Some(date(2027, 1, 3))
    );
    assert_eq!(
        split_day("2027-01-02T23:00:00Z", true, &berlin),
        Some(date(2027, 1, 3))
    );
    // A timed one: its day in the series' zone.
    assert_eq!(
        split_day("2027-01-03T01:00:00Z", false, &pacific),
        Some(date(2027, 1, 2))
    );
    assert_eq!(split_day("x", false, &pacific), None);
}

/// A daily series of 10 from Friday January 1, 2027 in `zone`, its
/// occurrence of the 3rd (`occurrence`: Graph's copy of it, times in UTC)
/// edited this and following from `start` (the form's, with its offset):
/// the Recurrence sent.
fn daily_following(zone: &str, occurrence: Value, start: &str, all_day: bool) -> Value {
    let mut occ = occurrence;
    occ["recurrence"] = json!({
        "pattern": {"type": "daily", "interval": 1, "firstDayOfWeek": "sunday", "index": "first"},
        "range": {"type": "numbered", "startDate": "2027-01-01", "recurrenceTimeZone": zone, "numberOfOccurrences": 10}
    });
    let day = &start[..10];
    let f = MeetingForm {
        subject: "Plan".into(),
        start: start.into(),
        end: start.into(),
        all_day,
        show_as: "Busy".into(),
        scope: "following".into(),
        recurrence: Some(
            json!({"pattern": {"patternType": 1, "daily": {"interval": 1}},
                                "range": {"startDate": format!("{day}{}", &start[10..]), "endDate": null}}),
        ),
        recurrence_changed: true,
        recurrence_kept: true,
        ..Default::default()
    };
    let r = update_event_request("O/1=", &occ, &f, zone).unwrap();
    r["Body"]["ItemChange"]["Updates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["Path"]["FieldURI"] == "Recurrence")
        .map(|u| u["Item"]["Recurrence"].clone())
        .unwrap_or_default()
}

#[test]
fn an_all_day_daily_series_from_its_third_sends_8_west_and_east_of_utc() {
    // (Graph's all-day occurrence: its original start 00:00 UTC on its date.)
    let occ = json!({
        "subject": "Plan", "isAllDay": true, "showAs": "busy", "type": "occurrence", "seriesMasterId": "M",
        "originalStart": "2027-01-03T00:00:00Z",
        "start": {"dateTime": "2027-01-03T00:00:00.0000000", "timeZone": "UTC"},
        "end": {"dateTime": "2027-01-04T00:00:00.0000000", "timeZone": "UTC"},
        "location": {"displayName": ""}, "attendees": []
    });
    for (zone, start) in [
        ("Pacific Standard Time", "2027-01-03T00:00:00-08:00"),
        ("W. Europe Standard Time", "2027-01-03T00:00:00+01:00"),
    ] {
        let rec = daily_following(zone, occ.clone(), start, true);
        assert_eq!(rec["RecurrenceRange"]["NumberOfOccurrences"], 8, "{zone}");
        assert_eq!(rec["RecurrenceRange"]["StartDate"], "2027-01-03", "{zone}");
    }
}

#[test]
fn a_moved_occurrence_splits_at_its_original_day() {
    // The 3rd (10:00 Pacific) moved two days later, to the 5th: still the
    // two before it gone, 8 left, not 6.
    let occ = json!({
        "subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "exception", "seriesMasterId": "M",
        "originalStart": "2027-01-03T18:00:00Z",
        "start": {"dateTime": "2027-01-05T18:00:00.0000000", "timeZone": "UTC"},
        "end": {"dateTime": "2027-01-05T18:30:00.0000000", "timeZone": "UTC"},
        "location": {"displayName": ""}, "attendees": []
    });
    let rec = daily_following(
        "Pacific Standard Time",
        occ,
        "2027-01-05T10:00:00-08:00",
        false,
    );
    assert_eq!(rec["RecurrenceRange"]["NumberOfOccurrences"], 8);
    assert_eq!(rec["RecurrenceRange"]["StartDate"], "2027-01-05");
}
