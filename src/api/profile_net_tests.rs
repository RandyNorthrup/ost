// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The profile card's requests against the local test server: Graph's
//! user, manager, reports and schedule, and Loki's org chart and schedule.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const THEM: &str = "abcdef01-2345-6789-abcd-ef0123456789";
const GRAPH: &str = "https://graph.microsoft.com/v1.0";

/// Azure AD's answer to the Loki token mint (kept across tests, so the
/// tests only check that a bearer token went).
fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "test-loki", "token_type": "Bearer", "expires_in": 3600 }),
    );
}

fn bearer(req: &crate::test_support::Request) -> bool {
    req.header("authorization")
        .is_some_and(|a| a.starts_with("Bearer ") && a.len() > "Bearer ".len())
}

#[tokio::test]
async fn the_card_has_their_profile_manager_reports_and_both_schedules() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{GRAPH}/me?"),
        200,
        json!({ "mail": null, "userPrincipalName": "me@contoso.test" }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}?"),
        200,
        json!({ "id": THEM, "displayName": "Ada Lovelace", "mail": "ada@contoso.test", "jobTitle": "Engineer" }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}/manager"),
        200,
        json!({ "id": "99999999-0000-0000-0000-000000000001", "displayName": "Boss", "jobTitle": "Lead" }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}/directReports"),
        200,
        json!({ "value": [
            { "id": "99999999-0000-0000-0000-000000000002", "displayName": "Report One", "jobTitle": "Dev" },
            { "id": "99999999-0000-0000-0000-000000000003", "displayName": "Report Two" }
        ] }),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/me/calendar/getSchedule"),
        200,
        json!({ "value": [
            { "availabilityView": "0022", "workingHours": { "timeZone": { "name": "Pacific Standard Time" } }, "scheduleItems": [{ "status": "busy" }] },
            { "availabilityView": "0000", "workingHours": { "timeZone": { "name": "Eastern Standard Time" } } }
        ] }),
    );

    let card = profile_card(&client, THEM).await.unwrap();
    assert_eq!(card["displayName"], "Ada Lovelace");
    assert_eq!(card["manager"]["name"], "Boss");
    assert_eq!(card["manager"]["jobTitle"], "Lead");
    assert_eq!(
        card["manager"]["mri"],
        "8:orgid:99999999-0000-0000-0000-000000000001"
    );
    let reports = card["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[1]["name"], "Report Two");
    assert!(reports[1]["jobTitle"].is_null());
    assert_eq!(card["schedule"]["view"], "0022");
    assert_eq!(card["schedule"]["items"][0]["status"], "busy");
    assert_eq!(card["schedule"]["myTimeZone"], "Eastern Standard Time");
    assert!(crate::clock::parse_instant(card["schedule"]["start"].as_str().unwrap()).is_some());

    let user = server.requests_to(&format!("{GRAPH}/users/{THEM}?"));
    assert_eq!(user[0].header("authorization"), Some("Bearer test-graph"));
    assert_eq!(user[0].query("$select").as_deref(), Some(SELECT));
    let sched = server.requests_to(&format!("{GRAPH}/me/calendar/getSchedule"));
    assert_eq!(sched.len(), 1);
    let body = sched[0].json();
    // Theirs first, then yours (your UPN, since your mail is empty).
    assert_eq!(
        body["schedules"],
        json!(["ada@contoso.test", "me@contoso.test"])
    );
    assert_eq!(body["availabilityViewInterval"], 30);
    assert_eq!(body["startTime"]["timeZone"], "UTC");
}

#[tokio::test]
async fn parts_graph_wont_give_are_left_out() {
    let server = MockServer::start();
    let client = server.sign_in();
    // /me, the reports and the schedule fail; there is no manager (404).
    server.json("GET", &format!("{GRAPH}/me?"), 500, json!({}));
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}?"),
        200,
        json!({ "id": THEM, "displayName": "No Mail", "userPrincipalName": "nomail@contoso.test" }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}/manager"),
        404,
        json!({ "error": { "code": "Request_ResourceNotFound" } }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}/directReports"),
        403,
        json!({}),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/me/calendar/getSchedule"),
        429,
        json!({}),
    );

    let card = profile_card(&client, THEM).await.unwrap();
    assert_eq!(card["displayName"], "No Mail");
    assert!(card.get("manager").is_none());
    assert!(card.get("reports").is_none());
    assert!(card.get("schedule").is_none());
    // The schedule was still asked for, by their UPN alone.
    let sched = server.requests_to(&format!("{GRAPH}/me/calendar/getSchedule"));
    assert_eq!(sched[0].json()["schedules"], json!(["nomail@contoso.test"]));
}

