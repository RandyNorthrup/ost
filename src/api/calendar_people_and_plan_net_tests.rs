// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The test harness's people checks (a team's members, a team event's
//! people, a team's group from its mailbox) and the recurring work plan
//! against the local test server ([`crate::test_support::MockServer`]):
//! what Graph and Outlook's GraphQL gateway are sent, what's refused before
//! anything is sent, and how their answers and refusals are read.

use super::*;
use crate::test_support::{self as ts, MockServer, Reply, Request};
use serde_json::{Value, json};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const GATEWAY: &str = "https://outlook.office.com/outlookgatewayb2/graphql";
const TEAM: &str = "11111111-2222-3333-4444-555555555555";
const ICAL: &str = "040000008200e00074c5b7101a82e00800000000";

/// A work account signed in through Teams web (Outlook's gateway works).
fn web(server: &MockServer) -> TeamsClient {
    server.mint_tokens();
    server.sign_in_with(ts::signed_in_web_config())
}

fn posts(server: &MockServer, prefix: &str) -> Vec<Request> {
    server
        .requests_to(prefix)
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect()
}

/// One recurring work day as [`recurring_work_plan`] reads it.
fn day(id: &str, day: &str) -> Value {
    json!({"id": id, "day": day, "firstDayOfWeek": "Monday", "type": "Unspecified",
        "start": "2026-12-14T09:00:00", "end": "2026-12-14T17:00:00",
        "timeZone": "Pacific Standard Time"})
}

#[tokio::test]
async fn a_team_id_an_icaluid_or_a_group_mailbox_that_isnt_one_is_refused_unsent() {
    let server = MockServer::start();
    let client = server.sign_in();
    for team in ["", "1111-zz", "11111111-2222/../me", "a b"] {
        let e = team_member_addresses(&client, team).await.unwrap_err();
        assert_eq!(e.to_string(), "Not a team id", "{team:?}");
        let e = group_event_people(&client, team, ICAL).await.unwrap_err();
        assert_eq!(e.to_string(), "Not a team id", "{team:?}");
    }
    for (n, uid) in ["", "0400xyz", "04000000 8200", "AAMk="]
        .into_iter()
        .enumerate()
    {
        let e = event_people_by_ical(&client, uid).await.unwrap_err();
        assert_eq!(e.to_string(), "Not an iCalUId", "id {n}");
    }
    for mail in [
        "team",
        "o'brien@example.test",
        "team @example.test",
        "team@example.test\n",
    ] {
        let e = group_id_of_mail(&client, mail).await.unwrap_err();
        assert_eq!(e.to_string(), "Not a group mailbox", "{mail:?}");
    }
    assert!(server.requests_to(GRAPH).is_empty());
}

#[tokio::test]
async fn a_team_events_people_are_found_by_its_icaluid_or_read_by_its_id() {
    let server = MockServer::start();
    let client = server.sign_in();
    // By iCalUId: every copy the team's calendar finds.
    server.json(
        "GET",
        &format!("{GRAPH}/groups/{TEAM}/events"),
        200,
        json!({"value": [{
            "organizer": {"emailAddress": {"address": "ost-test1@example.test"}},
            "attendees": [{"type": "required", "emailAddress": {"address": "ost-test2@example.test"}}],
        }]}),
    );
    let people = group_event_people(&client, TEAM, ICAL).await.unwrap();
    assert_eq!(
        people,
        json!([{
            "organizer": {"emailAddress": {"address": "ost-test1@example.test"}},
            "attendees": [{"type": "required", "emailAddress": {"address": "ost-test2@example.test"}}],
        }])
    );
    let asked = server.requests_to(&format!("{GRAPH}/groups/{TEAM}/events"));
    assert_eq!(
        asked[0].query("$filter"),
        Some(format!("iCalUId eq '{ICAL}'")),
        "{}",
        asked[0].url
    );
    // An iCalUId that finds nothing is an error, never "no one".
    server.json(
        "GET",
        &format!("{GRAPH}/groups/{TEAM}/events"),
        200,
        json!({"value": []}),
    );
    let e = group_event_people(&client, TEAM, ICAL).await.unwrap_err();
    assert_eq!(e.to_string(), "No event with that iCalUId");
    // By its id: that one event's organizer and attendees.
    server.json(
        "GET",
        &format!("{GRAPH}/groups/{TEAM}/events/AAMkTeamEvent"),
        200,
        json!({"organizer": {"emailAddress": {"address": "ost-test3@example.test"}},
            "attendees": [], "subject": "not asked for"}),
    );
    let people = group_event_people(&client, TEAM, "AAMkTeamEvent")
        .await
        .unwrap();
    assert_eq!(
        people,
        json!({"organizer": {"emailAddress": {"address": "ost-test3@example.test"}}, "attendees": []})
    );
    // An event id that isn't one isn't asked for.
    let before = server.requests_to(GRAPH).len();
    assert!(
        group_event_people(&client, TEAM, "../../me/messages")
            .await
            .is_err()
    );
    assert_eq!(server.requests_to(GRAPH).len(), before);
}

