// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Meeting rooms' requests against the local test server.

use super::*;
use crate::test_support::{MINTED_TOKEN, MockServer, Reply};
use serde_json::json;

const FIND: &str = "https://outlook.office.com/SchedulingB2/api/v1.0/me/findmeetinglocations";
const PROFILES: &str = "https://teams.microsoft.com/api/mt/amer/beta/users/fetchShortProfile";

fn bearer() -> String {
    format!("Bearer {MINTED_TOKEN}")
}

fn location(email: &str, name: &str) -> serde_json::Value {
    json!({"MeetingLocation": {"LocationEmailAddress": email, "DisplayName": name, "Availability": "Free", "UniqueId": format!("id-{name}")}})
}

#[tokio::test]
async fn suggested_rooms_are_found_then_resolved_in_order() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        FIND,
        200,
        json!({"MeetingLocations": [location("b@x.com", "B"), location("a@x.com", "A"), location("c@x.com", "C")]}),
    );
    // The profiles come back in another order, one unresolved.
    server.json(
        "POST",
        PROFILES,
        200,
        json!({"value": [
            {"email": "A@x.com", "displayName": "Room A", "mri": "8:orgid:a"},
            {"email": "b@x.com", "displayName": "Room B", "mri": "8:orgid:b"},
            {"email": "unknown_email_address@invalid.teams.ms", "mri": "8:orgid:c"},
        ]}),
    );
    let got = rooms(&client, Some("  ")).await.unwrap();
    assert_eq!(
        got.iter().map(|r| r.mri.as_str()).collect::<Vec<_>>(),
        ["8:orgid:b", "8:orgid:a"]
    );
    let find = &server.requests_to(FIND)[0];
    assert_eq!(
        find.json(),
        json!({"MaxCandidates": 10, "ConferenceRoomsOnly": true})
    );
    assert_eq!(find.header("authorization"), Some(bearer().as_str()));
    assert!(find.header("client-request-id").is_some());
    let prof = &server.requests_to(PROFILES)[0];
    assert_eq!(prof.json(), json!(["b@x.com", "a@x.com", "c@x.com"]));
    assert_eq!(prof.query("isMailAddress").as_deref(), Some("true"));
    assert_eq!(
        prof.query("includeDisabledAccounts").as_deref(),
        Some("true")
    );
    assert_eq!(prof.header("authorization"), Some(bearer().as_str()));
}

#[tokio::test]
async fn a_search_without_rooms_asks_no_profiles() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json("POST", FIND, 200, json!({"MeetingLocations": []}));
    assert!(rooms(&client, Some("OST")).await.unwrap().is_empty());
    let sent = &server.requests_to(FIND)[0];
    assert_eq!(sent.json()["QueryConstraint"]["Query"], "OST");
    assert!(server.requests_to(PROFILES).is_empty());
}

#[tokio::test]
async fn room_errors() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.on("POST", FIND, |_| Reply::status(503));
    let e = rooms(&client, None).await.unwrap_err();
    assert!(format!("{e:#}").contains("Find meeting locations: HTTP 503"));
    server.on("POST", FIND, |_| Reply::text(200, "x"));
    let e = meeting_locations(&client, 10, None).await.unwrap_err();
    assert!(format!("{e:#}").contains("reply"));
    server.on("POST", PROFILES, |_| Reply::status(403));
    let e = resolve(&client, &["a@x.com".into()]).await.unwrap_err();
    assert!(format!("{e:#}").contains("Room profiles"));
}

#[tokio::test]
async fn rooms_for_an_events_slot() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        FIND,
        200,
        json!({"MeetingLocations": [location("r@x.com", "R"), {"MeetingLocation": {}}]}),
    );
    let got = meeting_locations_at(
        &client,
        "R",
        "2026-12-01 10:00:00",
        "2026-12-01 10:30:00",
        "Pacific Standard Time",
    )
    .await
    .unwrap();
    assert_eq!(
        got,
        [("r@x.com".into(), "R".into(), "Free".into(), "id-R".into())]
    );
    assert_eq!(
        server.requests_to(FIND)[0].json(),
        locations_at_body(
            "R",
            "2026-12-01 10:00:00",
            "2026-12-01 10:30:00",
            "Pacific Standard Time"
        )
    );
    assert_eq!(
        server.requests_to(FIND)[0].json()["TimeConstraint"]["Timeslots"][0]["Start"]["TimeZone"],
        "Pacific Standard Time"
    );
    server.on("POST", FIND, |_| Reply::status(400));
    let e = meeting_locations_at(&client, "R", "a", "b", "z")
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("HTTP 400"));
    server.on("POST", FIND, |_| Reply::text(200, "?"));
    assert!(
        meeting_locations_at(&client, "R", "a", "b", "z")
            .await
            .is_err()
    );
}

#[test]
fn short_beacons_are_not_rooms() {
    assert!(parse_beacon(BEACON_COMPANY, &[0x34, 0xF0, 0x00], -40).is_none());
    let mut d = beacon_data("42401e65-4053-40ec-a6bf-61be49524ff6", 7).unwrap();
    d.truncate(19);
    // No code after the GUID.
    assert_eq!(parse_beacon(BEACON_COMPANY, &d, -40).unwrap().code, None);
    d[0] = 0x35;
    assert!(parse_beacon(BEACON_COMPANY, &d, -40).is_none());
    assert!(beacon_data("42401e65-4053-40ec-a6bf-61be49524fzz", 1).is_none());
}
