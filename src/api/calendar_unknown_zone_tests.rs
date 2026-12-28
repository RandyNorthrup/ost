// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Events in a time zone OST doesn't know, the next one Windows adds
//! (TASK-1121): a series' times are never worked out in another zone.
//! Changed ones are refused, untouched ones stay out of what is sent (or go
//! back as they were read), and everything else about the series can change.

use super::*;
use crate::test_support::{self as ts, MockServer, Reply, Request};
use serde_json::{Value, json};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const OWA: &str = "https://outlook.office.com/owa/service.svc?action=UpdateCalendarEvent";
const UNKNOWN: &str = "Atlantis Standard Time";
const REFUSED: &str = "OST doesn't know this series' time zone";

fn form(start: &str, end: &str) -> MeetingForm {
    MeetingForm {
        subject: "Weekly 2".into(),
        start: start.into(),
        end: end.into(),
        show_as: "Busy".into(),
        scope: "series".into(),
        time_zone: "PacificSt".into(),
        ..Default::default()
    }
}

/// Graph's event, its times in UTC.
fn event(kind: &str, start: &str, end: &str) -> Value {
    json!({
        "subject": "Weekly", "isAllDay": false, "showAs": "busy", "type": kind,
        "start": { "dateTime": format!("{start}.0000000"), "timeZone": "UTC" },
        "end": { "dateTime": format!("{end}.0000000"), "timeZone": "UTC" },
        "location": { "displayName": "" }, "attendees": []
    })
}

/// A series from December, 10:00-10:30 in a zone at UTC-8 then.
fn master() -> Value {
    let mut m = event("seriesMaster", "2026-12-07T18:00:00", "2026-12-07T18:30:00");
    m["originalStartTimeZone"] = UNKNOWN.into();
    m["recurrence"] = json!({
        "pattern": {"type": "weekly", "interval": 1, "daysOfWeek": ["monday"]},
        "range": {"type": "noEnd", "startDate": "2026-12-07", "recurrenceTimeZone": UNKNOWN}
    });
    m
}

fn fields(request: &Value) -> Vec<&str> {
    request["Body"]["ItemChange"]["Updates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["Path"]["FieldURI"].as_str().unwrap())
        .collect()
}

#[test]
fn a_changed_time_of_a_series_in_an_unknown_zone_is_refused() {
    let f = form("2026-12-07T11:00:00-08:00", "2026-12-07T11:30:00-08:00");
    let refused = |cur: &Value, f: &MeetingForm| {
        let r = update_event_request("M/1=", cur, f, "Pacific Standard Time");
        let e = r.expect_err("times worked out in a zone that isn't the series'");
        assert!(e.to_string().contains(REFUSED), "{e}");
    };
    refused(&master(), &f);
    // Its start's zone known, its repeat's not: the repeat's is the series'.
    let mut m = master();
    m["originalStartTimeZone"] = "Pacific Standard Time".into();
    refused(&m, &f);
    // Longer, or made all day: times too.
    refused(
        &master(),
        &form("2026-12-07T10:00:00-08:00", "2026-12-07T11:00:00-08:00"),
    );
    let mut day = form("2026-12-07T00:00:00-08:00", "2026-12-08T00:00:00-08:00");
    day.all_day = true;
    refused(&master(), &day);
}

#[test]
fn what_isnt_a_time_still_changes_in_an_unknown_zone() {
    let f = form("2026-12-07T10:00:00-08:00", "2026-12-07T10:30:00-08:00");
    let r = update_event_request("M/1=", &master(), &f, "Pacific Standard Time").unwrap();
    assert_eq!(fields(&r), ["Subject"]);
    // An all-day series: its days, whatever the offset they're written at.
    let mut m = master();
    m["isAllDay"] = true.into();
    m["start"]["dateTime"] = "2026-12-07T00:00:00.0000000".into();
    m["end"]["dateTime"] = "2026-12-08T00:00:00.0000000".into();
    let mut day = form("2026-12-07T00:00:00-08:00", "2026-12-08T00:00:00-08:00");
    day.all_day = true;
    let r = update_event_request("M/1=", &m, &day, "Pacific Standard Time").unwrap();
    assert_eq!(fields(&r), ["Subject"]);
    day.start = "2026-12-08T00:00:00-08:00".into();
    day.end = "2026-12-09T00:00:00-08:00".into();
    let e = update_event_request("M/1=", &m, &day, "Pacific Standard Time").unwrap_err();
    assert!(e.to_string().contains(REFUSED), "{e}");
}

/// British Columbia's own zone: a summer occurrence (UTC-7) of a series made
/// in winter 2027 (UTC-7 too) is the same time of day, and a new time lands
/// on the first date at UTC-7, not Pacific's UTC-8.
#[test]
fn a_british_columbia_series_keeps_its_hour_across_march() {
    let mut m = event("seriesMaster", "2027-01-04T17:00:00", "2027-01-04T17:30:00");
    m["originalStartTimeZone"] = "British Columbia Standard Time".into();
    let mut f = form("2027-07-05T10:00:00-07:00", "2027-07-05T10:30:00-07:00");
    let r = update_event_request("M/1=", &m, &f, "Pacific Standard Time").unwrap();
    assert_eq!(fields(&r), ["Subject"]);
    f.start = "2027-07-05T11:00:00-07:00".into();
    f.end = "2027-07-05T11:30:00-07:00".into();
    let r = update_event_request("M/1=", &m, &f, "Pacific Standard Time").unwrap();
    let start = &r["Body"]["ItemChange"]["Updates"][1]["Item"]["Start"];
    assert_eq!(start, "2027-01-04T11:00:00.000-07:00");
}

/// An occurrence after the zone's clocks changed, an hour off the first one
/// in UTC: compared with the occurrence the form opened, not with the first.
#[tokio::test]
async fn a_series_opened_from_a_summer_occurrence_in_an_unknown_zone() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in_with(ts::signed_in_web_config());
    let mut occurrence = event("occurrence", "2027-07-05T17:00:00", "2027-07-05T17:30:00");
    occurrence["seriesMasterId"] = "MASTER1".into();
    server.json("GET", &format!("{GRAPH}/me/events/OCC1?"), 200, occurrence);
    server.json("GET", &format!("{GRAPH}/me/events/MASTER1?"), 200, master());
    server.json(
        "POST",
        OWA,
        200,
        json!({"Body": {"ResponseMessages": {"Items": [{"ResponseCode": "NoError"}]}}}),
    );
    let mut f = form("2027-07-05T10:00:00-07:00", "2027-07-05T10:30:00-07:00");
    send_event_update(&client, "OCC1", &f).await.unwrap();
    let body = |r: &Request| -> Value {
        match r.header("x-owa-urlpostdata") {
            Some(d) => {
                serde_json::from_str(&crate::text::percent_decode_strict(d).unwrap()).unwrap()
            }
            None => r.json(),
        }
    };
    let sent = server.requests_to(OWA);
    assert_eq!(sent.len(), 1);
    assert_eq!(fields(&body(&sent[0])), ["Subject"]);
    // An hour later, the first one's own hour in UTC: a change, refused.
    f.start = "2027-07-05T11:00:00-07:00".into();
    f.end = "2027-07-05T11:30:00-07:00".into();
    let e = send_event_update(&client, "OCC1", &f).await.unwrap_err();
    assert!(e.to_string().contains(REFUSED), "{e}");
    assert_eq!(server.requests_to(OWA).len(), 1);
}

