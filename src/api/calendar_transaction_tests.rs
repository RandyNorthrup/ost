// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! TASK-1213: a new meeting's create sends the same TransactionId on every
//! try, where Teams' create sends its clientOptimisticEventId, and takes the
//! service's ErrorDuplicateTransactionId as made. The middle tier refused no
//! repeat when read live (2026-12-28): there a second Save makes a second
//! meeting, so a create with no clear answer is marked CreateMaybeMade.
//! Against the local test server.

use super::*;
use crate::test_support::{self as ts, MockServer, Reply};
use serde_json::json;

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const TID: &str = "11-22-33-44-55";
const OWA: &str = "https://outlook.office.com/owa/service.svc?action=";

fn me() -> Me {
    Me {
        name: "Test User".into(),
        mail: "test.user@example.test".into(),
        mri: format!("8:orgid:{}", ts::ME_OID),
    }
}

/// A new meeting's form, its TransactionId made when it opened.
fn form() -> MeetingForm {
    MeetingForm {
        subject: "Plan".into(),
        start: "2026-12-01T10:00:00-08:00".into(),
        end: "2026-12-01T10:30:00-08:00".into(),
        time_zone: "PacificSt".into(),
        transaction_id: TID.into(),
        ..Default::default()
    }
}

/// The middle tier's answer to a create made already.
fn duplicate() -> Reply {
    Reply::json(
        400,
        json!({"errorCode": "ErrorDuplicateTransactionId", "message": "The transaction id was used already."}),
    )
}

/// A work account signed in through Teams web (Outlook's actions work).
fn web(server: &MockServer) -> TeamsClient {
    server.mint_tokens();
    server.sign_in_with(ts::signed_in_web_config())
}

/// The meeting an earlier try made, as Graph reads it back: the form's
/// content in the service's own spelling (UTC with seven decimals, the
/// address in another case, the organizer not among the attendees).
fn made_event(id: &str) -> serde_json::Value {
    json!({"id": id, "subject": "Plan", "transactionId": TID, "type": "singleInstance",
        "isAllDay": false, "showAs": "busy",
        "start": {"dateTime": "2026-12-01T18:00:00.0000000", "timeZone": "UTC"},
        "end": {"dateTime": "2026-12-01T18:30:00.0000000", "timeZone": "UTC"},
        "location": {"displayName": "Microsoft Teams Meeting"},
        "attendees": [{"type": "required", "emailAddress": {"address": "Ann@Example.TEST", "name": "Ann"}}],
        "onlineMeeting": {"joinUrl": "https://teams.microsoft.com/l/meetup-join/made"}})
}

/// The form as its first Save sent it, with Ann invited.
fn form_with_ann() -> MeetingForm {
    let mut f = form();
    f.subject = " Plan ".into();
    f.show_as = "Busy".into();
    f.body_html = "<p>Agenda</p>".into();
    f.body_changed = true;
    f.attendees = vec![FormAttendee {
        address: "ann@example.test".into(),
        name: "Ann".into(),
        kind: "Required".into(),
        ..Default::default()
    }];
    let first = f.clone();
    f.first_try = Some(Box::new(first));
    f
}

/// The middle tier says made already; Graph's read finds `ours` (and
/// another meeting of the same times).
fn made_already_with(server: &MockServer, ours: serde_json::Value) {
    server.on("POST", &format!("{MT}/v2.0/"), |_| duplicate());
    let other = json!({"id": "IMM-2", "subject": "Plan", "transactionId": "9-9-9-9-9",
        "start": {"dateTime": "2026-12-01T18:00:00.0000000", "timeZone": "UTC"},
        "end": {"dateTime": "2026-12-01T18:30:00.0000000", "timeZone": "UTC"}});
    server.json(
        "GET",
        &format!("{GRAPH}/me/calendarView?"),
        200,
        json!({"value": [other, ours.clone()]}),
    );
    let id = ours["id"].as_str().unwrap().to_string();
    server.json("GET", &format!("{GRAPH}/me/events/{id}?"), 200, ours);
    server.json(
        "POST",
        &format!("{OWA}UpdateCalendarEvent"),
        200,
        json!({"Body": {"ResponseMessages": {"Items": [{"ResponseCode": "NoError"}]}}}),
    );
}

