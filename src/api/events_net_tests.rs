// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Events app's requests against the local test server
//! (`crate::test_support`): addresses, headers and bodies sent, answers
//! read, and the service's refusals.

use super::*;
use crate::config::Config;
use crate::test_support::{ME_OID, MINTED_TOKEN, MockServer, Reply, TENANT, signed_in_config};

const R: &str = DEFAULT_REGIONAL;
const AMS: &str = "https://us-prod.asyncgw.teams.microsoft.com";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";

/// A signed-in thread whose tokens for the events service are minted by
/// the test server.
fn start() -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in_with(config());
    (server, client)
}

/// The test config with the media store's v2 gateway (promo pictures).
fn config() -> Config {
    let mut c = signed_in_config();
    let mut gtms = c.get_region_gtms().unwrap();
    gtms["amsV2"] = json!(format!("{AMS}/"));
    c.set_region_gtms(gtms);
    c
}

fn overview_row(id: &str, title: &str) -> Value {
    json!({
        "eventDetails": {
            "id": id, "title": title, "type": "Webinar", "state": "Published",
            "eventTime": {"startTime": "2026-12-10T17:00:00Z", "endTime": "2026-12-10T18:00:00Z"},
            "theme": {"promoImage": "0-ea-d8-abc", "primaryColor": "#5B5FC7"},
            "siteUrl": format!("https://events.teams.microsoft.com/event/{id}"),
            "access": {"isDiscoverable": true, "accessType": "Organization", "isRegistrationEnabled": true},
            "owner": {"displayName": "Owner"}
        },
        "roles": ["Organizer", "Presenter"],
        "eventSessions": [{"id": "s1",
            "speakers": [
                {"displayName": "Room 1", "userPurpose": "room"},
                {"displayName": "Ann", "identity": {"mri": "8:orgid:a", "tenantId": "t"}}
            ],
            "meetingContext": {"joinLink": "https://teams.microsoft.com/l/meetup-join/x", "threadId": "19:meeting_x@thread.v2",
                               "backroomThreadId": "19:b@thread.v2", "meetingUpdateLink": "https://api.scheduler.teams.microsoft.com/x"}}],
        "requesterPropertiesBySession": {"s1": {"registrationStatus": "Registered"}},
        "registrationInfo": {"termsOfUseUrl": "https://terms", "questions": [{"id": "q2", "order": 2}, {"id": "q1", "order": 1}]}
    })
}

fn page(rows: Vec<Value>, total: u64) -> Value {
    json!({ "results": rows, "totalCount": total })
}

fn assert_events_request(r: &crate::test_support::Request) {
    assert_eq!(
        r.header("authorization"),
        Some(format!("Bearer {MINTED_TOKEN}").as_str())
    );
    assert_eq!(r.header("content-type"), Some("application/json"));
    assert!(
        r.header("x-ms-correlation-id")
            .is_some_and(|c| c.len() == 36)
    );
}

#[test]
fn the_regional_service_is_read_from_the_region_without_its_beta() {
    let server = MockServer::start();
    let mut c = signed_in_config();
    let mut gtms = c.get_region_gtms().unwrap();
    gtms["virtualEventsService"] = json!("https://teams.microsoft.com/api/teamsevents/emea/beta/");
    c.set_region_gtms(gtms);
    let client = server.sign_in_with(c);
    assert_eq!(
        regional_endpoint(&client),
        "https://teams.microsoft.com/api/teamsevents/emea"
    );
    let client = server.sign_in();
    assert_eq!(regional_endpoint(&client), DEFAULT_REGIONAL);
}

#[tokio::test]
async fn discover_asks_for_now_upcoming_and_past_with_api_version_2() {
    let (server, client) = start();
    server.on("GET", &format!("{R}/eventOverviews"), |req| {
        let title = match req.query("sortBy").as_deref() {
            Some("EndTime") => "Past",
            _ if req.query("startTo").is_some() => "Now",
            _ => "Upcoming",
        };
        Reply::json(
            200,
            page(vec![overview_row(&format!("ev-{title}"), title)], 1),
        )
    });
    let v = discover(&client, &DiscoverFilter::default()).await.unwrap();
    assert_eq!(v["now"][0]["title"], "Now");
    assert_eq!(v["upcoming"][0]["title"], "Upcoming");
    assert_eq!(v["past"][0]["title"], "Past");
    assert!(v.get("filtered").is_none());
    let card = &v["upcoming"][0];
    assert_eq!(card["id"], "ev-Upcoming");
    assert_eq!(
        card["promo_image"],
        format!("{AMS}/v1/objects/0-ea-d8-abc/views/imgpsh_fullsize?v=1")
    );
    assert_eq!(card["role"], "Organizer");
    assert_eq!(card["rooms"], json!(["Room 1"]));
    assert_eq!(card["by"], "Ann");
    assert_eq!(card["thread_id"], "19:meeting_x@thread.v2");
    assert_eq!(card["backroom_thread_id"], "19:b@thread.v2");
    assert_eq!(card["registration_status"], "Registered");
    assert_eq!(card["terms_url"], "https://terms");
    assert_eq!(card["questions"][0]["id"], "q1");
    assert_eq!(card["discoverable"], true);
    let sent = server.requests_to(&format!("{R}/eventOverviews"));
    assert_eq!(sent.len(), 3);
    for r in &sent {
        assert_events_request(r);
        assert_eq!(r.header("x-api-version"), Some("2.0"));
        assert_eq!(r.query("eventStatus").as_deref(), Some("Published"));
        assert_eq!(
            r.query("includeRequesterStatus").as_deref(),
            Some("AllInOrg")
        );
        assert_eq!(
            r.query("returnRequesterProperties").as_deref(),
            Some("true")
        );
    }
    let sizes: Vec<String> = sent.iter().map(|r| r.query("pageSize").unwrap()).collect();
    assert!(sizes.contains(&"21".to_string()) && sizes.contains(&"9".to_string()));
}

#[tokio::test]
async fn discovers_my_events_into_one_filtered_list() {
    let (server, client) = start();
    server.on("GET", &format!("{R}/eventOverviews"), |req| {
        let id = format!("ev-{}", req.query("sortBy").unwrap_or_default());
        Reply::json(200, page(vec![overview_row(&id, "Mine")], 1))
    });
    let filter = DiscoverFilter {
        my_events: true,
        ..Default::default()
    };
    let v = discover(&client, &filter).await.unwrap();
    assert_eq!(v["filtered"].as_array().unwrap().len(), 3);
    for r in server.requests_to(&format!("{R}/eventOverviews")) {
        assert_eq!(
            r.query("includeRequesterStatus").as_deref(),
            Some("Registered")
        );
        assert!(r.url.contains("includeRequesterStatus=Invited"));
    }
}