#[tokio::test]
async fn an_empty_schedule_answer_and_no_address_skip_the_schedule() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{GRAPH}/me?"),
        200,
        json!({ "mail": "me@contoso.test" }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}?"),
        200,
        json!({ "id": THEM, "displayName": "Them", "mail": "them@contoso.test" }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}/manager"),
        404,
        json!({}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}/directReports"),
        200,
        json!({}),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/me/calendar/getSchedule"),
        200,
        json!({ "value": [] }),
    );
    let card = profile_card(&client, THEM).await.unwrap();
    assert_eq!(card["reports"], json!([]));
    assert!(card.get("schedule").is_none());

    // Someone with no address at all: no schedule request.
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}?"),
        200,
        json!({ "id": THEM, "displayName": "Room" }),
    );
    let before = server
        .requests_to(&format!("{GRAPH}/me/calendar/getSchedule"))
        .len();
    let card = profile_card(&client, THEM).await.unwrap();
    assert!(card.get("schedule").is_none());
    assert_eq!(
        server
            .requests_to(&format!("{GRAPH}/me/calendar/getSchedule"))
            .len(),
        before
    );
}

#[tokio::test]
async fn the_card_fails_when_their_profile_does_and_checks_the_id() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", &format!("{GRAPH}/me?"), 200, json!({}));
    server.json(
        "GET",
        &format!("{GRAPH}/users/{THEM}?"),
        404,
        json!({ "error": { "code": "Request_ResourceNotFound" } }),
    );
    server.json("GET", &format!("{GRAPH}/users/{THEM}/"), 404, json!({}));
    let err = profile_card(&client, THEM).await.unwrap_err();
    assert!(format!("{err:#}").contains("404"), "{err:#}");

    let before = server.requests().len();
    assert!(profile_card(&client, "../me").await.is_err());
    assert!(
        profile_card(&client, "not-a-guid-but-thirty-six-characters")
            .await
            .is_err()
    );
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn org_chart_falls_back_to_lokis_global_host() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        "https://nam.loki.delve.office.com/api/v2/graphql",
        503,
        json!({}),
    );
    server.json(
        "POST",
        "https://loki.delve.office.com/api/v2/graphql",
        200,
        json!({ "data": { "orgexplorer": { "personInFocusV2": {
            "aadObjectId": THEM, "fullName": "Ada", "isMe": false, "jobTitle": "Engineer",
            "presence": { "availability": "Available", "calendarData": { "isOutOfOffice": true } },
            "managerChainTopToBottom": { "nodes": [{ "aadObjectId": "b0", "fullName": "CEO", "transitiveReportsCount": 40 }] },
            "directs": { "edges": [{ "node": { "aadObjectId": "d1", "fullName": "Direct", "directReportsCount": 2 } }] },
            "workingWith": { "nodes": [{ "aadObjectId": "w1", "fullName": "Peer" }] }
        } } } }),
    );

    let org = org_chart(&client, THEM, "ada@contoso.test").await.unwrap();
    assert_eq!(org["focus"]["name"], "Ada");
    assert_eq!(org["focus"]["availability"], "Available");
    assert_eq!(org["focus"]["outOfOffice"], true);
    assert_eq!(org["managers"][0]["reports"], 40);
    assert_eq!(org["directs"][0]["directs"], 2);
    assert_eq!(org["directs"][0]["mri"], "8:orgid:d1");
    assert_eq!(org["worksWith"][0]["name"], "Peer");

    let regional = server.requests_to("https://nam.loki.delve.office.com/");
    assert_eq!(regional.len(), 1);
    let sent = server.requests_to("https://loki.delve.office.com/");
    assert_eq!(sent.len(), 1);
    let req = &sent[0];
    assert!(bearer(req));
    assert_eq!(
        req.query("operationName").as_deref(),
        Some("useOrgExplorerQueryRef_OrganizationQuery")
    );
    assert_eq!(req.header("x-clientfeature"), Some("LivePersonaCard"));
    assert_eq!(req.header("x-clientscenario"), Some("GetOrgExplorerV2"));
    assert_eq!(req.header("accept"), Some("application/json"));
    let body = req.json();
    assert_eq!(body["variables"]["personIds"]["aadObjectId"], THEM);
    assert_eq!(body["variables"]["personIds"]["smtp"], "ada@contoso.test");
    assert_eq!(body["variables"]["directsToLoad"], 20);
    assert_eq!(body["query"], ORG_QUERY);
}