fn updates_sent(server: &MockServer) -> Vec<serde_json::Value> {
    server
        .requests_to(&format!("{OWA}UpdateCalendarEvent"))
        .into_iter()
        .map(|r| match r.header("x-owa-urlpostdata") {
            Some(d) => {
                serde_json::from_str(&crate::text::percent_decode_strict(d).unwrap()).unwrap()
            }
            None => r.json(),
        })
        .collect()
}

fn fields(update: &serde_json::Value) -> Vec<String> {
    update["Body"]["ItemChange"]["Updates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["Path"]["FieldURI"].as_str().unwrap().to_string())
        .collect()
}

fn posts(server: &MockServer, prefix: &str) -> Vec<serde_json::Value> {
    server
        .requests_to(prefix)
        .into_iter()
        .filter(|r| r.method == "POST")
        .map(|r| r.json())
        .collect()
}

#[tokio::test]
async fn every_save_of_a_form_sends_its_transaction_id() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json(
        "POST",
        &format!("{MT}/beta/me/calendarEvents/privateMeeting/schedulingService/create"),
        200,
        json!({"value": {"links": {"join": "https://teams.microsoft.com/l/meetup-join/x"}, "id": "SSE"}}),
    );
    server.on("POST", &format!("{MT}/v2.0/"), |_| {
        Reply::json(200, json!({"value": {"objectId": "OBJ"}}))
    });
    // Your own meeting, plain and online: the form's id, twice the same,
    // as TransactionId and as clientOptimisticEventId.
    let mut f = form();
    for online in [false, true] {
        f.online = online;
        schedule(&client, &f, &me()).await.unwrap();
        schedule(&client, &f, &me()).await.unwrap();
    }
    let own = posts(&server, &format!("{MT}/v2.0/me/calendars/default/events"));
    assert_eq!(own.len(), 4);
    for b in &own {
        assert_eq!(b["calendarEvent"]["TransactionId"], TID, "{b}");
        assert_eq!(b["calendarEvent"]["clientOptimisticEventId"], TID, "{b}");
    }
    // A channel meeting's too.
    server.json(
        "GET",
        &format!("{GRAPH}/groups/0a1b-2c?"),
        200,
        json!({"mail": "team@x.test"}),
    );
    let mut f = form();
    f.channel = Some(FormChannel {
        team_id: "0a1b-2c".into(),
        channel_id: "19:chan@thread.tacv2".into(),
        ..Default::default()
    });
    schedule(&client, &f, &me()).await.unwrap();
    schedule(&client, &f, &me()).await.unwrap();
    let chan = posts(&server, &format!("{MT}/v2.0/groups/"));
    assert_eq!(chan.len(), 2);
    for b in &chan {
        assert_eq!(b["TransactionId"], TID, "{b}");
        assert_eq!(b["clientOptimisticEventId"], TID, "{b}");
    }
    // A caller with no form of its own: a new one each time, in the same
    // shape (five numbers joined with "-").
    let mut f = form();
    f.transaction_id = String::new();
    schedule(&client, &f, &me()).await.unwrap();
    schedule(&client, &f, &me()).await.unwrap();
    let own = posts(&server, &format!("{MT}/v2.0/me/calendars/default/events"));
    let (a, b) = (
        own[4]["calendarEvent"]["TransactionId"].as_str().unwrap(),
        own[5]["calendarEvent"]["TransactionId"].as_str().unwrap(),
    );
    assert_ne!(a, b);
    for t in [a, b] {
        assert_eq!(t.split('-').count(), 5, "{t}");
        assert!(t.split('-').all(|n| n.parse::<u32>().is_ok()), "{t}");
    }
}

#[tokio::test]
async fn graphs_create_in_another_calendar_sends_it_as_transaction_id() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json(
        "POST",
        &format!("{GRAPH}/me/calendars/"),
        201,
        json!({"id": "EV1", "subject": "Plan"}),
    );
    let mut f = form();
    f.calendar_id = "AAMk-cal_2".into();
    f.time_zone = "EasternSt".into();
    schedule(&client, &f, &me()).await.unwrap();
    schedule(&client, &f, &me()).await.unwrap();
    let sent = posts(&server, &format!("{GRAPH}/me/calendars/"));
    assert_eq!(sent.len(), 2);
    for b in &sent {
        assert_eq!(b["transactionId"], TID, "{b}");
    }
}

