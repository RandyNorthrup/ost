// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Edit series on a later occurrence of a channel meeting whose series is
//! in a time zone OST doesn't know (TASK-1121, Codex on #1179), from what
//! the page sends to what the team's calendar gets: the update goes to the
//! series, by its own iCalUId and start, and whether the form's times were
//! changed is told by the occurrence it opened.

use super::calendar_logic::update_channel_meeting;
use serde_json::{Value, json};
use teams_cli::api::calendar::{Me, MeetingForm};
use teams_cli::test_support::{MockServer, Reply};

const TEAM: &str = "https://graph.microsoft.com/v1.0/groups/0a1b-2c";
const EVENTS: &str =
    "https://teams.microsoft.com/api/mt/amer/v2.0/groups/smtp:team@x.test/calendars/events/";

#[tokio::test]
async fn a_new_title_from_a_later_occurrence_keeps_the_series_times() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{TEAM}?"),
        200,
        json!({"mail": "team@x.test"}),
    );
    server.json(
        "GET",
        &format!("{TEAM}/events/MASTER1?"),
        200,
        json!({"iCalUId": "ABCDEF02", "start": {"dateTime": "2026-12-07T18:00:00.0000000", "timeZone": "UTC"}}),
    );
    // 10:00-10:30 at UTC-8, from December.
    let own = json!({
        "startTime": "2026-12-07T10:00:00-08:00", "endTime": "2026-12-07T10:30:00-08:00",
        "eventTimeZone": "Atlantis Standard Time", "utcOffset": -480
    });
    let mut series = json!({"objectId": "M1", "subject": "Weekly", "eventType": "RecurringMaster",
        "isAllDayEvent": false, "location": "", "attendees": []});
    for (k, v) in own.as_object().unwrap() {
        series[k] = v.clone();
    }
    server.json("GET", EVENTS, 200, series);
    server.on("PUT", EVENTS, |_| Reply::status(204));
    let me = Me {
        name: "Test User".into(),
        mail: "test.user@example.test".into(),
        mri: "8:orgid:1".into(),
    };
    let puts = || -> Vec<Value> {
        let all = server.requests_to(EVENTS);
        let puts = all.into_iter().filter(|r| r.method == "PUT");
        puts.map(|r| r.json()["updatedCalendarEvent"].clone())
            .collect()
    };
    // July's occurrence, at UTC-7; then one made 15 minutes longer.
    for (n, minutes) in [30, 45].into_iter().enumerate() {
        let args = json!({
            "icalUid": "ABCDEF01", "eventType": "occurrence", "seriesMasterId": "MASTER1", "calendar": "group:0a1b-2c",
            "startUtc": "2027-07-05T17:00:00.0000000Z", "endUtc": format!("2027-07-05T17:{minutes}:00.0000000Z")
        });
        let mut form = MeetingForm {
            subject: "Weekly 2".into(),
            start: "2027-07-05T10:00:00-07:00".into(),
            end: format!("2027-07-05T10:{minutes}:00-07:00"),
            scope: "series".into(),
            time_zone: "PacificSt".into(),
            ..Default::default()
        };
        update_channel_meeting(&client, &args, "0a1b-2c", &form, &me)
            .await
            .unwrap();
        let sent = puts();
        assert_eq!(sent.len(), n + 1);
        assert_eq!(sent[n]["subject"], "Weekly 2");
        for (k, v) in own.as_object().unwrap() {
            assert_eq!(&sent[n][k], v, "{k}");
        }
        // Times the form changed can't be put on the series' first date.
        form.start = "2027-07-05T09:45:00-07:00".into();
        let e = update_channel_meeting(&client, &args, "0a1b-2c", &form, &me)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("doesn't know this series"), "{e}");
        assert_eq!(puts().len(), n + 1);
    }
    // The series itself was read and written, by its own start.
    for r in server.requests_to(EVENTS) {
        assert!(r.url.to_lowercase().contains("abcdef02"), "{}", r.url);
    }
    let reads = server.requests_to(&format!("{EVENTS}iCalUId/"));
    let start = reads[0].query("eventStartDateTime").unwrap_or_default();
    assert!(start.starts_with("2026-12-07T18:00:00"), "{start}");
}
