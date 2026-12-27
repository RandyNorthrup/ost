// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Who is on an event after its update (TASK-1256): a form that doesn't
//! hold the event's people keeps them all, as they were invited; an update
//! whose people can't be read isn't sent; nobody comes off but those taken
//! off in the form; and the organizer isn't one of them. Against the local
//! test server.

use super::*;
use crate::test_support::{self as ts, MockServer, Reply};
use serde_json::{Value, json};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const OWA: &str = "https://outlook.office.com/owa/service.svc?action=";
const MAIL: &str = "test.user@example.test";
const TEAM: &str = "team@x.test";

fn me() -> Me {
    Me {
        name: "Test User".into(),
        mail: MAIL.into(),
        mri: "8:orgid:00000000-0000-0000-0000-0000000000aa".into(),
    }
}

fn person(address: &str, kind: &str) -> FormAttendee {
    FormAttendee {
        address: address.into(),
        kind: kind.into(),
        ..Default::default()
    }
}

/// The form with only its title changed: it doesn't hold the people.
fn retitled() -> MeetingForm {
    MeetingForm {
        subject: "Plan 2".into(),
        start: "2026-12-01T10:00:00-08:00".into(),
        end: "2026-12-01T10:30:00-08:00".into(),
        show_as: "Busy".into(),
        time_zone: "PacificSt".into(),
        online: true,
        ..Default::default()
    }
}

/// The form once it holds them, with these left.
fn left(people: Vec<FormAttendee>) -> MeetingForm {
    MeetingForm {
        attendees: people,
        attendees_known: true,
        ..retitled()
    }
}

/// Each person sent, by address (or MRI), with their type.
fn sent(people: &Value) -> Vec<(String, String)> {
    people
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let who = a["address"].as_str().or(a["mri"].as_str()).unwrap();
            (who.into(), a["type"].as_str().unwrap().into())
        })
        .collect()
}

fn pairs(l: &[(&str, &str)]) -> Vec<(String, String)> {
    l.iter()
        .map(|(a, t)| (a.to_string(), t.to_string()))
        .collect()
}

fn unread(e: &anyhow::Error) -> bool {
    format!("{e:#}").contains(PEOPLE_UNREAD)
}

#[test]
fn a_form_that_doesnt_say_holds_no_people() {
    // (Every caller that doesn't name the fields: the event keeps its own.)
    let f: MeetingForm = serde_json::from_value(json!({"subject": "S"})).unwrap();
    assert!(!f.attendees_known && !f.attendees_cleared);
    let f: MeetingForm =
        serde_json::from_value(json!({"attendeesKnown": true, "attendeesCleared": true})).unwrap();
    assert!(f.attendees_known && f.attendees_cleared);
}

/// Your channel meeting in its team's calendar, answered so.
fn channel_meeting(status: u16, event: Value) -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{GRAPH}/groups/0a1b-2c?"),
        200,
        json!({ "mail": TEAM }),
    );
    server.json(
        "GET",
        &format!("{MT}/v2.0/groups/smtp:{TEAM}/calendars/events/iCalUId/"),
        status,
        event,
    );
    server.on("PUT", &format!("{MT}/v2.0/groups/"), |_| Reply::status(204));
    (server, client)
}

fn with_ann_and_bob() -> Value {
    json!({"value": {"subject": "Plan", "startTime": "2026-12-01T10:00:00-08:00",
    "location": "Microsoft Teams Meeting",
    "attendees": [
        {"type": "Organizer", "address": TEAM},
        {"type": "Required", "address": MAIL, "name": "Me"},
        {"type": "Required", "address": "ann@x.test", "name": "Ann"},
        {"type": "Optional", "address": "bob@x.test", "name": "Bob", "response": "Accept"},
        {"type": "Resource", "address": "room1@x.test"}
    ]}})
}

async fn update_channel(client: &TeamsClient, form: &MeetingForm) -> Result<()> {
    let event = TeamEventRef {
        team_id: "0a1b-2c".into(),
        ical_uid: "ABCDEF01".into(),
        start_utc: "2026-12-01T18:00:00.0000000Z".into(),
        event_type: "singleInstance".into(),
    };
    update_team_meeting(client, &event, form, &me()).await
}

fn channel_put(server: &MockServer) -> Value {
    let puts = server.requests_to(&format!("{MT}/v2.0/groups/"));
    let last = puts.iter().rfind(|r| r.method == "PUT").unwrap();
    last.json()["updatedCalendarEvent"]["attendees"].clone()
}