/// A create answered ErrorDuplicateTransactionId was made by an earlier
/// try: read back by its transactionId over the form's times, and compared
/// with what the form holds. The same content in the service's own spelling
/// (times as instants, addresses in any case, the organizer and Teams'
/// place left out, the title trimmed) is no change: nothing is sent, and the
/// meeting is answered as made.
#[tokio::test]
async fn a_meeting_made_already_with_the_same_content_is_made_with_no_update() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    let made = schedule(&client, &form_with_ann(), &me()).await.unwrap();
    assert_eq!(made["id"], "IMM-1");
    assert_eq!(made["madeBefore"], true);
    assert_eq!(made["immutableId"], "IMM-1");
    assert_eq!(
        join_url_of(&made).as_deref(),
        Some("https://teams.microsoft.com/l/meetup-join/made")
    );
    assert!(
        updates_sent(&server).is_empty(),
        "no update mail for nothing"
    );
    // (Over the form's times, in UTC, asking for transactionId.)
    let read = server.requests_to(&format!("{GRAPH}/me/calendarView?"));
    assert_eq!(read.len(), 1);
    assert_eq!(
        read[0].query("startDateTime").as_deref(),
        Some("2026-12-01T18:00:00Z")
    );
    assert_eq!(
        read[0].query("endDateTime").as_deref(),
        Some("2026-12-01T18:30:00Z")
    );
    assert!(read[0].query("$select").unwrap().contains("transactionId"));
}

/// The form changed after the try that made the meeting (its time, its
/// people, its title, its body): what differs goes as an update, and the
/// answer has no event of its own (the calendar's read shows it updated),
/// only its Teams link.
#[tokio::test]
async fn a_meeting_made_already_by_an_older_version_of_the_form_is_updated() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    let mut f = form_with_ann();
    f.subject = "Plan B".into();
    f.start = "2026-12-01T11:00:00-08:00".into();
    f.end = "2026-12-01T11:30:00-08:00".into();
    f.attendees.push(FormAttendee {
        address: "bo@example.test".into(),
        name: "Bo".into(),
        kind: "Optional".into(),
        ..Default::default()
    });
    f.body_html = "<p>Agenda, changed</p>".into();
    let made = schedule(&client, &f, &me()).await.unwrap();
    // (Read over the first try's times and the form's now: the meeting is
    // where the try that made it put it.)
    let read = server.requests_to(&format!("{GRAPH}/me/calendarView?"));
    assert_eq!(
        read[0].query("startDateTime").as_deref(),
        Some("2026-12-01T18:00:00Z")
    );
    assert_eq!(
        read[0].query("endDateTime").as_deref(),
        Some("2026-12-01T19:30:00Z")
    );
    assert_eq!(made["madeBefore"], true);
    assert_eq!(made["updated"], true);
    assert!(made.get("id").is_none(), "{made}");
    assert_eq!(
        join_url_of(&made).as_deref(),
        Some("https://teams.microsoft.com/l/meetup-join/made")
    );
    let sent = updates_sent(&server);
    assert_eq!(sent.len(), 1);
    let got = fields(&sent[0]);
    for want in ["Subject", "Start", "End", "Body", "OptionalAttendees"] {
        assert!(got.iter().any(|g| g == want), "{want}: {got:?}");
    }
    assert!(!got.iter().any(|g| g == "Locations"), "{got:?}");
    // (The read-back id, IMM-1, in EWS's spelling: ews_id.)
    assert_eq!(sent[0]["Body"]["EventId"]["Id"], "IMM/1===");
    let added = &sent[0]["Body"]["AddedOptionalAttendees"];
    assert_eq!(added[0]["Mailbox"]["EmailAddress"], "bo@example.test");
    assert_eq!(sent[0]["Body"]["AddedRequiredAttendees"], json!([]));
}

/// The body as the first try sent it is no change, whatever the made
/// event's body holds (Teams' join block added).
#[tokio::test]
async fn a_body_as_the_first_try_sent_it_is_no_change() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    let mut f = form_with_ann();
    f.subject = "Plan B".into();
    schedule(&client, &f, &me()).await.unwrap();
    let got = fields(&updates_sent(&server)[0]);
    assert_eq!(got, vec!["Subject".to_string()]);
}