/// The middle tier's series in an unknown zone, 18:00 UTC in December.
fn mt_series(zone: &str) -> Value {
    json!({
        "objectId": "M1", "subject": "Weekly", "eventType": "RecurringMaster",
        "startTime": "2026-12-07T10:00:00-08:00", "endTime": "2026-12-07T10:30:00-08:00",
        "eventTimeZone": zone, "utcOffset": -480, "isAllDayEvent": false,
        "location": "", "attendees": []
    })
}

fn assert_own_times(sent: &Value, zone: &str) {
    let sent = &sent["updatedCalendarEvent"];
    assert_eq!(sent["subject"], "Weekly 2");
    let own = mt_series(zone);
    for k in ["eventTimeZone", "startTime", "endTime", "utcOffset"] {
        assert_eq!(sent[k], own[k], "{k}");
    }
}

#[tokio::test]
async fn a_personal_series_in_an_unknown_zone_keeps_its_times() {
    let server = MockServer::start();
    let mut config = ts::signed_in_config();
    config.set_identity(crate::identity::AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: "8:live:.cid.abc123".into(),
        object_id: "00000000-0000-0000-0000-000000abc123".into(),
        tenant_id: None,
        display_name: Some("Pat Personal".into()),
        upn: Some("pat@outlook.test".into()),
    });
    let client = server.sign_in_with(config);
    let events = format!("{MT}/v2.0/me/calendars/events/");
    let mut occurrence = mt_series(UNKNOWN);
    occurrence["seriesMasterId"] = "M1".into();
    occurrence["startTime"] = "2027-07-05T10:00:00-07:00".into();
    occurrence["endTime"] = "2027-07-05T10:30:00-07:00".into();
    server.json("GET", &format!("{events}O1"), 200, occurrence);
    server.json("GET", &format!("{events}M1"), 200, mt_series(UNKNOWN));
    server.on("PUT", &events, |_| Reply::status(204));
    let puts = || -> Vec<Request> {
        let all = server.requests_to(&events);
        all.into_iter().filter(|r| r.method == "PUT").collect()
    };
    let mut f = form("2027-07-05T10:00:00-07:00", "2027-07-05T10:30:00-07:00");
    send_event_update(&client, "O1", &f).await.unwrap();
    assert_own_times(&puts()[0].json(), UNKNOWN);
    f.start = "2027-07-05T10:15:00-07:00".into();
    let e = send_event_update(&client, "O1", &f).await.unwrap_err();
    assert!(e.to_string().contains(REFUSED), "{e}");
    assert_eq!(puts().len(), 1);
}

