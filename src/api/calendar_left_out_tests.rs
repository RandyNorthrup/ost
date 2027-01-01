// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An update Outlook confirms and leaves a change out of (TASK-1422): the
//! event is read again, and what still is as before isn't told as saved.

use super::*;
use crate::test_support::{self as ts, MockServer, Reply};
use serde_json::{Value, json};

const EVENT: &str = "https://graph.microsoft.com/v1.0/me/events/E1?";
const OWA: &str = "https://outlook.office.com/owa/service.svc?action=UpdateCalendarEvent";
const TZ: &str = "Pacific Standard Time";

fn web(server: &MockServer) -> TeamsClient {
    server.mint_tokens();
    server.json(
        "POST",
        OWA,
        200,
        json!({"Body": {"ResponseMessages": {"Items": [{"ResponseCode": "NoError"}]}}}),
    );
    server.sign_in_with(ts::signed_in_web_config())
}

fn person(address: &str, kind: &str) -> Value {
    json!({ "type": kind, "emailAddress": { "address": address, "name": address } })
}

/// Graph's event: 10:00 to 10:30 in the Pacific on 1 December, in "Room 1".
fn event() -> Value {
    json!({
        "subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "singleInstance",
        "start": { "dateTime": "2026-12-01T18:00:00.0000000", "timeZone": "UTC" },
        "end": { "dateTime": "2026-12-01T18:30:00.0000000", "timeZone": "UTC" },
        "location": { "displayName": "Room 1" }, "attendees": [person("Ann@example.test", "required")]
    })
}