/// Not read back (not found, the read failing, a personal account, a
/// channel meeting): the meeting may exist. The form says so and stays
/// open ([`MAY_EXIST`]), never "made" silently.
#[tokio::test]
async fn a_meeting_made_already_that_cant_be_read_back_may_exist() {
    let server = MockServer::start();
    let client = web(&server);
    server.on("POST", &format!("{MT}/v2.0/"), |_| duplicate());
    server.json(
        "GET",
        &format!("{GRAPH}/me/calendarView?"),
        200,
        json!({"value": [{"id": "IMM-2", "transactionId": "9-9-9-9-9"}]}),
    );
    let e = schedule(&client, &form(), &me()).await.unwrap_err();
    assert!(may_exist(&e), "{e:#}");
    assert_eq!(e.to_string(), MAY_EXIST);
    server.json("GET", &format!("{GRAPH}/me/calendarView?"), 500, json!({}));
    let e = schedule(&client, &form(), &me()).await.unwrap_err();
    assert!(may_exist(&e), "{e:#}");
    // A channel meeting: in the team's calendar.
    server.json(
        "GET",
        &format!("{GRAPH}/groups/0a1b-2c?"),
        200,
        json!({"mail": "team@x.test"}),
    );
    let mut f = form();
    f.channel = Some(FormChannel {
        team_id: "0a1b-2c".into(),
        channel_id: "19:chan@thread.tacv2".into(),
        ..Default::default()
    });
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert!(may_exist(&e), "{e:#}");
    assert!(updates_sent(&server).is_empty());
    // Another refusal is still one, not this.
    server.on("POST", &format!("{MT}/v2.0/"), |_| {
        Reply::json(400, json!({"errorCode": "ErrorInvalidRecipients"}))
    });
    let e = schedule(&client, &form(), &me()).await.unwrap_err();
    assert!(!may_exist(&e) && !made_already(&e), "{e:#}");
}

#[tokio::test]
async fn a_personal_accounts_meeting_made_already_may_exist() {
    let server = MockServer::start();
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
    server.on("POST", &format!("{MT}/v2.0/"), |_| duplicate());
    let e = schedule(&client, &form(), &me()).await.unwrap_err();
    assert!(may_exist(&e), "{e:#}");
    // (No Graph read: a personal account's Graph reaches only its OneDrive.)
    assert!(
        server
            .requests_to(GRAPH)
            .iter()
            .all(|r| !r.url.contains("calendarView"))
    );
}

/// Graph's create into another calendar: its 409 shape, read back in that
/// calendar.
#[tokio::test]
async fn another_calendars_event_made_already_is_read_back_there() {
    let server = MockServer::start();
    let client = web(&server);
    server.json(
        "POST",
        &format!("{GRAPH}/me/calendars/"),
        409,
        json!({"error": {"code": "ErrorDuplicateTransactionId", "message": "used"}}),
    );
    let ours = made_event("IMM-3");
    server.json(
        "GET",
        &format!("{GRAPH}/me/calendars/AAMk-cal_2/calendarView?"),
        200,
        json!({"value": [ours.clone()]}),
    );
    server.json("GET", &format!("{GRAPH}/me/events/IMM-3?"), 200, ours);
    let mut f = form_with_ann();
    f.calendar_id = "AAMk-cal_2".into();
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["id"], "IMM-3");
    assert_eq!(made["madeBefore"], true);
    assert!(updates_sent(&server).is_empty());
}

/// Categories, reminder and Private changed since the first try, which the
/// update doesn't send: patched as the event page saves them, and only
/// those changed. The Teams meeting switch changed: no way to change it on
/// the made meeting, so it may be the other kind: MAY_EXIST, nothing sent.
#[tokio::test]
async fn categories_reminder_and_private_changed_since_the_first_try_are_patched() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    server.json("PATCH", &format!("{GRAPH}/me/events/IMM-1"), 200, json!({}));
    let mut f = form_with_ann();
    f.categories = vec!["Red category".into()];
    f.reminder = Some(30);
    f.is_private = true;
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["updated"], true);
    let patch: Vec<_> = server
        .requests_to(&format!("{GRAPH}/me/events/IMM-1"))
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .collect();
    assert_eq!(patch.len(), 1);
    assert_eq!(
        patch[0].json(),
        json!({"categories": ["Red category"], "isReminderOn": true,
               "reminderMinutesBeforeStart": 30, "sensitivity": "private"})
    );
    assert!(updates_sent(&server).is_empty(), "nothing else changed");
    // Only the reminder, turned off.
    let mut f = form_with_ann();
    f.reminder = Some(-1);
    schedule(&client, &f, &me()).await.unwrap();
    let patch: Vec<_> = server
        .requests_to(&format!("{GRAPH}/me/events/IMM-1"))
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .collect();
    assert_eq!(patch[1].json(), json!({"isReminderOn": false}));
    // The Teams meeting switch changed (turned on: the Save makes its
    // Teams meeting first, as every online create).
    server.json(
        "POST",
        &format!("{MT}/beta/me/calendarEvents/privateMeeting/schedulingService/create"),
        200,
        json!({"value": {"links": {"join": "https://teams.microsoft.com/l/meetup-join/x"}, "id": "SSE"}}),
    );
    let mut f = form_with_ann();
    f.online = !f.online;
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert!(may_exist(&e), "{e:#}");
    let patches = server
        .requests_to(&format!("{GRAPH}/me/events/IMM-1"))
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .count();
    assert_eq!(patches, 2, "nothing more sent");
    assert!(updates_sent(&server).is_empty());
}