#[tokio::test]
async fn a_chosen_range_asks_once_without_the_api_version() {
    let (server, client) = start();
    server.json(
        "GET",
        &format!("{R}/eventOverviews"),
        200,
        page(vec![overview_row("ev-1", "In range")], 1),
    );
    let filter = DiscoverFilter {
        my_events: false,
        from: "2026-12-01T00:00:00Z".into(),
        to: "2026-12-31T00:00:00Z".into(),
    };
    let v = discover(&client, &filter).await.unwrap();
    assert_eq!(v["filtered"][0]["title"], "In range");
    assert!(v.get("now").is_none());
    let sent = server.requests_to(&format!("{R}/eventOverviews"));
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("x-api-version"), None);
    assert_eq!(sent[0].query("pageSize").as_deref(), Some("100"));
    assert_eq!(
        sent[0].query("startFrom").as_deref(),
        Some("2026-12-01T00:00:00Z")
    );
    assert_eq!(
        sent[0].query("startTo").as_deref(),
        Some("2026-12-31T00:00:00Z")
    );
}

#[tokio::test]
async fn discover_fails_with_the_services_message() {
    let (server, client) = start();
    server.json(
        "GET",
        &format!("{R}/eventOverviews"),
        403,
        json!({"ErrorMessage": "Not allowed"}),
    );
    let e = discover(&client, &DiscoverFilter::default())
        .await
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "The events service answered 403 Forbidden: Not allowed"
    );
    server.json(
        "GET",
        &format!("{R}/eventOverviews"),
        500,
        json!({"message": "Broken"}),
    );
    let e = discover(&client, &DiscoverFilter::default())
        .await
        .unwrap_err();
    assert!(e.to_string().ends_with(": Broken"), "{e}");
    server.on("GET", &format!("{R}/eventOverviews"), |_| {
        Reply::text(429, "slow down").header("retry-after", "0")
    });
    let e = discover(&client, &DiscoverFilter::default())
        .await
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "The events service answered 429 Too Many Requests"
    );
}

#[tokio::test]
async fn manage_reads_the_counts_and_the_three_lists() {
    let (server, client) = start();
    server.on("GET", &format!("{R}/eventOverviews"), |req| {
        let kind = req.query("manageFilterType").unwrap();
        if req.query("pageSize").as_deref() == Some("1") {
            return Reply::json(200, page(vec![], if kind == "Draft" { 2 } else { 5 }));
        }
        Reply::json(
            200,
            page(vec![overview_row(&format!("ev-{kind}"), &kind)], 9),
        )
    });
    let v = manage(&client).await.unwrap();
    assert_eq!(v["publishedCount"]["total"], 5);
    assert_eq!(v["draftCount"]["total"], 2);
    assert_eq!(v["drafts"]["items"][0]["title"], "Draft");
    assert_eq!(v["published"]["items"][0]["title"], "Published");
    assert_eq!(v["past"]["items"][0]["title"], "Past");
    assert_eq!(v["past"]["total"], 9);
    let sent = server.requests_to(&format!("{R}/eventOverviews"));
    assert_eq!(sent.len(), 5);
    assert!(sent.iter().all(|r| r.header("x-api-version").is_none()));
    assert!(
        sent.iter()
            .filter(|r| r.query("pageSize").as_deref() == Some("4"))
            .all(|r| r.query("eventTypes").as_deref() == Some("Townhall,Webinar"))
    );
    // One list failing fails Manage.
    server.on(
        "GET",
        &format!("{R}/eventOverviews?manageFilterType=Past"),
        |_| Reply::status(503),
    );
    assert!(manage(&client).await.is_err());
}

#[tokio::test]
async fn feature_details_are_yours() {
    let (server, client) = start();
    let url = format!("{R}/users/{ME_OID}/eventFeatureDetails");
    server.json("GET", &url, 200, json!({"maxCapacity": 1000}));
    let v = feature_details(&client).await.unwrap();
    assert_eq!(v["maxCapacity"], 1000);
    assert_eq!(server.requests_to(&url).len(), 1);
    // A 204 is an empty answer.
    server.on("GET", &url, |_| Reply::status(204));
    assert_eq!(feature_details(&client).await.unwrap(), json!({}));
}