fn channel_puts(server: &MockServer) -> usize {
    let all = server.requests_to(&format!("{MT}/v2.0/groups/"));
    all.iter().filter(|r| r.method == "PUT").count()
}

#[tokio::test]
async fn a_channel_meeting_edited_before_its_people_came_keeps_them() {
    let (server, client) = channel_meeting(200, with_ann_and_bob());
    update_channel(&client, &retitled()).await.unwrap();
    let everyone = [
        (MAIL, "Organizer"),
        (TEAM, "Organizer"),
        ("ann@x.test", "Required"),
        ("bob@x.test", "Optional"),
        ("room1@x.test", "Resource"),
    ];
    let people = channel_put(&server);
    assert_eq!(sent(&people), pairs(&everyone));
    assert_eq!(people[3]["response"], "Accept", "as the event has him");
    // Two added: one new, one who is invited already (he stays optional).
    let mut f = retitled();
    f.attendees = vec![person("BOB@x.test", "Required"), person("new@x.test", "")];
    update_channel(&client, &f).await.unwrap();
    let mut all = everyone.to_vec();
    all.push(("new@x.test", "Required"));
    assert_eq!(sent(&channel_put(&server)), pairs(&all));
}

#[tokio::test]
async fn a_channel_meeting_whose_people_cant_be_read_isnt_sent() {
    for status in [404, 500] {
        let (server, client) = channel_meeting(status, json!({}));
        assert!(update_channel(&client, &retitled()).await.is_err());
        assert_eq!(channel_puts(&server), 0, "{status}");
    }
    // Read, but without its people, or with one no update can name.
    let nameless = json!([{"type": "Required", "name": "Ann"}]);
    for attendees in [Value::Null, nameless] {
        let event = json!({"value": {"subject": "Plan", "attendees": attendees}});
        let (server, client) = channel_meeting(200, event);
        for f in [retitled(), left(vec![])] {
            let e = update_channel(&client, &f).await.unwrap_err();
            assert!(unread(&e), "{e:#}");
        }
        assert_eq!(channel_puts(&server), 0);
    }
}

#[tokio::test]
async fn people_taken_off_a_channel_meeting_come_off() {
    let (server, client) = channel_meeting(200, with_ann_and_bob());
    update_channel(&client, &left(vec![person("ann@x.test", "Required")]))
        .await
        .unwrap();
    let but_bob = [
        (MAIL, "Organizer"),
        (TEAM, "Organizer"),
        ("ann@x.test", "Required"),
        ("room1@x.test", "Resource"),
    ];
    assert_eq!(sent(&channel_put(&server)), pairs(&but_bob));
    // None left, and the form doesn't say that you took them off.
    update_channel(&client, &left(vec![])).await.unwrap();
    assert_eq!(sent(&channel_put(&server)).len(), 5, "all kept");
    // You did.
    let mut f = left(vec![]);
    f.attendees_cleared = true;
    update_channel(&client, &f).await.unwrap();
    let nobody = [
        (MAIL, "Organizer"),
        (TEAM, "Organizer"),
        ("room1@x.test", "Resource"),
    ];
    assert_eq!(sent(&channel_put(&server)), pairs(&nobody));
}

/// An event of your own calendar, as Graph answers for it.
fn own_event(status: u16, attendees: Value) -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in_with(ts::signed_in_web_config());
    server.json(
        "GET",
        &format!("{GRAPH}/me/events/E1?"),
        status,
        json!({"subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "singleInstance",
               "start": {"dateTime": "2026-12-01T18:00:00.0000000", "timeZone": "UTC"},
               "end": {"dateTime": "2026-12-01T18:30:00.0000000", "timeZone": "UTC"},
               "location": {"displayName": ""}, "attendees": attendees,
               "organizer": {"emailAddress": {"address": "alias@example.test"}}}),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/me/translateExchangeIds"),
        200,
        json!({"value": [{"targetId": "REST-1"}]}),
    );
    server.on("PUT", &format!("{MT}/v2.0/me/calendars/events/"), |_| {
        Reply::status(204)
    });
    server.json(
        "POST",
        &format!("{OWA}UpdateCalendarEvent"),
        200,
        json!({"Body": {"ResponseMessages": {"Items": [{"ResponseCode": "NoError"}]}}}),
    );
    (server, client)
}