/// The text a failed Save shows the person, if it is one of OST's own.
fn said(e: &anyhow::Error) -> Option<String> {
    e.chain()
        .find_map(|c| c.downcast_ref::<ForThePerson>())
        .map(|p| p.0.clone())
}

/// A meeting made already and read back, but sending what changed since
/// fails: it exists without the last change, so the form doesn't close as
/// if all was well. It says so, keeps its id (not "may exist", which would
/// make the next Save a second meeting), and the next Save sends the
/// change again. The same for the patch.
#[tokio::test]
async fn a_change_that_fails_after_the_read_back_says_so_and_the_next_save_sends_it() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    let answer = |code: &str| {
        Reply::json(
            200,
            json!({"Body": {"ResponseMessages": {"Items": [{"ResponseCode": code, "MessageText": "Access is denied."}]}}}),
        )
    };
    server.sequence(
        "POST",
        &format!("{OWA}UpdateCalendarEvent"),
        vec![answer("ErrorAccessDenied"), answer("NoError")],
    );
    let mut f = form_with_ann();
    f.subject = "Plan B".into();
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert!(!may_exist(&e), "{e:#}");
    assert_eq!(said(&e).as_deref(), Some(NOT_ALL_SAVED));
    assert!(!update_taken(&e), "the update itself failed");
    assert!(!update_maybe_taken(&e), "Outlook's own no: not taken");
    // Save again, the same form and id: read back again, the change sent.
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["updated"], true);
    let sent = updates_sent(&server);
    assert_eq!(sent.len(), 2, "the change sent again");
    assert!(fields(&sent[1]).contains(&"Subject".to_string()));
    let ids: Vec<_> = posts(&server, &format!("{MT}/v2.0/me/calendars/default/events"))
        .iter()
        .map(|b| b["calendarEvent"]["TransactionId"].clone())
        .collect();
    assert_eq!(ids, vec![json!(TID), json!(TID)], "the same id");

    // The patch failing.
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    server.json(
        "PATCH",
        &format!("{GRAPH}/me/events/IMM-1"),
        403,
        json!({"error": {"code": "ErrorAccessDenied", "message": "Access is denied."}}),
    );
    let mut f = form_with_ann();
    f.categories = vec!["Red category".into()];
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert!(!may_exist(&e), "{e:#}");
    assert_eq!(said(&e).as_deref(), Some(NOT_ALL_SAVED));
}