fn new_event() -> NewEvent {
    NewEvent {
        event_type: "Webinar".into(),
        title: "Launch".into(),
        description: "<p>Hi</p>".into(),
        start: "2026-12-10T17:00:00Z".into(),
        end: "2026-12-10T18:00:00Z".into(),
        access: "Public".into(),
        registration: true,
        time_zone: "PacificSt".into(),
        promo_image: "0-ea-d1-keep".into(),
        presenters: vec![Person {
            name: "Ann".into(),
            email: "ann@example.test".into(),
            ..Default::default()
        }],
        rooms: vec![
            Person {
                name: "Room 1".into(),
                email: "room1@example.test".into(),
                user_type: "Room".into(),
                ..Default::default()
            },
            Person {
                name: "Room 2".into(),
                email: "room2@example.test".into(),
                user_type: "Room".into(),
                room_role: "AttendeeViewing".into(),
                ..Default::default()
            },
        ],
        session_id: "s1".into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_draft_is_posted_and_read_back_as_a_card() {
    let (server, client) = start();
    server.json(
        "POST",
        &format!("{R}/events"),
        201,
        json!({"id": "ev-9", "state": "Draft", "title": "Launch", "type": "Webinar",
               "theme": {"promoImage": "0-ea-d1-keep"}}),
    );
    let v = create_draft(&client, &new_event()).await.unwrap();
    assert_eq!(v["id"], "ev-9");
    assert_eq!(v["state"], "Draft");
    assert_eq!(v["card"]["role"], "Organizer");
    assert_eq!(v["card"]["title"], "Launch");
    let sent = server.requests_to(&format!("{R}/events"));
    assert_eq!(sent.len(), 1);
    assert_events_request(&sent[0]);
    let b = sent[0].json();
    assert_eq!(b["title"], "Launch");
    assert_eq!(b["owner"]["identity"]["objectId"], ME_OID);
    assert_eq!(b["owner"]["identity"]["tenantId"], TENANT);
    assert_eq!(b["owner"]["email"], "test.user@example.test");
    assert_eq!(b["theme"]["promoImage"], "0-ea-d1-keep");
    assert_eq!(b["eventTime"]["timeZoneDetails"]["timeZone"], "PacificSt");
    assert_eq!(b["eventTime"]["timeZoneDetails"]["utcOffset"], -480);
    assert_eq!(b["eventTime"]["startTime"], "2026-12-10T17:00:00.000Z");
    assert_eq!(b["access"]["accessType"], "Public");
    // The presenting room goes with the presenters, the viewing one with
    // the attendees.
    assert_eq!(b["presenters"].as_array().unwrap().len(), 2);
    assert_eq!(b["presenters"][1]["userPurpose"], "room");
    assert_eq!(b["attendees"][0]["displayName"], "Room 2");

    // Without a promo picture one of the defaults goes; without a name
    // nothing is sent.
    let mut e = new_event();
    e.promo_image.clear();
    e.time_zone.clear();
    create_draft(&client, &e).await.unwrap();
    let b = server
        .requests_to(&format!("{R}/events"))
        .pop()
        .unwrap()
        .json();
    assert!(!b["theme"]["promoImage"].as_str().unwrap().is_empty());
    assert!(b["eventTime"]["timeZoneDetails"]["timeZone"].is_string());
    e.title = "  ".into();
    assert!(create_draft(&client, &e).await.is_err());
    assert_eq!(server.requests_to(&format!("{R}/events")).len(), 2);
}

#[tokio::test]
async fn an_overview_is_one_card_with_its_details() {
    let (server, client) = start();
    let row = overview_row("ev-1", "Launch");
    server.json(
        "GET",
        &format!("{R}/events/ev-1/overview"),
        200,
        json!({
            "event": {
                "description": "<p>Hi</p><script>x</script>",
                "access": {"accessType": "Private", "inviteOnly": true, "isRegistrationEnabled": false},
                "id": "ev-1", "title": "Launch"
            },
            "sessions": row["eventSessions"],
            "registration": row["registrationInfo"],
            "roles": ["Presenter"],
        }),
    );
    let v = overview(&client, "ev-1").await.unwrap();
    assert_eq!(v["card"]["id"], "ev-1");
    assert_eq!(v["card"]["role"], "Presenter");
    assert_eq!(v["card"]["terms_url"], "https://terms");
    assert_eq!(v["description"], "<p>Hi</p>");
    assert_eq!(v["access"], "Private");
    assert_eq!(v["inviteOnly"], true);
    assert_eq!(v["registration"], false);
    assert!(overview(&client, "../x").await.is_err());
    assert!(overview(&client, "").await.is_err());
    assert_eq!(
        server
            .requests()
            .iter()
            .filter(|r| r.url.contains("/events/"))
            .count(),
        1
    );
}

fn event_reply() -> Value {
    json!({
        "id": "ev-1", "title": "Launch", "description": "<b>x</b><script>y</script>", "type": "Townhall", "state": "Draft",
        "eventTime": {"startTime": "a", "endTime": "b", "timeZoneDetails": {"timeZone": "PacificSt"}},
        "access": {"accessType": "Organization", "inviteOnly": false, "isRegistrationEnabled": true, "isDiscoverable": true},
        "theme": {"promoImage": "0-ea-d8-abc"},
        "owner": {"displayName": "Owner", "email": "owner@example.test", "identity": {"objectId": "o1", "tenantId": "t"}},
        "team": [{"displayName": "Co", "email": "co@example.test"}],
        "presenters": [
            {"displayName": "Ann", "email": "ann@example.test", "userType": "ADUser"},
            {"displayName": "Room 1", "email": "r1@example.test", "userPurpose": "room"}
        ],
        "attendees": [
            {"displayName": "Bob", "email": "bob@example.test"},
            {"displayName": "Room 2", "email": "r2@example.test", "userPurpose": "room"},
            {"email": "dl@example.test", "isGroup": true}
        ],
        "communicationProperties": {"disableAttendeeEmails": true},
        "eventCapacityProperties": {"maxEventCapacity": 300}
    })
}

#[tokio::test]
async fn people_and_emails_lists_who_is_invited() {
    let (server, client) = start();
    server.json("GET", &format!("{R}/events/ev-1"), 200, event_reply());
    server.json(
        "GET",
        &format!("{R}/events/ev-1/attendees"),
        200,
        json!({"totalCount": 12}),
    );
    let v = people(&client, "ev-1").await.unwrap();
    assert_eq!(v["organizers"], json!(["Owner"]));
    assert_eq!(v["coOrganizers"], json!(["Co"]));
    assert_eq!(v["presenters"], json!(["Ann", "Room 1"]));
    assert_eq!(v["invited"], json!(["Bob", "Room 2", "dl@example.test"]));
    assert_eq!(v["registered"], 12);
    assert_eq!(v["disableAttendeeEmails"], true);
    assert_eq!(v["organizerList"][0]["objectId"], "o1");
    assert_eq!(v["organizerList"][1]["name"], "Co");
    assert_eq!(v["presenterList"][0]["name"], "Ann");
    assert_eq!(v["roomList"][0]["userType"], "Room");
    assert_eq!(v["attendeeList"][2]["group"], true);
    let a = server.requests_to(&format!("{R}/events/ev-1/attendees"));
    assert_eq!(a[0].query("count").as_deref(), Some("true"));
    assert!(a[0].query("status").unwrap().contains("Registered"));
    // The count failing leaves 0; the event failing fails.
    server.on("GET", &format!("{R}/events/ev-1/attendees"), |_| {
        Reply::status(500)
    });
    assert_eq!(people(&client, "ev-1").await.unwrap()["registered"], 0);
    server.on("GET", &format!("{R}/events/ev-1"), |_| Reply::status(404));
    assert!(people(&client, "ev-1").await.is_err());
}

#[tokio::test]
async fn registrations_ask_for_every_status() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1/attendees");
    server.json(
        "GET",
        &url,
        200,
        json!({"value": [{"email": "a@x"}], "count": 1}),
    );
    let v = registrations(&client, "ev-1").await.unwrap();
    assert_eq!(v["count"], 1);
    let r = &server.requests_to(&url)[0];
    assert_eq!(
        r.query("status").as_deref(),
        Some("Waitlisted,PendingApproval,Registered,Canceled")
    );
    assert_eq!(r.query("pageSize").as_deref(), Some("20"));
}

#[tokio::test]
async fn publishing_patches_the_state_and_gives_a_town_halls_embed_code() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1");
    server.json(
        "PATCH",
        &url,
        200,
        json!({"id": "ev-1", "state": "Published", "type": "Townhall", "isDiscoverable": true}),
    );
    let v = publish(&client, "ev-1").await.unwrap();
    assert_eq!(v["state"], "Published");
    assert_eq!(v["isDiscoverable"], true);
    assert_eq!(v["embedCode"], embed_code("ev-1"));
    let sent = server.requests_to(&url);
    assert_events_request(&sent[0]);
    assert_eq!(
        sent[0].json(),
        json!({"state": "Published", "meetingOptions": null})
    );
    server.json(
        "PATCH",
        &url,
        200,
        json!({"id": "ev-1", "state": "Published", "type": "Webinar"}),
    );
    let v = publish(&client, "ev-1").await.unwrap();
    assert_eq!(v["embedCode"], Value::Null);
    assert_eq!(v["isDiscoverable"], false);
}