#[tokio::test]
async fn org_chart_errors_name_the_last_status_and_an_empty_answer_fails() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json("POST", "https://nam.loki.delve.office.com/", 500, json!({}));
    server.json("POST", "https://loki.delve.office.com/", 429, json!({}));
    let err = org_chart(&client, THEM, "a@b").await.unwrap_err();
    assert!(format!("{err}").contains("429"), "{err}");

    // A success with no person in focus.
    server.json(
        "POST",
        "https://nam.loki.delve.office.com/",
        200,
        json!({ "data": { "orgexplorer": null } }),
    );
    let err = org_chart(&client, THEM, "a@b").await.unwrap_err();
    assert!(format!("{err:#}").contains("Org chart reply"), "{err:#}");

    let before = server.requests().len();
    assert!(org_chart(&client, "nope", "a@b").await.is_err());
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn loki_schedule_asks_as_teams_card_does() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json(
        "GET",
        "https://nam.loki.delve.office.com/api/v1/schedule",
        200,
        json!({ "nextAvailability": { "currentStatus": "Busy", "nextStatus": "Free", "utcDateTime": "2026-11-30T16:00:00" } }),
    );
    let v = loki_schedule(&client, THEM, "ada@contoso.test")
        .await
        .unwrap();
    assert_eq!(v["nextAvailability"]["currentStatus"], "Busy");
    let sent = server.requests_to("https://nam.loki.delve.office.com/");
    assert_eq!(sent.len(), 1);
    let req = &sent[0];
    assert!(bearer(req));
    let mri = format!("8:orgid:{THEM}");
    assert_eq!(req.query("teamsMri").as_deref(), Some(mri.as_str()));
    assert_eq!(req.query("smtp").as_deref(), Some("ada@contoso.test"));
    assert_eq!(req.query("personaType").as_deref(), Some("User"));
    let persona: serde_json::Value =
        serde_json::from_str(&req.query("hostAppPersonaId").unwrap()).unwrap();
    assert_eq!(persona, json!({ "userId": mri, "isSharedChannel": false }));
    assert_eq!(req.header("x-clientscenario"), Some("Schedule"));
    assert_eq!(req.header("x-hostappplatform"), Some("Desktop"));
    assert_eq!(req.header("x-clientarchitectureversion"), Some("v2"));
}

#[tokio::test]
async fn loki_schedule_tries_both_hosts_then_fails() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json("GET", "https://nam.loki.delve.office.com/", 502, json!({}));
    server.sequence(
        "GET",
        "https://loki.delve.office.com/",
        vec![Reply::status(403), Reply::json(200, json!({ "ok": true }))],
    );
    let err = loki_schedule(&client, THEM, "a@b").await.unwrap_err();
    assert!(format!("{err}").contains("403"), "{err}");
    // The global host answers on the next try.
    assert_eq!(
        loki_schedule(&client, THEM, "a@b").await.unwrap()["ok"],
        true
    );
    // A reply that isn't JSON.
    server.on("GET", "https://nam.loki.delve.office.com/", |_| {
        Reply::text(200, "<html>")
    });
    let err = loki_schedule(&client, THEM, "a@b").await.unwrap_err();
    assert!(format!("{err:#}").contains("Schedule reply"), "{err:#}");
    assert!(loki_schedule(&client, "x", "a@b").await.is_err());
}
