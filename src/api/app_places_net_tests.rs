// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The quick-start dialog's meetings against the local test server
//! (src/test_support.rs): Graph's calendar view and Substrate's meeting
//! search, as Teams asks them.

use super::*;
use crate::test_support::{MockServer, Reply};

const VIEW: &str = "https://graph.microsoft.com/v1.0/me/calendarView";

fn event(subject: &str, end: &str, join: &str) -> Value {
    json!({
        "id": format!("ev-{subject}"),
        "subject": subject,
        "start": {"dateTime": "2000-01-01T09:00:00.0000000", "timeZone": "UTC"},
        "end": {"dateTime": end, "timeZone": "UTC"},
        "isOnlineMeeting": true,
        "onlineMeeting": {"joinUrl": join},
    })
}

fn private_join(t: &str) -> String {
    format!(
        "https://teams.microsoft.com/l/meetup-join/19%3ameeting_{t}%40thread.v2/0?context=%7b%7d"
    )
}

#[tokio::test]
async fn the_dialog_lists_the_weeks_teams_meetings_upcoming_first() {
    let server = MockServer::start();
    let client = server.sign_in();
    let channel_join = "https://teams.microsoft.com/l/meetup-join/19%3aplaces%40thread.tacv2/1700000000000?context=%7b%7d";
    server.json(
        "GET",
        VIEW,
        200,
        json!({"value": [
            event("Later", "2099-01-02T10:00:00.0000000", &private_join("a")),
            event("Channel sync", "2099-01-01T10:00:00.0000000", channel_join),
            event("Past", "2000-01-01T10:00:00.0000000", &private_join("c")),
            event("", "2099-01-01T11:00:00.0000000", &private_join("d")),
            event("Later again", "2099-01-03T10:00:00.0000000", &private_join("a")),
            json!({"subject": "Not Teams", "end": {"dateTime": "2099-01-01T10:00:00.0000000"}}),
        ]}),
    );
    let got = meetings(&client).await.unwrap();
    let titles: Vec<&str> = got.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(titles, ["Channel sync", "Later", "Past"]);
    assert_eq!(got[0].channel_id, "19:places@thread.tacv2");
    assert_eq!(got[0].message_id, "1700000000000");
    assert!(got[0].chat_id.is_empty());
    assert!(
        got[0].end.starts_with("2099-01-01T10:00:00"),
        "{}",
        got[0].end
    );
    assert_eq!(got[1].chat_id, "19:meeting_a@thread.v2");

    let sent = server.requests_to(VIEW);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("prefer"), Some("IdType=\"ImmutableId\""));
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-graph"));
    // The week Teams' calendar store holds: Sunday to Saturday midnight.
    let at = |k: &str| {
        sent[0]
            .query(k)
            .unwrap()
            .parse::<Timestamp>()
            .unwrap_or_else(|e| panic!("{k}: {e}"))
    };
    let (start, end) = (at("startDateTime"), at("endDateTime"));
    assert!(start <= Timestamp::now());
    let span = end.duration_since(start).as_secs();
    assert!(
        (6 * 86400 - 3600..=6 * 86400 + 3600).contains(&span),
        "{span}"
    );

    server.on("GET", VIEW, |_| Reply::text(500, "boom"));
    assert!(meetings(&client).await.is_err());
}

const SEARCH: &str = "https://substrate.office.com/search/api/v2/query";

#[tokio::test]
async fn the_meeting_search_asks_substrate_as_teams_does() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.mint_tokens();
    let result = |subject: &str, props: Value| json!({"Source": {"Subject": subject, "SkypeTeamsProperties": props.to_string()}});
    server.json(
        "POST",
        SEARCH,
        200,
        json!({"EntitySets": [{"ResultSets": [{"Results": [
            result("Private", json!({"cid": "19:meeting_p@thread.v2", "private": true})),
            result("Private again", json!({"cid": "19:meeting_p@thread.v2", "private": true})),
            result("Channel", json!({"cid": "19:chan@thread.tacv2", "private": false, "mid": 1700000000001_i64})),
            result("No post", json!({"cid": "19:chan@thread.tacv2", "mid": "0"})),
            result("No chat", json!({"private": true})),
            {"Source": {"Subject": "Outlook only"}},
        ]}]}]}),
    );
    let anchor = format!(
        "OID:{}@{}",
        crate::test_support::ME_OID,
        crate::test_support::TENANT
    );
    let hits = meeting_search("design", &anchor).await.unwrap();
    assert_eq!(
        hits,
        [
            MeetingHit {
                chat_id: "19:meeting_p@thread.v2".into(),
                title: "Private".into(),
                ..Default::default()
            },
            MeetingHit {
                channel_id: "19:chan@thread.tacv2".into(),
                message_id: "1700000000001".into(),
                title: "Channel".into(),
                ..Default::default()
            },
        ]
    );
    let sent = server.requests_to(SEARCH);
    assert_eq!(sent.len(), 1);
    let body = sent[0].json();
    assert_eq!(body["entityRequests"][0]["query"]["queryString"], "design");
    assert_eq!(body["entityRequests"][0]["size"], 25);
    assert_eq!(body["scenario"]["Name"], "powerbar");
    assert_eq!(sent[0].header("x-anchormailbox"), Some(anchor.as_str()));
    assert_eq!(
        sent[0].header("x-client-flights"),
        Some(MEETING_SEARCH_FLIGHTS)
    );
    assert!(
        sent[0]
            .header("authorization")
            .unwrap()
            .starts_with("Bearer ")
    );

    // Without an anchor, none is sent; a failure is an error.
    server.on("POST", SEARCH, |_| Reply::text(503, "busy"));
    let e = meeting_search("x", "").await.unwrap_err();
    assert!(format!("{e:#}").contains("503"), "{e:#}");
    assert!(
        server.requests_to(SEARCH)[1]
            .header("x-anchormailbox")
            .is_none()
    );
}