#[tokio::test]
async fn a_channel_series_in_an_unknown_zone_keeps_its_times() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{GRAPH}/groups/0a1b-2c?"),
        200,
        json!({"mail": "team@x.test"}),
    );
    let events = format!("{MT}/v2.0/groups/smtp:team@x.test/calendars/events/");
    server.on("PUT", &events, |_| Reply::status(204));
    let me = Me {
        name: "Test User".into(),
        mail: "test.user@example.test".into(),
        mri: "8:orgid:1".into(),
    };
    // (The series by its own start; opened from a summer occurrence.)
    let series = |start: &str, end: &str| TeamEventRef {
        team_id: "0a1b-2c".into(),
        ical_uid: "ABCDEF01".into(),
        start_utc: "2026-12-07T18:00:00Z".into(),
        event_type: "seriesMaster".into(),
        opened_start: start.into(),
        opened_end: end.into(),
    };
    let summer = series(
        "2027-07-05T17:00:00.0000000Z",
        "2027-07-05T17:30:00.0000000Z",
    );
    let puts = || -> Vec<Request> {
        let all = server.requests_to(&events);
        all.into_iter().filter(|r| r.method == "PUT").collect()
    };
    // The series' zone unknown; then only the form's.
    for (n, (own, mailbox)) in [(UNKNOWN, "PacificSt"), ("PacificSt", "AtlantisSt")]
        .into_iter()
        .enumerate()
    {
        server.json("GET", &events, 200, mt_series(own));
        let mut f = form("2027-07-05T10:00:00-07:00", "2027-07-05T10:30:00-07:00");
        f.time_zone = mailbox.into();
        update_team_meeting(&client, &summer, &f, &me)
            .await
            .unwrap();
        assert_own_times(&puts()[n].json(), own);
        f.end = "2027-07-05T10:45:00-07:00".into();
        let e = update_team_meeting(&client, &summer, &f, &me)
            .await
            .unwrap_err();
        assert!(e.to_string().contains(REFUSED), "{e}");
        assert_eq!(puts().len(), n + 1);
    }
    // An all-day one of two days: by its days.
    let mut days = mt_series(UNKNOWN);
    days["isAllDayEvent"] = true.into();
    days["startTime"] = "2026-12-07T00:00:00+00:00".into();
    days["endTime"] = "2026-12-09T00:00:00+00:00".into();
    server.json("GET", &events, 200, days);
    let mut f = form("2027-07-05T00:00:00-07:00", "2027-07-07T00:00:00-07:00");
    f.all_day = true;
    let summer = series("2027-07-05T00:00:00", "2027-07-07T00:00:00");
    update_team_meeting(&client, &summer, &f, &me)
        .await
        .unwrap();
    let sent = puts()[2].json();
    assert_eq!(
        sent["updatedCalendarEvent"]["startTime"],
        "2026-12-07T00:00:00+00:00"
    );
    f.end = "2027-07-08T00:00:00-07:00".into();
    assert!(
        update_team_meeting(&client, &summer, &f, &me)
            .await
            .is_err()
    );
}

/// One meeting under a mailbox zone OST doesn't know: its moments, never the
/// form's local hour as an hour in the unknown zone.
#[test]
fn a_single_meeting_with_an_unknown_mailbox_zone_goes_at_its_moment() {
    let me = Me::default();
    let new_york = jiff::tz::TimeZone::get("America/New_York").unwrap();
    // The form made before the system moved from Pacific to Eastern.
    let mut f = form("2026-12-25T10:00:00-08:00", "2026-12-25T10:30:00-08:00");
    f.time_zone = "AtlantisSt".into();
    let zoned = in_event_zone(&f, &new_york).unwrap();
    assert_eq!(
        (zoned.time_zone.as_str(), zoned.start.as_str()),
        ("EasternSt", "2026-12-25T13:00:00-05:00")
    );
    // A repeating one can't be: refused.
    let mut weekly = f.clone();
    weekly.recurrence = Some(json!({"pattern": {"patternType": 1, "daily": {"interval": 1}}}));
    let e = in_event_zone(&weekly, &new_york).unwrap_err();
    assert!(e.to_string().contains("Outlook has no time zone"), "{e}");
    // An update's, which goes as the form has it: in UTC.
    let ev = mt_event_with(&f, &me, None, &new_york, true).unwrap();
    assert_eq!(ev["eventTimeZone"], "UTC");
    assert_eq!(ev["startTime"], "2026-12-25T18:00:00+00:00");
    assert_eq!(ev["utcOffset"], 0);
}