/// The form as it opens on [`event`], nothing changed.
fn form() -> MeetingForm {
    MeetingForm {
        subject: "Plan".into(),
        start: "2026-12-01T10:00:00-08:00".into(),
        end: "2026-12-01T10:30:00-08:00".into(),
        location: "Room 1".into(),
        show_as: "Busy".into(),
        time_zone: "PacificSt".into(),
        attendees_known: true,
        details_known: true,
        attendees: vec![FormAttendee {
            address: "ann@example.test".into(),
            name: "Ann".into(),
            kind: "Required".into(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// Every field the check looks at, changed.
fn all_changed() -> MeetingForm {
    let mut f = form();
    f.subject = "Plan 2".into();
    f.start = "2026-12-01T11:00:00-08:00".into();
    f.end = "2026-12-01T11:30:00-08:00".into();
    f.location = "Cafe".into();
    f.show_as = "Free".into();
    f.attendees[0].address = "bob@example.test".into();
    f
}

fn said(e: &anyhow::Error) -> String {
    e.chain()
        .find_map(|c| c.downcast_ref::<ForThePerson>())
        .map(|p| p.0.clone())
        .unwrap_or_else(|| format!("no words for the person: {e:#}"))
}

#[test]
fn what_is_as_before_the_update_is_left_out() {
    let all = ["title", "time", "location", "status", "list of attendees"];
    assert_eq!(not_taken(&event(), &event(), &all_changed(), TZ), all);
    // Nothing changed in the form: nothing can be missing, though the event is as before.
    assert!(not_taken(&event(), &event(), &form(), TZ).is_empty());
    // Only what was changed counts.
    let mut f = form();
    f.location = "Cafe".into();
    assert_eq!(not_taken(&event(), &event(), &f, TZ), ["location"]);
    f.body_changed = true;
    f.body_html = "<p>New</p>".into();
    f.recurrence_changed = true;
    f.recurrence = Some(json!({"pattern": {"patternType": 0, "daily": {"interval": 1}}}));
    assert_eq!(not_taken(&event(), &event(), &f, TZ), ["location"]);
}

#[test]
fn a_value_outlook_put_its_own_way_is_not_told_as_left_out() {
    // Neither the old value nor the form's own.
    let mut after = event();
    after["subject"] = "Plan 2 (moved)".into();
    after["location"]["displayName"] = "Cafe, 2nd floor".into();
    after["start"]["dateTime"] = "2026-12-01T19:05:00.0000000".into();
    after["showAs"] = "tentative".into();
    after["attendees"] = json!([person("bob@other.test", "required")]);
    assert!(not_taken(&event(), &after, &all_changed(), TZ).is_empty());
    // One end of the time moved: it was taken.
    let mut f = form();
    f.end = "2026-12-01T11:00:00-08:00".into();
    let mut after = event();
    after["end"]["dateTime"] = "2026-12-01T18:59:00.0000000".into();
    assert!(not_taken(&event(), &after, &f, TZ).is_empty());
    assert_eq!(not_taken(&event(), &event(), &f, TZ), ["time"]);
    // An answer from Ann, her address in other letters: the same people.
    let mut f = form();
    f.attendees.push(FormAttendee {
        address: "bob@example.test".into(),
        kind: "Optional".into(),
        ..Default::default()
    });
    let mut after = event();
    after["attendees"][0]["emailAddress"]["address"] = "ann@EXAMPLE.test".into();
    after["attendees"][0]["status"] = json!({ "response": "accepted" });
    assert_eq!(not_taken(&event(), &after, &f, TZ), ["list of attendees"]);
}

#[test]
fn a_room_that_stays_is_told_as_the_list_of_rooms() {
    let with_room = |rooms: &[&str]| {
        let mut e = event();
        let people = e["attendees"].as_array_mut().unwrap();
        people.extend(rooms.iter().map(|r| person(r, "resource")));
        e
    };
    let mut f = form();
    f.rooms = Some(vec![]);
    let had = with_room(&["room1@example.test"]);
    let left = not_taken(&had, &had, &f, TZ);
    assert!(left.contains(&"list of rooms"), "{left:?}");
    assert!(!left.contains(&"list of attendees"), "{left:?}");
    assert!(not_taken(&had, &with_room(&[]), &f, TZ).is_empty());
}

#[test]
fn the_sentence_names_what_is_missing() {
    let said = |left: &[&str], invited| not_taken_words(left, invited);
    assert_eq!(
        said(&["location"], false),
        "Outlook accepted the change but didn't save the new location."
    );
    assert_eq!(
        said(&["title", "location"], true),
        "Outlook accepted the change but didn't save the new title and location. \
         The people invited may have got an update anyway."
    );
    assert_eq!(
        said(&["title", "time", "status"], false),
        "Outlook accepted the change but didn't save the new title, time and status."
    );
}

#[tokio::test]
async fn an_update_outlook_leaves_the_place_out_of_is_not_told_as_saved() {
    let server = MockServer::start();
    let client = web(&server);
    server.json("GET", EVENT, 200, event());
    let gets = || server.requests_to(EVENT).len();

    // All saved: one reading before, one after.
    send_event_update(&client, "E1", &all_changed())
        .await
        .unwrap();
    assert_eq!(gets(), 2);

    // The place isn't, also not when read once more.
    server.leaves_out(&["Locations"]);
    let mut f = form();
    f.location = "Cafe".into();
    let e = send_event_update(&client, "E1", &f).await.unwrap_err();
    assert_eq!(
        said(&e),
        "Outlook accepted the change but didn't save the new location. \
         The people invited may have got an update anyway."
    );
    assert_eq!(gets(), 5, "read before, after, and once more");
    assert_eq!(server.requests_to(OWA).len(), 2, "never sent twice");
}

#[tokio::test]
async fn a_change_that_shows_a_moment_later_is_saved() {
    let server = MockServer::start();
    let client = web(&server);
    let mut later = event();
    later["location"]["displayName"] = "Cafe".into();
    server.leaves_out(&["Locations"]);
    server.sequence(
        "GET",
        EVENT,
        vec![
            Reply::json(200, event()),
            Reply::json(200, event()),
            Reply::json(200, later),
        ],
    );
    let mut f = form();
    f.location = "Cafe".into();
    send_event_update(&client, "E1", &f).await.unwrap();
    assert_eq!(server.requests_to(EVENT).len(), 3);
}

#[tokio::test]
async fn an_event_that_cant_be_read_again_leaves_outlooks_word() {
    let server = MockServer::start();
    let client = web(&server);
    server.leaves_out(&["Locations"]);
    server.sequence(
        "GET",
        EVENT,
        vec![Reply::json(200, event()), Reply::status(404)],
    );
    let mut f = form();
    f.location = "Cafe".into();
    send_event_update(&client, "E1", &f).await.unwrap();
    assert_eq!(server.requests_to(EVENT).len(), 2);
}

#[tokio::test]
async fn this_and_all_following_events_are_not_read_again() {
    let server = MockServer::start();
    let client = web(&server);
    server.json("GET", EVENT, 200, event());
    let mut f = form();
    f.location = "Cafe".into();
    f.scope = "following".into();
    send_event_update(&client, "E1", &f).await.unwrap();
    assert_eq!(server.requests_to(EVENT).len(), 1);
}