#[tokio::test]
async fn a_teams_group_is_found_by_its_mailbox() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{GRAPH}/groups"),
        200,
        json!({"value": [{"id": TEAM}]}),
    );
    assert_eq!(
        group_id_of_mail(&client, "ostlab@example.test")
            .await
            .unwrap(),
        TEAM
    );
    let asked = &server.requests_to(&format!("{GRAPH}/groups"))[0];
    assert_eq!(
        asked.query("$filter").as_deref(),
        Some("mail eq 'ostlab@example.test'"),
        "{}",
        asked.url
    );
    // No team with that mailbox: said, not an empty id.
    server.json("GET", &format!("{GRAPH}/groups"), 200, json!({"value": []}));
    let e = group_id_of_mail(&client, "gone@example.test")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "No team has that mailbox");
}

#[tokio::test]
async fn a_team_too_big_to_read_whole_is_refused_and_a_page_without_members_adds_none() {
    let server = MockServer::start();
    let client = server.sign_in();
    // Every page links to another: OST stops after its page limit, with
    // an error rather than a part of the team.
    let next = format!("{GRAPH}/groups/{TEAM}/members?$skiptoken=more");
    server.json(
        "GET",
        &format!("{GRAPH}/groups/{TEAM}/members"),
        200,
        json!({"value": [{"mail": "someone@example.test"}], "@odata.nextLink": next}),
    );
    let e = team_member_addresses(&client, TEAM).await.unwrap_err();
    assert_eq!(e.to_string(), "The team has more than 20 pages of members");
    assert_eq!(
        server
            .requests_to(&format!("{GRAPH}/groups/{TEAM}/members"))
            .len(),
        20
    );
    // A page without a member list adds no one; a link elsewhere is refused.
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", &format!("{GRAPH}/groups/{TEAM}/members"), |r| {
        if r.url.contains("skiptoken=p2") {
            Reply::json(200, json!({"value": [{"mail": "ann@example.test"}]}))
        } else {
            Reply::json(
                200,
                json!({"@odata.nextLink": format!("{GRAPH}/groups/{TEAM}/members?$skiptoken=p2")}),
            )
        }
    });
    assert_eq!(
        team_member_addresses(&client, TEAM).await.unwrap(),
        json!([{"address": "ann@example.test"}])
    );
    server.json(
        "GET",
        &format!("{GRAPH}/groups/{TEAM}/members"),
        200,
        json!({"value": [], "@odata.nextLink": "https://evil.example/steal"}),
    );
    let e = team_member_addresses(&client, TEAM).await.unwrap_err();
    assert_eq!(e.to_string(), "Not a Graph link");
}

#[tokio::test]
async fn the_recurring_work_plan_is_read_and_its_refusal_said() {
    let server = MockServer::start();
    let _client = web(&server);
    server.json(
        "POST",
        GATEWAY,
        200,
        json!([{"data": {"flexibleWorkingHours": {"segments": [{
            "id": "mon", "workLocationType": "Office",
            "start": {"dateTime": "2026-12-14T09:00:00", "timeZone": {"name": "Pacific Standard Time"}},
            "end": {"dateTime": "2026-12-14T17:00:00"},
            "recurrenceDetailsWH": {"recurrence": {"recurrencePattern": {"weeklyRecurrencePattern":
                {"interval": 1, "firstDayOfWeek": "Monday", "daysOfWeek": ["Monday"]}}}},
        }]}}}]),
    );
    let plan = recurring_work_plan("me@example.test").await.unwrap();
    assert_eq!(
        plan,
        json!([{"id": "mon", "day": "Monday", "firstDayOfWeek": "Monday", "type": "Office",
            "start": "2026-12-14T09:00:00", "end": "2026-12-14T17:00:00",
            "timeZone": "Pacific Standard Time"}])
    );
    let sent = posts(&server, GATEWAY)[0].json();
    assert_eq!(
        sent[0]["operationName"],
        "RecurringFlexibleWorkingHoursQuery"
    );
    assert_eq!(
        sent[0]["variables"]["input"]["mailboxId"],
        "me@example.test"
    );
    // The gateway's error: said, not an empty plan.
    server.json(
        "POST",
        GATEWAY,
        200,
        json!([{"errors": [{"message": "Mailbox not found"}]}]),
    );
    let e = recurring_work_plan("me@example.test").await.unwrap_err();
    assert_eq!(e.to_string(), "Work plan: Mailbox not found");
}