/// "Show event in Events app" after publishing: as `access` in the answer
/// says, else as its top does, off when neither says (TASK-1292).
#[tokio::test]
async fn publishing_says_whether_the_events_app_shows_the_event() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1");
    for (answer, shown) in [
        (json!({"access": {"isDiscoverable": true}}), true),
        (json!({"access": {"isDiscoverable": false}}), false),
        (json!({"isDiscoverable": true}), true),
        (json!({"isDiscoverable": false}), false),
        (
            json!({"access": {"isDiscoverable": true}, "isDiscoverable": false}),
            true,
        ),
        (
            json!({"access": {"isDiscoverable": false}, "isDiscoverable": true}),
            false,
        ),
        (
            json!({"access": {"accessType": "Organization"}, "isDiscoverable": true}),
            true,
        ),
        (json!({"access": {"accessType": "Organization"}}), false),
        (json!({}), false),
    ] {
        server.json("PATCH", &url, 200, answer.clone());
        let v = publish(&client, "ev-1").await.unwrap();
        assert_eq!(v["isDiscoverable"], shown, "{answer}");
    }
}

#[tokio::test]
async fn your_registration_is_null_when_there_is_none() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1/users/{ME_OID}/registration");
    server.json(
        "GET",
        &url,
        200,
        json!({"registrationId": "r1", "status": "Registered"}),
    );
    assert_eq!(
        my_registration(&client, "ev-1").await.unwrap()["registrationId"],
        "r1"
    );
    server.on("GET", &url, |_| Reply::status(404));
    assert_eq!(my_registration(&client, "ev-1").await.unwrap(), Value::Null);
    server.on("GET", &url, |_| Reply::status(500));
    assert!(my_registration(&client, "ev-1").await.is_err());
}

#[tokio::test]
async fn registering_and_unregistering() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1/attendee/register");
    server.json(
        "POST",
        &url,
        200,
        json!({"registrationId": "0a1b-2c", "status": "Registered"}),
    );
    let body = register_body("UTC", 0, "A", "B", "a@b.c", &[], Some(true));
    let v = register(&client, "ev-1", &body).await.unwrap();
    assert_eq!(v["status"], "Registered");
    assert_eq!(server.requests_to(&url)[0].json(), body);

    let cancel_url = format!("{R}/events/ev-1/attendees/0a1b-2c/cancel");
    server.on("POST", &cancel_url, |_| Reply::status(204));
    unregister(&client, "ev-1", "0a1b-2c").await.unwrap();
    let sent = server.requests_to(&cancel_url);
    assert_eq!(sent.len(), 1);
    assert!(sent[0].body.is_empty());
    assert!(unregister(&client, "ev-1", "not/hex").await.is_err());
    assert!(unregister(&client, "ev-1", "").await.is_err());
    assert_eq!(
        server
            .requests_to(&format!("{R}/events/ev-1/attendees/"))
            .len(),
        1
    );
}

#[tokio::test]
async fn discoverability_is_patched_with_the_events_etag() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1");
    server.json(
        "GET",
        &format!("{url}/overview"),
        200,
        json!({"event": {"eTag": "\"7\""}}),
    );
    server.json(
        "PATCH",
        &url,
        200,
        json!({"access": {"isDiscoverable": false}}),
    );
    assert!(!set_discoverable(&client, "ev-1", true).await.unwrap());
    let p = server
        .requests_to(&url)
        .into_iter()
        .find(|r| r.method == "PATCH")
        .unwrap();
    assert_eq!(p.header("if-match"), Some("\"7\""));
    assert_eq!(
        p.json(),
        json!({"access": {"isDiscoverable": true}, "meetingOptions": null})
    );
    assert_events_request(&p);
    // No eTag: no If-Match; an empty answer keeps what was asked.
    server.json("GET", &format!("{url}/overview"), 200, json!({"event": {}}));
    server.on("PATCH", &url, |_| Reply::status(204));
    assert!(set_discoverable(&client, "ev-1", true).await.unwrap());
    let p = server
        .requests_to(&url)
        .into_iter()
        .rfind(|r| r.method == "PATCH")
        .unwrap();
    assert_eq!(p.header("if-match"), None);
    server.json("PATCH", &url, 200, json!({"isDiscoverable": true}));
    assert!(set_discoverable(&client, "ev-1", false).await.unwrap());
    server.on("PATCH", &url, |_| Reply::status(412));
    let e = set_discoverable(&client, "ev-1", true).await.unwrap_err();
    assert!(e.to_string().contains("412"), "{e}");
}

#[tokio::test]
async fn cancelling_deletes_the_event() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1");
    server.on("DELETE", &url, |_| Reply::status(204));
    cancel(&client, "ev-1").await.unwrap();
    assert_eq!(server.requests_to(&url)[0].method, "DELETE");
    server.on("DELETE", &url, |_| Reply::status(409));
    assert!(cancel(&client, "ev-1").await.is_err());
    assert!(cancel(&client, "ev 1").await.is_err());
}

#[tokio::test]
async fn see_more_pages_a_section_with_its_token() {
    let (server, client) = start();
    server.json(
        "GET",
        &format!("{R}/eventOverviews"),
        200,
        json!({"results": [overview_row("ev-1", "One")], "totalCount": 30, "nextPageSkipToken": "tok2"}),
    );
    let v = see_more(&client, "Draft", "a b&c").await.unwrap();
    assert_eq!(v["items"][0]["title"], "One");
    assert_eq!(v["total"], 30);
    assert_eq!(v["next"], "tok2");
    let r = server.requests().pop().unwrap();
    assert_eq!(r.query("manageFilterType").as_deref(), Some("Draft"));
    assert_eq!(r.query("pageSize").as_deref(), Some("25"));
    assert_eq!(r.query("skipToken").as_deref(), Some("a b&c"));
    assert_eq!(r.header("x-api-version"), None);
    for (section, sort) in [
        ("upcoming", "StartTime"),
        ("past", "EndTime"),
        ("now", "StartTime"),
    ] {
        see_more(&client, section, "").await.unwrap();
        let r = server.requests().pop().unwrap();
        assert_eq!(r.query("pageSize").as_deref(), Some("25"), "{section}");
        assert_eq!(r.query("sortBy").as_deref(), Some(sort), "{section}");
        assert_eq!(r.query("skipToken"), None);
        assert_eq!(r.header("x-api-version"), Some("2.0"));
    }
    let n = server.requests().len();
    assert!(see_more(&client, "Other", "").await.is_err());
    assert_eq!(server.requests().len(), n);
}