fn graph_people() -> Value {
    json!([
        {"type": "required", "emailAddress": {"address": "Ann@x.test", "name": "Ann"}},
        {"type": "optional", "emailAddress": {"address": "bob@x.test", "name": "Bob"}},
        {"type": "resource", "emailAddress": {"address": "room1@x.test", "name": "Room 1"}}
    ])
}

/// Outlook's requests so far.
fn outlook(server: &MockServer) -> Vec<Value> {
    server
        .requests_to(&format!("{OWA}UpdateCalendarEvent"))
        .iter()
        .map(|r| match r.header("x-owa-urlpostdata") {
            Some(d) => {
                serde_json::from_str(&crate::text::percent_decode_strict(d).unwrap()).unwrap()
            }
            None => r.json(),
        })
        .collect()
}

/// The addresses of an attendee list of Outlook's request; None: not sent.
fn listed(request: &Value, field: &str) -> Option<Vec<String>> {
    let updates = request["Body"]["ItemChange"]["Updates"].as_array().unwrap();
    let list = match request["Body"].get(field) {
        Some(l) => l.clone(),
        None => updates.iter().find(|u| u["Path"]["FieldURI"] == field)?["Item"][field].clone(),
    };
    let address = |m: &Value| m["Mailbox"]["EmailAddress"].as_str().unwrap().to_string();
    Some(list.as_array().unwrap().iter().map(address).collect())
}

#[tokio::test]
async fn an_event_of_your_calendar_edited_before_its_people_came_keeps_them() {
    let (server, client) = own_event(200, graph_people());
    send_event_update(&client, "E1", &retitled()).await.unwrap();
    let r = outlook(&server).pop().unwrap();
    assert_eq!(listed(&r, "RequiredAttendees"), None, "the title alone");
    let mut f = retitled();
    f.attendees = vec![person("bob@x.test", "Required"), person("new@x.test", "")];
    send_event_update(&client, "E1", &f).await.unwrap();
    let r = outlook(&server).pop().unwrap();
    let is = |field: &str, people: &[&str]| {
        let people: Vec<String> = people.iter().map(|p| p.to_string()).collect();
        assert_eq!(listed(&r, field), Some(people), "{field}");
    };
    is("RequiredAttendees", &["ann@x.test", "new@x.test"]);
    is("OptionalAttendees", &["bob@x.test"]);
    is("AddedRequiredAttendees", &["new@x.test"]);
    is("RemovedRequiredAttendees", &[]);
    is("RemovedOptionalAttendees", &[]);
    is("RemovedResources", &[]);
}

#[tokio::test]
async fn an_event_of_your_calendar_loses_only_whom_you_take_off() {
    let (server, client) = own_event(200, graph_people());
    let f = left(vec![person("ann@x.test", "Required")]);
    send_event_update(&client, "E1", &f).await.unwrap();
    let r = outlook(&server).pop().unwrap();
    assert_eq!(
        listed(&r, "RemovedOptionalAttendees"),
        Some(vec!["bob@x.test".to_string()])
    );
    let f = left(vec![]);
    send_event_update(&client, "E1", &f).await.unwrap();
    let r = outlook(&server).pop().unwrap();
    assert_eq!(listed(&r, "RequiredAttendees"), None, "all kept");
    let mut f = left(vec![]);
    f.attendees_cleared = true;
    send_event_update(&client, "E1", &f).await.unwrap();
    let r = outlook(&server).pop().unwrap();
    assert_eq!(listed(&r, "RequiredAttendees"), Some(vec![]));
    assert_eq!(listed(&r, "OptionalAttendees"), Some(vec![]));

    for (status, people) in [(500, graph_people()), (200, Value::Null)] {
        let (server, client) = own_event(status, people);
        for f in [retitled(), left(vec![])] {
            assert!(send_event_update(&client, "E1", &f).await.is_err());
        }
        assert!(outlook(&server).is_empty(), "{status}");
    }
}