/// The update went through, the patch after it failed (Codex on #1080):
/// the sentence, marked as taken, so the form compares its next Save's
/// body with what this one sent. Body A -> B taken, then back to A: A goes
/// out as a change (compared with the first try, A would look unchanged
/// and the meeting would keep B).
#[tokio::test]
async fn a_patch_failing_after_the_update_was_taken_says_so_and_a_body_put_back_is_sent() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    server.sequence(
        "PATCH",
        &format!("{GRAPH}/me/events/IMM-1"),
        vec![
            Reply::json(
                403,
                json!({"error": {"code": "ErrorAccessDenied", "message": "Access is denied."}}),
            ),
            Reply::json(200, json!({})),
        ],
    );
    let mut f = form_with_ann();
    f.body_html = "<p>Agenda B</p>".into();
    f.categories = vec!["Red category".into()];
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert_eq!(said(&e).as_deref(), Some(NOT_ALL_SAVED));
    assert!(update_taken(&e), "the update went through: {e:#}");
    assert!(!may_exist(&e));
    let sent = updates_sent(&server);
    assert_eq!(sent.len(), 1);
    assert!(fields(&sent[0]).contains(&"Body".to_string()), "B sent");
    // The form as it then compares (MeetingForm.updateTaken): the body as
    // last sent; the person puts A back.
    if let Some(first) = f.first_try.as_mut() {
        first.body_html = "<p>Agenda B</p>".into();
    }
    f.body_html = "<p>Agenda</p>".into();
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["updated"], true);
    let sent = updates_sent(&server);
    assert_eq!(sent.len(), 2, "A sent");
    assert!(
        fields(&sent[1]).contains(&"Body".to_string()),
        "{:?}",
        fields(&sent[1])
    );
    let patches: Vec<_> = server
        .requests_to(&format!("{GRAPH}/me/events/IMM-1"))
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .collect();
    assert_eq!(patches.len(), 2, "the categories again");
    assert_eq!(patches[1].json(), json!({"categories": ["Red category"]}));
}

/// Whether a failed Save made nothing for sure (Codex on #1080): a
/// definite no to the create did, so the form's next Save is its first try
/// again; an open outcome (a gateway's 504, no answer) and every sentence of
/// a meeting an earlier try made did not.
#[tokio::test]
async fn only_a_definite_no_to_the_create_made_nothing_for_sure() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.sequence(
        "POST",
        &format!("{MT}/v2.0/me/calendars/default/events"),
        vec![
            Reply::json(400, json!({"errorCode": "InvalidRecipients"})),
            Reply::json(504, json!({})),
            Reply::json(500, json!({"errorCode": "ErrorInternalServerError"})),
            Reply::json(500, json!({})),
            Reply::text(503, ""),
        ],
    );
    for (what, refused) in [
        ("a definite no", true),
        ("a 504 may have made it", false),
        ("a 500 with the service's own answer", true),
        ("a 500 without one may have made it", false),
        ("a 503 comes before the work", true),
    ] {
        let e = schedule(&client, &form(), &me()).await.unwrap_err();
        assert_eq!(create_refused(&e), refused, "{what}: {e:#}");
        assert_eq!(create_maybe_made(&e), !refused, "{what}: {e:#}");
    }
    for said in [MAY_EXIST, NOT_ALL_SAVED, SERIES_STAYS] {
        assert!(!create_refused(&for_the_person(said)), "{said}");
    }
    assert!(!create_refused(
        &for_the_person(NOT_ALL_SAVED).context(UpdateTaken)
    ));
}

/// "Does not repeat" chosen after the first try made a series (Codex on
/// #1080): no request is known that makes a series a single meeting, so
/// nothing is sent and the form says the series stays, its id kept.
#[tokio::test]
async fn a_series_made_already_turned_to_does_not_repeat_says_so_and_sends_nothing() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    let weekly = json!({"pattern": {"type": "weekly", "interval": 1, "daysOfWeek": ["tuesday"]},
        "range": {"type": "noEnd", "startDate": "2026-12-01"}});
    let mut f = form_with_ann();
    if let Some(first) = f.first_try.as_mut() {
        first.recurrence = Some(weekly);
    }
    f.recurrence = None;
    f.subject = "Plan B".into();
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert_eq!(said(&e).as_deref(), Some(SERIES_STAYS));
    assert!(!may_exist(&e) && !create_refused(&e), "{e:#}");
    assert!(updates_sent(&server).is_empty(), "nothing sent");
    assert!(
        server
            .requests_to(&format!("{GRAPH}/me/events/IMM-1"))
            .iter()
            .all(|r| r.method != "PATCH")
    );
}