#[tokio::test]
async fn a_recurring_plan_saves_each_chosen_day_and_names_every_day_that_failed() {
    let server = MockServer::start();
    let _client = web(&server);
    server.on("POST", GATEWAY, |r| {
        let day = r.json()[0]["variables"]["input"]["updateDetails"]["segment"]["recurrenceDetailsWH"]
            ["recurrence"]["recurrencePattern"]["weeklyRecurrencePattern"]["daysOfWeek"][0]
            .clone();
        match day.as_str() {
            Some("Wednesday") => Reply::json(200, json!([{"errors": [{"message": "Segment not found"}]}])),
            Some("Thursday") => Reply::text(503, "busy"),
            _ => Reply::json(200, json!([{"data": {}}])),
        }
    });
    let recurring = json!([
        day("mon", "Monday"),
        day("tue", "Tuesday"),
        day("wed", "Wednesday"),
        day("thu", "Thursday"),
        day("fri", "Friday"),
        {"id": "nameless"},
    ]);
    // Friday isn't chosen; Tuesday's choice isn't a location.
    let kinds = json!({"Monday": "Office", "Tuesday": "Moon", "Wednesday": "Remote",
        "Thursday": "Office"});
    let e = set_recurring_plan("me@example.test", &recurring, &kinds)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.starts_with("Work plan: "), "{e}");
    let failed: Vec<&str> = e["Work plan: ".len()..].split("; ").collect();
    assert_eq!(failed.len(), 3, "{e}");
    assert_eq!(failed[0], "Tuesday: Not a work location: Moon");
    assert_eq!(failed[1], "Wednesday: Segment not found");
    assert!(
        failed[2].starts_with("Thursday: ") && failed[2].contains("503"),
        "{e}"
    );
    // Every chosen day with a location was tried, after the failures too,
    // each its own segment with its new location; Friday and the nameless
    // segment weren't sent.
    let sent: Vec<(String, String)> = posts(&server, GATEWAY)
        .iter()
        .map(|r| {
            let seg = &r.json()[0]["variables"]["input"]["updateDetails"]["segment"];
            (
                seg["id"].as_str().unwrap().to_string(),
                seg["workLocationType"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        sent,
        [
            ("mon".to_string(), "Office".to_string()),
            ("wed".to_string(), "Remote".to_string()),
            ("thu".to_string(), "Office".to_string()),
        ]
    );
    // All saved: no error.
    server.json("POST", GATEWAY, 200, json!([{"data": {}}]));
    set_recurring_plan(
        "me@example.test",
        &json!([day("mon", "Monday")]),
        &json!({"Monday": "Remote"}),
    )
    .await
    .unwrap();
    assert_eq!(posts(&server, GATEWAY).len(), 4);
}

#[tokio::test]
async fn no_collaborators_is_nobody_in_the_office_now_without_asking_for_presence() {
    let server = MockServer::start();
    let client = web(&server);
    server.json(
        "POST",
        GATEWAY,
        200,
        json!({"data": {"listCollaborators": {"collaborators": []}}}),
    );
    let now = office_colleagues_now(
        &client,
        "me@example.test",
        "2026-12-14T00:00:00",
        "Pacific Standard Time",
    )
    .await
    .unwrap();
    assert!(now.is_empty());
    // The collaborators asked once, and no presence (the sign-in's tokens
    // aside).
    let all = server.requests();
    let urls: Vec<&String> = all.iter().map(|r| &r.url).collect();
    assert_eq!(posts(&server, GATEWAY).len(), 1, "{urls:?}");
    assert!(!urls.iter().any(|u| u.contains("presence")), "{urls:?}");
}