/// Graph lists the organizer among some meetings' attendees, by an address
/// that needn't be the one you sign in with.
#[tokio::test]
async fn a_meeting_with_only_its_organizer_goes_out_and_adds_nobody() {
    let alone = || {
        own_event(
            200,
            json!([{"type": "required", "emailAddress": {"address": "Alias@example.test"}}]),
        )
    };
    for mut f in [retitled(), left(vec![])] {
        let (server, client) = alone();
        send_event_update(&client, "E1", &f).await.unwrap();
        let r = outlook(&server).pop().unwrap();
        assert_eq!(listed(&r, "RequiredAttendees"), None, "the title alone");
        update_meeting(&client, "E1", &f, &me(), "", "")
            .await
            .unwrap();
        f.attendees = vec![person("new@x.test", "")];
        send_event_update(&client, "E1", &f).await.unwrap();
        let r = outlook(&server).pop().unwrap();
        for field in ["RequiredAttendees", "AddedRequiredAttendees"] {
            assert_eq!(listed(&r, field), Some(vec!["new@x.test".into()]));
        }
        assert_eq!(listed(&r, "RemovedRequiredAttendees"), Some(vec![]));
        let puts = server.requests_to(&format!("{MT}/v2.0/me/calendars/events/"));
        let people = &puts[0].json()["updatedCalendarEvent"]["attendees"];
        assert_eq!(sent(people), pairs(&[(MAIL, "Organizer")]));
    }
}

#[tokio::test]
async fn a_meeting_sent_through_the_middle_tier_keeps_its_people() {
    let puts = |server: &MockServer| server.requests_to(&format!("{MT}/v2.0/me/calendars/events/"));
    let (server, client) = own_event(200, graph_people());
    update_meeting(&client, "E1", &retitled(), &me(), "", "")
        .await
        .unwrap();
    let ev = puts(&server)[0].json()["updatedCalendarEvent"].clone();
    assert_eq!(
        sent(&ev["attendees"]),
        pairs(&[
            (MAIL, "Organizer"),
            ("Ann@x.test", "Required"),
            ("bob@x.test", "Optional"),
            ("room1@x.test", "Resource"),
        ])
    );
    // The room's chip removed: it comes off, and nobody else.
    let mut f = left(vec![]);
    f.rooms = Some(vec![]);
    update_meeting(&client, "E1", &f, &me(), "", "")
        .await
        .unwrap();
    let ev = puts(&server)[1].json()["updatedCalendarEvent"].clone();
    assert_eq!(sent(&ev["attendees"]).len(), 3);

    let (server, client) = own_event(500, Value::Null);
    let r = update_meeting(&client, "E1", &retitled(), &me(), "", "").await;
    assert!(r.is_err());
    assert!(puts(&server).is_empty());
}

/// An event of a personal account (Teams free), as the middle tier answers.
fn personal_event(attendees: Value) -> Value {
    json!({"objectId": "O1", "subject": "Call", "organizerAddress": "pat@outlook.test",
           "startTime": "2026-12-01T18:00:00+00:00", "endTime": "2026-12-01T18:30:00+00:00",
           "attendees": attendees})
}

fn personal(status: u16, attendees: Value) -> (MockServer, TeamsClient) {
    personal_read(status, personal_event(attendees))
}

fn personal_read(status: u16, event: Value) -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    server.mint_tokens();
    let mut c = ts::signed_in_config();
    c.set_identity(crate::identity::AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: "8:live:.cid.abc123".into(),
        object_id: "00000000-0000-0000-0000-000000abc123".into(),
        tenant_id: None,
        display_name: Some("Pat Personal".into()),
        upn: Some("pat@outlook.test".into()),
    });
    let client = server.sign_in_with(c);
    server.json(
        "GET",
        &format!("{MT}/v2.0/me/calendars/events/O1"),
        status,
        event,
    );
    server.on("PUT", &format!("{MT}/v2.0/me/calendars/events/"), |_| {
        Reply::status(204)
    });
    (server, client)
}

fn personal_people() -> Value {
    json!([
        {"type": "Organizer", "address": "pat@outlook.test", "name": "Pat"},
        {"type": "Required", "address": "ann@x.test", "name": "Ann"},
        {"type": "Optional", "address": "bob@x.test", "name": "Bob"},
        {"type": "Required", "mri": "8:live:.cid.000ca2", "name": "Bo"}
    ])
}

fn personal_puts(server: &MockServer) -> Vec<Value> {
    server
        .requests_to(&format!("{MT}/v2.0/me/calendars/events/"))
        .iter()
        .filter(|r| r.method == "PUT")
        .map(|r| r.json()["updatedCalendarEvent"]["attendees"].clone())
        .collect()
}