/// Categories, reminder and Private are compared with the made meeting as
/// read back, not with the first try (Codex on #1080): a patch that may
/// have gone through (no answer) left the meeting Red; the person takes Red
/// off again, and that is sent. A form that matches the meeting sends no
/// patch.
#[tokio::test]
async fn categories_are_compared_with_the_meeting_as_read_back() {
    let server = MockServer::start();
    let client = web(&server);
    let mut ev = made_event("IMM-1");
    ev["categories"] = json!(["Red category"]);
    ev["isReminderOn"] = json!(true);
    ev["reminderMinutesBeforeStart"] = json!(15);
    ev["sensitivity"] = json!("normal");
    made_already_with(&server, ev);
    server.json("PATCH", &format!("{GRAPH}/me/events/IMM-1"), 200, json!({}));
    let mut f = form_with_ann();
    f.reminder = Some(15);
    // (The first try had none; the form has none again.)
    schedule(&client, &f, &me()).await.unwrap();
    let patches: Vec<_> = server
        .requests_to(&format!("{GRAPH}/me/events/IMM-1"))
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .collect();
    assert_eq!(patches.len(), 1);
    assert_eq!(patches[0].json(), json!({"categories": []}));
    // As the meeting has them: no patch.
    f.categories = vec!["Red category".into()];
    schedule(&client, &f, &me()).await.unwrap();
    let patches = server
        .requests_to(&format!("{GRAPH}/me/events/IMM-1"))
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .count();
    assert_eq!(patches, 1, "nothing more");
}

/// The update itself fails with no clear answer (a gateway's 504 from
/// Outlook, which may come after it took it; TASK-1214): the sentence, marked as maybe
/// taken, so the form sends that Save's body along (MeetingForm.maybeSent).
/// Body A -> B maybe taken, then back to A: A goes out as a change (compared
/// with the first try alone, A would look unchanged and the meeting might
/// keep B). The same form with no Save maybe taken sends no body.
#[tokio::test]
async fn an_update_with_no_clear_answer_may_be_taken_and_a_body_put_back_is_sent() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    server.sequence(
        "POST",
        &format!("{OWA}UpdateCalendarEvent"),
        vec![
            Reply::json(504, json!({})),
            Reply::json(
                200,
                json!({"Body": {"ResponseMessages": {"Items": [{"ResponseCode": "NoError"}]}}}),
            ),
        ],
    );
    let mut f = form_with_ann();
    f.body_html = "<p>Agenda B</p>".into();
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert_eq!(said(&e).as_deref(), Some(NOT_ALL_SAVED));
    assert!(update_maybe_taken(&e), "no clear answer: {e:#}");
    assert!(!update_taken(&e));
    assert!(!may_exist(&e));
    assert!(!create_refused(&e), "the meeting exists");
    // The form as it then sends (MeetingForm.updateMaybeTaken): B among
    // what the meeting may have; the person puts A back.
    f.maybe_sent = vec![MeetingForm {
        body_html: "<p>Agenda B</p>".into(),
        ..Default::default()
    }];
    f.body_html = "<p>Agenda</p>".into();
    f.subject = "Plan B".into();
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["updated"], true);
    let sent = updates_sent(&server);
    assert_eq!(sent.len(), 2, "A sent");
    assert!(
        fields(&sent[1]).contains(&"Body".to_string()),
        "{:?}",
        fields(&sent[1])
    );
    // With nothing maybe taken, A is the first try's: no body sent.
    f.maybe_sent.clear();
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["updated"], true);
    let sent = updates_sent(&server);
    assert_eq!(sent.len(), 3);
    assert!(
        !fields(&sent[2]).contains(&"Body".to_string()),
        "{:?}",
        fields(&sent[2])
    );
}