#[tokio::test]
async fn the_edit_form_reads_the_event_and_its_session() {
    let (server, client) = start();
    server.json("GET", &format!("{R}/events/ev-1"), 200, event_reply());
    server.json(
        "GET",
        &format!("{R}/events/ev-1/sessions"),
        200,
        json!([{"id": "s1", "meetingOptions": {"allowMeetingChat": "Enabled"}}]),
    );
    let v = event_form(&client, "ev-1").await.unwrap();
    assert_eq!(v["title"], "Launch");
    assert_eq!(v["description"], "<b>x</b>");
    assert_eq!(v["timeZone"], "PacificSt");
    assert_eq!(v["discoverable"], true);
    assert_eq!(v["sessionId"], "s1");
    assert_eq!(v["meetingOptions"]["allowMeetingChat"], "Enabled");
    assert_eq!(v["capacity"], 300);
    assert_eq!(v["presenters"].as_array().unwrap().len(), 1);
    assert_eq!(v["rooms"][0]["name"], "Room 1");
    assert_eq!(v["rooms"][0]["roomRole"], "");
    assert_eq!(v["rooms"][1]["name"], "Room 2");
    assert_eq!(v["rooms"][1]["roomRole"], "AttendeeViewing");
    assert_eq!(v["attendees"].as_array().unwrap().len(), 2);
    assert_eq!(v["owner"]["name"], "Owner");
    // Sessions failing leave them out.
    server.on("GET", &format!("{R}/events/ev-1/sessions"), |_| {
        Reply::status(500)
    });
    let v = event_form(&client, "ev-1").await.unwrap();
    assert_eq!(v["sessionId"], Value::Null);
    assert_eq!(v["meetingOptions"], Value::Null);
}

#[tokio::test]
async fn edits_patch_the_event() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1");
    server.json("PATCH", &url, 200, json!({}));
    let e = new_event();
    update(&client, "ev-1", &e).await.unwrap();
    let b = server.requests_to(&url)[0].json();
    assert_eq!(b, update_body(&e));
    assert_eq!(b["presenters"][0]["sessionsProps"][0]["sessionId"], "s1");
    patch(
        &client,
        "ev-1",
        &json!({"communicationProperties": {"disableAttendeeEmails": true}}),
    )
    .await
    .unwrap();
    assert_eq!(
        server.requests_to(&url)[1].json()["communicationProperties"]["disableAttendeeEmails"],
        true
    );
    server.on("PATCH", &url, |_| Reply::status(400));
    assert!(update(&client, "ev-1", &e).await.is_err());
    assert!(patch(&client, "ev-1", &json!({})).await.is_err());
}

#[tokio::test]
async fn duplicating_posts_a_new_draft() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1/duplicate");
    server.json(
        "POST",
        &url,
        201,
        json!({"id": "ev-2", "state": "Draft", "title": "Copy"}),
    );
    let mut e = new_event();
    e.title = "Copy".into();
    let v = duplicate(&client, "ev-1", &e).await.unwrap();
    assert_eq!(v["id"], "ev-2");
    assert_eq!(v["card"]["title"], "Copy");
    let b = server.requests_to(&url)[0].json();
    assert_eq!(b["title"], "Copy");
    assert_eq!(b["theme"]["promoImage"], "0-ea-d1-keep");
    e.promo_image.clear();
    duplicate(&client, "ev-1", &e).await.unwrap();
    let b = server.requests_to(&url)[1].json();
    assert!(!b["theme"]["promoImage"].as_str().unwrap().is_empty());
    e.title.clear();
    assert!(duplicate(&client, "ev-1", &e).await.is_err());
    assert_eq!(server.requests_to(&url).len(), 2);
}

#[tokio::test]
async fn templates_are_saved_listed_edited_and_deleted() {
    let (server, client) = start();
    let save = format!("{R}/events/ev-1/saveAsTemplate");
    server.json("POST", &save, 201, json!({"id": "t1", "name": "Mine"}));
    let e = new_event();
    let v = save_as_template(&client, "ev-1", &e, "Mine", "About")
        .await
        .unwrap();
    assert_eq!(v, json!({"id": "t1", "name": "Mine"}));
    let b = server.requests_to(&save)[0].json();
    assert_eq!(b["eventTemplateName"], "Mine");
    assert_eq!(b["eventTemplateDescription"], "About");
    assert_eq!(b["state"], "Draft");
    assert!(
        save_as_template(&client, "ev-1", &e, " ", "")
            .await
            .is_err()
    );
    assert_eq!(server.requests_to(&save).len(), 1);

    let list = format!("{R}/eventTemplates");
    server.json(
        "GET",
        &list,
        200,
        json!({"value": [{"id": "t1", "name": "Mine", "description": "<p>About</p><script>x</script>", "eventTemplateData": {
            "title": "Launch", "description": "<p onclick=\"x\">Agenda</p>", "eventType": "Webinar", "theme": {"promoImage": "0-ea-d8-abc"},
            "access": {"accessType": "Public", "inviteOnly": false, "isRegistrationEnabled": true},
            "presenters": [{"displayName": "Ann"}, {"displayName": "Room", "userPurpose": "room"}],
            "attendees": [{"displayName": "Bob"}], "team": [], "meetingOptions": {"x": 1}
        }}]}),
    );
    let v = templates(&client).await.unwrap();
    assert_eq!(v[0]["id"], "t1");
    // Both descriptions are sanitized, like every other event description.
    assert_eq!(v[0]["description"], "<p>About</p>");
    assert_eq!(v[0]["data"]["description"], "<p>Agenda</p>");
    assert_eq!(
        v[0]["promo"],
        format!("{AMS}/v1/objects/0-ea-d8-abc/views/imgpsh_fullsize?v=1")
    );
    assert_eq!(v[0]["data"]["type"], "Webinar");
    assert_eq!(v[0]["data"]["rooms"][0]["name"], "Room");
    assert_eq!(v[0]["data"]["presenters"][0]["name"], "Ann");
    assert_eq!(v[0]["data"]["meetingOptions"]["x"], 1);
    // A bare list is read the same way.
    server.json("GET", &list, 200, json!([{"id": "t2"}]));
    assert_eq!(templates(&client).await.unwrap()[0]["id"], "t2");
    server.json("GET", &list, 200, json!({}));
    assert_eq!(templates(&client).await.unwrap(), json!([]));

    let id = "0b9d3b3c-6f7e-4a54-9a8c-1d2e3f4a5b6c";
    let one = format!("{R}/eventTemplates/{id}");
    server.on("DELETE", &one, |_| Reply::status(204));
    server.json("PATCH", &one, 200, json!({}));
    delete_template(&client, id).await.unwrap();
    update_template(&client, id, &e, "Renamed", "")
        .await
        .unwrap();
    let sent = server.requests_to(&one);
    assert_eq!(sent[0].method, "DELETE");
    assert_eq!(sent[1].json()["eventTemplateName"], "Renamed");
    assert!(sent[1].json().get("eventTemplateDescription").is_none());
    assert!(delete_template(&client, "t1").await.is_err());
    assert!(update_template(&client, "../x", &e, "n", "").await.is_err());
    assert_eq!(server.requests_to(&one).len(), 2);
}