#[tokio::test]
async fn a_personal_event_edited_before_its_people_came_keeps_them() {
    let (server, client) = personal(200, personal_people());
    // One added who is invited already (the form showed nobody), Bo by the
    // MRI the search gives, and one new.
    let mut f = retitled();
    f.attendees = vec![
        person("bob@x.test", "Required"),
        FormAttendee {
            mri: "8:live:.cid.ca2".into(),
            name: "Bo".into(),
            ..Default::default()
        },
        person("new@x.test", ""),
    ];
    send_event_update(&client, "O1", &f).await.unwrap();
    let mut people = sent(&personal_puts(&server)[0]);
    people.sort();
    let mut all = pairs(&[
        ("pat@outlook.test", "Organizer"),
        ("ann@x.test", "Required"),
        ("bob@x.test", "Optional"),
        ("8:live:.cid.ca2", "Required"),
        ("new@x.test", "Required"),
    ]);
    all.sort();
    assert_eq!(people, all);

    for (status, people) in [(500, personal_people()), (200, Value::Null)] {
        let (server, client) = personal(status, people);
        for f in [retitled(), left(vec![])] {
            assert!(send_event_update(&client, "O1", &f).await.is_err());
        }
        assert!(personal_puts(&server).is_empty(), "{status}");
    }
}

#[tokio::test]
async fn a_personal_event_loses_only_whom_you_take_off() {
    let (server, client) = personal(200, personal_people());
    let f = left(vec![person("ann@x.test", "Required")]);
    send_event_update(&client, "O1", &f).await.unwrap();
    let ann = [
        ("pat@outlook.test", "Organizer"),
        ("ann@x.test", "Required"),
    ];
    assert_eq!(sent(&personal_puts(&server)[0]), pairs(&ann));
    send_event_update(&client, "O1", &left(vec![]))
        .await
        .unwrap();
    assert_eq!(sent(&personal_puts(&server)[1]).len(), 4, "all kept");
    // The last one taken off in the form goes (the old rule kept them all).
    let mut f = left(vec![]);
    f.attendees_cleared = true;
    send_event_update(&client, "O1", &f).await.unwrap();
    assert_eq!(sent(&personal_puts(&server)[2]), pairs(&ann[..1]));
}

fn but(mut event: Value, field: &str) -> Value {
    event.as_object_mut().unwrap().remove(field).unwrap();
    event
}

#[tokio::test]
async fn a_whole_personal_event_without_a_list_of_people_has_nobody_invited() {
    let whole = but(personal_event(json!([])), "attendees");
    let (server, client) = personal_read(200, whole);
    send_event_update(&client, "O1", &retitled()).await.unwrap();
    let mut f = retitled();
    f.attendees = vec![person("new@x.test", "")];
    send_event_update(&client, "O1", &f).await.unwrap();
    let all = [
        ("pat@outlook.test", "Organizer"),
        ("new@x.test", "Required"),
    ];
    let puts = personal_puts(&server);
    assert_eq!(sent(&puts[0]), pairs(&all[..1]));
    assert_eq!(sent(&puts[1]), pairs(&all));
}

#[tokio::test]
async fn a_personal_events_answer_that_isnt_whole_or_no_list_isnt_sent() {
    let part = |field: &str| but(but(personal_event(json!([])), "attendees"), field);
    let odd = |people: Value| personal_event(people);
    for event in [
        part("objectId"),
        part("startTime"),
        part("endTime"),
        odd(Value::Null),
        odd(json!({})),
        odd(json!("")),
        json!({}),
    ] {
        let (server, client) = personal_read(200, event.clone());
        let e = send_event_update(&client, "O1", &retitled())
            .await
            .unwrap_err();
        assert!(unread(&e), "{event}: {e:#}");
        assert!(personal_puts(&server).is_empty(), "{event}");
    }
}

#[tokio::test]
async fn details_say_when_the_answer_named_no_people() {
    for (people, known) in [(Value::Null, false), (json!([]), true)] {
        let (_server, client) = own_event(200, people.clone());
        let d = event_detail(&client, "", "E1").await.unwrap();
        assert_eq!(d["attendees"].is_array(), known, "{people}");
        let (_server, client) = personal(200, people.clone());
        let d = event_detail(&client, "", "O1").await.unwrap();
        assert_eq!(d["attendees"].is_array(), known, "{people}");
    }
}