/// A series made already: the read finds one of its occurrences, and what
/// changed goes to the series (its master), the update and the patch both
/// (Codex on #1080).
/// Codex on #1080: a recovery found the meeting, its update moved it to
/// other times (B) and its patch failed; the person puts the first times
/// (A) back. The form keeps the id the recovery found, and the next
/// recovery reads the meeting by that id: a search over A's times would
/// miss it at B, say "may exist" and let a Save make a second meeting. A
/// read of that id that fails says the change wasn't saved, keeps the id,
/// and sends nothing.
#[tokio::test]
async fn a_meeting_found_once_is_read_again_by_its_id_not_by_time() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    server.json(
        "PATCH",
        &format!("{GRAPH}/me/events/IMM-1"),
        403,
        json!({"error": {"code": "ErrorAccessDenied", "message": "Access is denied."}}),
    );
    let mut f = form_with_ann();
    f.start = "2026-12-01T11:00:00-08:00".into();
    f.end = "2026-12-01T11:30:00-08:00".into();
    f.categories = vec!["Red category".into()];
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert_eq!(said(&e).as_deref(), Some(NOT_ALL_SAVED), "{e:#}");
    assert_eq!(found_event(&e).as_deref(), Some("IMM-1"), "{e:#}");

    // Now at B; the form back at A, with the id it was given; a search
    // over A's times would find nothing.
    let server = MockServer::start();
    let client = web(&server);
    let mut at_b = made_event("IMM-1");
    at_b["start"]["dateTime"] = json!("2026-12-01T19:00:00.0000000");
    at_b["end"]["dateTime"] = json!("2026-12-01T19:30:00.0000000");
    server.on("POST", &format!("{MT}/v2.0/"), |_| duplicate());
    server.json(
        "GET",
        &format!("{GRAPH}/me/calendarView?"),
        200,
        json!({"value": []}),
    );
    server.json("GET", &format!("{GRAPH}/me/events/IMM-1?"), 200, at_b);
    server.json(
        "POST",
        &format!("{OWA}UpdateCalendarEvent"),
        200,
        json!({"Body": {"ResponseMessages": {"Items": [{"ResponseCode": "NoError"}]}}}),
    );
    let mut f = form_with_ann();
    f.found_id = "IMM-1".into();
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["madeBefore"], true, "{made}");
    assert!(
        server
            .requests_to(&format!("{GRAPH}/me/calendarView"))
            .is_empty(),
        "no search by time"
    );

    // That id not read: not saved, the id kept, nothing sent.
    let server = MockServer::start();
    let client = web(&server);
    server.on("POST", &format!("{MT}/v2.0/"), |_| duplicate());
    server.json(
        "GET",
        &format!("{GRAPH}/me/events/IMM-1?"),
        404,
        json!({"error": {"code": "ErrorItemNotFound", "message": "Not found."}}),
    );
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert_eq!(said(&e).as_deref(), Some(NOT_ALL_SAVED), "{e:#}");
    assert!(!may_exist(&e), "no new id, so no second meeting");
    assert_eq!(found_event(&e).as_deref(), Some("IMM-1"));
    assert!(
        server
            .requests_to(&format!("{GRAPH}/me/calendarView"))
            .is_empty()
    );
    assert!(updates_sent(&server).is_empty());
}

#[tokio::test]
async fn a_series_made_already_is_changed_as_one() {
    let server = MockServer::start();
    let client = web(&server);
    let mut occurrence = made_event("IMM-1");
    occurrence["type"] = json!("occurrence");
    occurrence["seriesMasterId"] = json!("IMM-M");
    made_already_with(&server, occurrence);
    let mut master = made_event("IMM-M");
    master["type"] = json!("seriesMaster");
    server.json("GET", &format!("{GRAPH}/me/events/IMM-M?"), 200, master);
    server.json("PATCH", &format!("{GRAPH}/me/events/IMM-M"), 200, json!({}));
    let mut f = form_with_ann();
    f.subject = "Plan B".into();
    f.categories = vec!["Red category".into()];
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["updated"], true);
    let sent = updates_sent(&server);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0]["Body"]["EventId"]["Id"], "IMM/M===",
        "the series, not the occurrence"
    );
    let patched: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .map(|r| r.url)
        .collect();
    assert_eq!(patched, vec![format!("{GRAPH}/me/events/IMM-M")]);
}

/// A virtual appointment whose guest was corrected since the first try:
/// neither the update nor the patch can change its guests, so it may name
/// the other guest: MAY_EXIST, nothing sent (Codex on #1080).
#[tokio::test]
async fn a_virtual_appointments_guest_changed_since_may_exist() {
    let server = MockServer::start();
    let client = web(&server);
    made_already_with(&server, made_event("IMM-1"));
    let mut f = form_with_ann();
    let guest = |mail: &str| FormGuest {
        display_name: "Guest".into(),
        email_address: mail.into(),
    };
    if let Some(first) = f.first_try.as_mut() {
        first.guests = vec![guest("gest@example.test")];
    }
    f.guests = vec![guest("guest@example.test")];
    let e = schedule(&client, &f, &me()).await.unwrap_err();
    assert!(may_exist(&e), "{e:#}");
    assert!(updates_sent(&server).is_empty());
    assert!(server.requests().iter().all(|r| r.method != "PATCH"));
    // The same guest as the first try: made, nothing to send.
    let mut f = form_with_ann();
    if let Some(first) = f.first_try.as_mut() {
        first.guests = vec![guest("guest@example.test")];
    }
    f.guests = vec![guest("guest@example.test")];
    let made = schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["madeBefore"], true);
    assert!(updates_sent(&server).is_empty());
}