#[tokio::test]
async fn all_options_read_the_events_meeting_template() {
    let (server, client) = start();
    let prefix = format!("{MT}//beta/meetingTemplates/details/");
    server.json("GET", &prefix, 200, json!({"options": [1]}));
    let v = template_options(&client, true).await.unwrap();
    assert_eq!(v["options"], json!([1]));
    template_options(&client, false).await.unwrap();
    let sent = server.requests_to(&prefix);
    assert!(sent[0].url.contains(TOWN_HALL_TEMPLATE));
    assert!(sent[1].url.contains(WEBINAR_TEMPLATE));
    assert_eq!(sent[0].query("isChannelMeeting").as_deref(), Some("false"));
    assert!(
        sent[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
    server.on("GET", &prefix, |_| Reply::status(403));
    assert!(template_options(&client, true).await.is_err());
}

#[tokio::test]
async fn the_pickers_search_people_as_teams_does() {
    let (server, client) = start();
    let url = format!("{MT}/beta/users/searchV2");
    server.json(
        "POST",
        &url,
        200,
        json!({"value": [
            {"objectId": "o1", "displayName": "Ann", "email": "ann@example.test", "userPrincipalName": "ann@example.test", "tenantId": "t1"},
            {"objectId": "o2", "displayName": "Guest", "mail": "g@other.test", "userType": "Guest", "id": "x@t2"},
            {"objectId": "o3", "displayName": "Group", "mail": "grp@example.test", "objectType": "Group"},
            {"displayName": "no id"}
        ]}),
    );
    let people = search_people(&client, "presenters", "an").await.unwrap();
    assert_eq!(people.len(), 3);
    assert_eq!(people[0].user_type, "ADUser");
    assert_eq!(people[0].tenant_id, "t1");
    assert_eq!(people[0].upn, "ann@example.test");
    assert_eq!(people[1].user_type, "Guest");
    assert_eq!(people[1].tenant_id, "t2");
    assert_eq!(people[1].upn, "g@other.test");
    assert_eq!(people[2].user_type, "Group");
    assert_eq!(people[2].tenant_id, TENANT);
    let r = &server.requests_to(&url)[0];
    assert_eq!(r.text(), "an");
    assert_eq!(r.header("content-type"), Some("text/plain"));
    assert_eq!(r.query("source").as_deref(), Some("oneEvents"));
    assert_eq!(r.query("enableGuest").as_deref(), Some("true"));
    search_people(&client, "team", "x").await.unwrap();
    let r = server.requests_to(&url).pop().unwrap();
    assert_eq!(r.query("enableGuest").as_deref(), Some("false"));
    search_people(&client, "attendees", "x").await.unwrap();
    let r = server.requests_to(&url).pop().unwrap();
    assert_eq!(r.query("includeDLs").as_deref(), Some("true"));
    server.on("POST", &url, |_| Reply::status(500));
    assert!(search_people(&client, "team", "x").await.is_err());
}

#[tokio::test]
async fn add_a_room_finds_rooms_for_the_slot_and_resolves_them() {
    let (server, client) = start();
    server.json(
        "POST",
        "https://outlook.office.com/SchedulingB2/api/v1.0/me/findmeetinglocations",
        200,
        json!({"MeetingLocations": [
            {"MeetingLocation": {"LocationEmailAddress": "r1@example.test", "DisplayName": "Room 1", "Availability": "Free", "UniqueId": "u1"}},
            {"MeetingLocation": {"LocationEmailAddress": "r2@example.test", "DisplayName": "Room 2", "Availability": "Busy", "UniqueId": ""}},
            {"MeetingLocation": {"LocationEmailAddress": "r3@example.test", "DisplayName": "Room 3", "Availability": "Busy", "UniqueId": "u3"}}
        ]}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({"value": [{"email": "R1@example.test", "mri": "8:orgid:m1", "displayName": "Room 1"}]}),
    );
    let v = search_rooms(
        &client,
        "room",
        "2026-12-10 09:00:00",
        "2026-12-10 10:00:00",
        "Pacific Standard Time",
    )
    .await
    .unwrap();
    let a = v.as_array().unwrap();
    // Room 2 has neither an id nor a Teams account.
    assert_eq!(a.len(), 2);
    assert_eq!(a[0]["mri"], "8:orgid:m1");
    assert_eq!(a[0]["objectId"], "m1");
    assert_eq!(a[0]["availability"], "Free");
    assert_eq!(a[0]["tenantId"], TENANT);
    assert_eq!(a[1]["name"], "Room 3");
    assert_eq!(a[1]["mri"], crate::identity::work_user_mri("u3"));
    let r = &server.requests_to(&format!("{MT}/beta/users/fetchShortProfile"))[0];
    assert_eq!(
        r.json(),
        json!(["r1@example.test", "r2@example.test", "r3@example.test"])
    );
}

#[tokio::test]
async fn join_details_decode_the_invitation() {
    let (server, _client) = start();
    let link = "https://api.scheduler.teams.microsoft.com/teams/t/o/19_meeting_abc@thread.v2/0";
    server.json(
        "GET",
        "https://api.scheduler.teams.microsoft.com/",
        200,
        json!({"views": {"html": "data:text/html,%3Cp%3EJoin+now%3C%2Fp%3E"}}),
    );
    assert_eq!(join_details(link).await.unwrap(), "<p>Join now</p>");
    let r = server.requests().pop().unwrap();
    assert_eq!(r.path(), "/teams/t/o/19:meeting_abc@thread.v2/0");
    assert_eq!(
        r.header("authorization"),
        Some(format!("Bearer {MINTED_TOKEN}").as_str())
    );
    server.json(
        "GET",
        "https://api.scheduler.teams.microsoft.com/",
        200,
        json!({}),
    );
    assert!(join_details(link).await.is_err());
    server.on("GET", "https://api.scheduler.teams.microsoft.com/", |_| {
        Reply::status(404)
    });
    assert!(join_details(link).await.is_err());
    assert!(join_details("https://evil.example/x").await.is_err());
}

#[test]
fn connect_apps_lists_teams_integrations() {
    let v = integrations();
    let a = v.as_array().unwrap();
    assert!(!a.is_empty());
    assert!(a.iter().all(|i| {
        i["link"]
            .as_str()
            .is_some_and(|l| l.starts_with("https://"))
    }));
}

#[tokio::test]
async fn pinning_events_posts_every_pinned_app() {
    let (server, client) = start();
    let ent = format!("{MT}/beta/users/apps/aggregatedEntitlements");
    server.json(
        "POST",
        &ent,
        200,
        json!({"value": {"userEntitlements": {"apps": [
            {"id": "other", "isAppBarPinned": true, "appBarOrder": 3.0},
            {"id": "unpinned", "isAppBarPinned": false}
        ]}}}),
    );
    assert!(!is_pinned(&client).await.unwrap());
    assert_eq!(server.requests_to(&ent)[0].json(), json!([]));
    assert_eq!(
        server.requests_to(&ent)[0].query("appbarview").as_deref(),
        Some("userpinned")
    );
    let pin = format!("{MT}/beta/users/apps/pinned");
    server.json("POST", &pin, 200, json!({}));
    set_pinned(&client, true).await.unwrap();
    assert_eq!(
        server.requests_to(&pin)[0].json(),
        json!({"appBarPinnedApps": [{"appId": APP_ID, "appBarOrder": 4}, {"appId": "other", "appBarOrder": 3}]})
    );
    server.json(
        "POST",
        &ent,
        200,
        json!({"value": {"userEntitlements": {"apps": [{"id": APP_ID.to_uppercase(), "isAppBarPinned": true, "appBarOrder": 1.0}]}}}),
    );
    assert!(is_pinned(&client).await.unwrap());
    set_pinned(&client, false).await.unwrap();
    assert_eq!(
        server.requests_to(&pin)[1].json(),
        json!({"appBarPinnedApps": []})
    );
    server.on("POST", &pin, |_| Reply::status(500));
    assert!(set_pinned(&client, true).await.is_err());
}

#[tokio::test]
async fn email_templates_are_read_sanitized_and_saved() {
    let (server, client) = start();
    let list = format!("{R}/events/ev-1/emailtemplates");
    server.json(
        "GET",
        &list,
        200,
        json!([{"templateId": "Invite_1", "body": "<p>Hi</p><script>x</script>"}]),
    );
    let v = email_templates(&client, "ev-1").await.unwrap();
    assert_eq!(v[0]["body"], "<p>Hi</p>");
    server.json(
        "GET",
        &format!("{list}/Invite_1"),
        200,
        json!({"templateId": "Invite_1", "footer": "<p onclick=\"x\">f</p>"}),
    );
    let v = email_template(&client, "ev-1", "Invite_1").await.unwrap();
    assert_eq!(v["footer"], "<p>f</p>");
    assert!(email_template(&client, "ev-1", "a/b").await.is_err());
    assert!(email_template(&client, "ev-1", "").await.is_err());

    server.json(
        "PATCH",
        &format!("{list}/Invite_1"),
        200,
        json!({"subject": "S"}),
    );
    let v = update_email_template(
        &client,
        "ev-1",
        "Invite_1",
        &json!({"subject": "S", "footer": "ignored", "templateId": "x"}),
    )
    .await
    .unwrap();
    assert_eq!(v["subject"], "S");
    let p = server
        .requests_to(&format!("{list}/Invite_1"))
        .into_iter()
        .find(|r| r.method == "PATCH")
        .unwrap();
    assert_eq!(p.json(), json!({"subject": "S"}));
    // A 200 without JSON is an empty answer.
    server.on("PATCH", &format!("{list}/Invite_1"), |_| {
        Reply::text(200, "ok")
    });
    assert_eq!(
        update_email_template(&client, "ev-1", "Invite_1", &json!({}))
            .await
            .unwrap(),
        json!({})
    );
}

#[tokio::test]
async fn branding_reads_the_theme_and_patches_it_with_if_match() {
    let (server, client) = start();
    server.json(
        "GET",
        &format!("{R}/events/ev-1"),
        200,
        json!({"etag": "W/\"3\"", "theme": {"primaryColor": "#123456", "promoImage": "p-1", "logoImage": "bad id!"},
               "communicationProperties": {"x": 1}}),
    );
    let v = theme(&client, "ev-1").await.unwrap();
    assert_eq!(v["eTag"], "W/\"3\"");
    assert_eq!(v["primaryColor"], "#123456");
    assert_eq!(
        v["promoUrl"],
        format!("{AMS}/v1/objects/p-1/views/imgpsh_fullsize?v=1")
    );
    assert_eq!(v["logoUrl"], "");
    assert_eq!(v["communicationProperties"]["x"], 1);
    server.json("GET", &format!("{R}/events/ev-1"), 200, json!({}));
    assert_eq!(theme(&client, "ev-1").await.unwrap()["eTag"], "*");

    let url = format!("{R}/events/ev-1/theme");
    server.json("PATCH", &url, 200, json!({"primaryColor": "#ABCDEF"}));
    let v = set_theme_color(&client, "ev-1", "W/\"3\"", "#ABCDEF")
        .await
        .unwrap();
    assert_eq!(v["primaryColor"], "#ABCDEF");
    let p = server.requests_to(&url).pop().unwrap();
    assert_eq!(p.header("if-match"), Some("W/\"3\""));
    assert_eq!(p.header("x-skypetoken"), None);
    assert_eq!(p.json(), json!({"primaryColor": "#ABCDEF"}));
    set_theme_color(&client, "ev-1", "", "#000000")
        .await
        .unwrap();
    assert_eq!(
        server.requests_to(&url).pop().unwrap().header("if-match"),
        Some("*")
    );
    for bad in ["123456", "#12345G", "#1234567"] {
        assert!(
            set_theme_color(&client, "ev-1", "", bad).await.is_err(),
            "{bad}"
        );
    }
    server.on("PATCH", &url, |_| Reply::status(412));
    let e = set_theme_color(&client, "ev-1", "x", "#000000")
        .await
        .unwrap_err();
    assert!(e.to_string().contains("412"));
}

#[tokio::test]
async fn theme_images_go_as_data_urls_with_the_skype_token() {
    let (server, client) = start();
    let promo = format!("{R}/events/ev-1/theme/promo");
    let logo = format!("{R}/events/ev-1/theme/logo");
    server.json("PATCH", &promo, 200, json!({"promoImage": "new"}));
    server.on("PATCH", &logo, |_| Reply::text(200, ""));
    let png = [0x89, b'P', b'N', b'G', 1, 2];
    let v = set_theme_image(&client, "ev-1", "e", "promo", "old", &png)
        .await
        .unwrap();
    assert_eq!(v["promoImage"], "new");
    let p = server.requests_to(&promo).pop().unwrap();
    assert_eq!(p.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(p.header("if-match"), Some("e"));
    let b = p.json();
    assert_eq!(b["imageId"], "old");
    assert!(
        b["image"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,iVBORwEC")
    );
    let jpg = [0xFF, 0xD8, 0xFF, 0];
    assert_eq!(
        set_theme_image(&client, "ev-1", "e", "logo", "", &jpg)
            .await
            .unwrap(),
        json!({})
    );
    let b = server.requests_to(&logo).pop().unwrap().json();
    assert_eq!(b["imageId"], "null");
    assert!(
        b["image"]
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
    set_theme_image(&client, "ev-1", "e", "promo", "", &jpg)
        .await
        .unwrap();
    assert!(
        server
            .requests_to(&promo)
            .pop()
            .unwrap()
            .json()
            .get("imageId")
            .is_none()
    );
    let n = server.requests().len();
    assert!(
        set_theme_image(&client, "ev-1", "e", "banner", "", &png)
            .await
            .is_err()
    );
    assert!(
        set_theme_image(&client, "ev-1", "e", "promo", "", b"GIF89a")
            .await
            .is_err()
    );
    let big = vec![0xFF; MAX_THEME_IMAGE + 1];
    let e = set_theme_image(&client, "ev-1", "e", "promo", "", &big)
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Choose a file smaller than 5 MB.");
    assert_eq!(server.requests().len(), n);
}

#[tokio::test]
async fn town_hall_apps_check_the_chat_and_install_and_remove() {
    let (server, client) = start();
    assert!(townhall_apps(&client, "not a chat").await.is_err());
    if crate::api::ecs::setting("extensibility", "baseTownhallAppEntityAllowlist").is_none() {
        assert_eq!(
            townhall_apps(&client, "19:meeting_x@thread.v2")
                .await
                .unwrap(),
            json!({"apps": []})
        );
    }

    let app = "e7fb100c-8c81-4e3f-9c78-bb1407080cdc";
    let thread = "19:meeting_x@thread.v2";
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        200,
        json!({"value": [{"id": app, "name": "AI Producer"}]}),
    );
    let ent = format!("{MT}/beta/chats/19%3Ameeting_x%40thread.v2/apps/entitlements");
    server.json("POST", &ent, 200, json!({}));
    assert_eq!(
        townhall_app_install(&client, thread, app).await.unwrap(),
        json!({"added": app})
    );
    let r = server.requests_to(&ent).pop().unwrap();
    assert_eq!(r.json()["name"], "AI Producer");
    assert_eq!(r.header("x-client-ui-language"), Some("en-us"));
    assert!(townhall_app_install(&client, thread, "x").await.is_err());
    server.on("POST", &ent, |_| Reply::status(403));
    assert!(townhall_app_install(&client, thread, app).await.is_err());

    // Remove: the chat's tabs (none readable here), then the app.
    let del = format!("{ent}/{app}");
    server.on("DELETE", &del, |_| Reply::status(204));
    assert_eq!(
        townhall_app_remove(&client, thread, app).await.unwrap(),
        json!({"removed": app})
    );
    assert_eq!(server.requests_to(&del).len(), 1);
    assert!(townhall_app_remove(&client, "x", app).await.is_err());
    server.on("DELETE", &del, |_| Reply::status(500));
    assert!(townhall_app_remove(&client, thread, app).await.is_err());
}

#[tokio::test]
async fn sessions_and_their_recordings() {
    let (server, client) = start();
    let url = format!("{R}/events/ev-1/sessions");
    server.json("GET", &url, 200, json!({"value": [{"id": "s1"}]}));
    assert_eq!(
        sessions(&client, "ev-1").await.unwrap(),
        json!([{"id": "s1"}])
    );
    server.json("GET", &url, 200, json!([{"id": "s2"}]));
    assert_eq!(
        sessions(&client, "ev-1").await.unwrap(),
        json!([{"id": "s2"}])
    );
    server.json("GET", &url, 200, json!({"other": 1}));
    assert_eq!(sessions(&client, "ev-1").await.unwrap(), json!([]));

    let recs = format!("{url}/s1/recordings");
    server.json("POST", &recs, 201, json!({"id": "r1"}));
    let body = json!({"name": "rec.mp4"});
    let v = add_session_recording(&client, "ev-1", "s1", &body)
        .await
        .unwrap();
    assert_eq!(v["id"], "r1");
    let r = server.requests_to(&recs).pop().unwrap();
    assert_events_request(&r);
    assert_eq!(r.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(r.json(), body);
    server.json(
        "POST",
        &recs,
        409,
        json!({"ErrorCode": "RecordingAlreadyExists", "ErrorMessage": "exists"}),
    );
    let e = add_session_recording(&client, "ev-1", "s1", &body)
        .await
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "The events service answered 409 Conflict: RecordingAlreadyExists"
    );
    server.json("POST", &recs, 400, json!({"code": 17}));
    let e = add_session_recording(&client, "ev-1", "s1", &body)
        .await
        .unwrap_err();
    assert!(e.to_string().ends_with(": 17"), "{e}");
    server.on("POST", &recs, |_| Reply::status(500));
    let e = add_session_recording(&client, "ev-1", "s1", &body)
        .await
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "The events service answered 500 Internal Server Error"
    );
    server.on("POST", &recs, |_| Reply::text(201, "created"));
    assert_eq!(
        add_session_recording(&client, "ev-1", "s1", &body)
            .await
            .unwrap(),
        json!({})
    );
    assert!(
        add_session_recording(&client, "ev-1", "s/1", &body)
            .await
            .is_err()
    );

    let one = format!("{recs}/r1");
    server.on("DELETE", &one, |_| Reply::status(204));
    delete_session_recording(&client, "ev-1", "s1", "r1")
        .await
        .unwrap();
    assert!(
        delete_session_recording(&client, "ev-1", "s1", "")
            .await
            .is_err()
    );
    server.json("PATCH", &one, 200, json!({"expirationDate": "x"}));
    let v = extend_session_recording(&client, "ev-1", "s1", "r1", 60)
        .await
        .unwrap();
    assert_eq!(v["expirationDate"], "x");
    let p = server.requests_to(&one).pop().unwrap();
    assert_eq!(p.json(), json!({"expirationDurationExtensionDays": 60}));
    assert_eq!(p.header("x-skypetoken"), Some("test-skype"));
    server.on("PATCH", &one, |_| Reply::status(403));
    assert!(
        extend_session_recording(&client, "ev-1", "s1", "r1", 60)
            .await
            .is_err()
    );
    assert!(
        extend_session_recording(&client, "ev-1", "s1", "r 1", 60)
            .await
            .is_err()
    );
}
