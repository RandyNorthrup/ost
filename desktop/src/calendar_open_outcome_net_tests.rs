// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A gateway's 502 or 504 after a calendar write was sent (TASK-1174, Codex
//! on #1063): every writer that reads a status itself (Outlook's actions,
//! the answers and proposals sent through Outlook, the middle tier's
//! writes, Teams free's, Outlook's REST and service calls, the attachment
//! upload) gives it as an HttpError, against the engine's local HTTPS test
//! server, and what the desktop shows for it is the open outcome's words
//! (the service didn't answer in time), never "try again" on something that
//! may already be saved.

use super::calendar_logic::{failed_write_shown, refused_words};
use serde_json::{Value, json};
use teams_cli::api::calendar::{
    self as cal, FormAttendee, ForwardTo, Me, MeetingForm, RsvpTarget, TeamEventRef,
};
use teams_cli::api::client::{HttpError, display_error};
use teams_cli::test_support::{self as ts, MockServer, Reply};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const OWA: &str = "https://outlook.office.com/owa/service.svc";
const MAIL: &str = "test.user@example.test";
/// What display_error says for a 504, and what an open outcome shows.
const SLOW: &str = "The service didn't answer in time";
/// The gateway answers each writer is given.
const GATEWAYS: [u16; 2] = [502, 504];

fn me() -> Me {
    Me {
        name: "Test User".into(),
        mail: MAIL.into(),
        mri: format!("8:orgid:{}", ts::ME_OID),
    }
}

fn form() -> MeetingForm {
    MeetingForm {
        subject: "Plan".into(),
        start: "2026-12-01T10:00:00-08:00".into(),
        end: "2026-12-01T10:30:00-08:00".into(),
        time_zone: "PacificSt".into(),
        details_known: true,
        ..Default::default()
    }
}

/// A Teams free account (a personal Microsoft account) on the middle tier.
fn personal(server: &MockServer) -> teams_cli::api::client::TeamsClient {
    let mut c = ts::signed_in_config();
    c.set_identity(teams_cli::identity::AccountIdentity {
        kind: teams_cli::identity::AccountKind::Personal,
        mri: "8:live:.cid.abc123".into(),
        object_id: "00000000-0000-0000-0000-000000abc123".into(),
        tenant_id: None,
        display_name: Some("Pat Personal".into()),
        upn: Some("pat@outlook.test".into()),
    });
    server.sign_in_with(c)
}

/// A work account signed in through Teams web (Outlook's actions work),
/// its mailbox in Pacific time.
fn web(server: &MockServer) -> teams_cli::api::client::TeamsClient {
    server.mint_tokens();
    let client = server.sign_in_with(ts::signed_in_web_config());
    server.json(
        "GET",
        &format!("{GRAPH}/me/mailboxSettings/timeZone"),
        200,
        json!({"value": "Pacific Standard Time"}),
    );
    client
}

/// The status the writer's error carries.
fn status_of(what: &str, e: &anyhow::Error) -> u16 {
    e.chain()
        .find_map(|c| c.downcast_ref::<HttpError>())
        .unwrap_or_else(|| panic!("{what}: no HttpError in '{e:#}'"))
        .status
}

/// A calendar write's failure as the desktop shows it: the open outcome's
/// words, no status code, no "try again".
fn shown_as_open(op: &str, args: &Value, status: u16, e: &anyhow::Error) {
    assert_eq!(status_of(op, e), status, "{op}");
    let refused = refused_words(op, args);
    assert!(!refused.is_empty(), "{op} is a calendar write");
    let (words, open) = failed_write_shown(op, e, refused);
    assert!(open, "{op} {status}: '{words}' isn't an open outcome");
    assert_eq!(words, SLOW, "{op} {status}");
}

/// A write that isn't an event's (settings, groups, attachments) as the
/// desktop shows it (display_error): its status in words, and its old
/// words still its error's text.
fn shown_in_words(what: &str, status: u16, e: &anyhow::Error, old: &str) {
    assert_eq!(status_of(what, e), status, "{what}");
    assert!(format!("{e:#}").contains(old), "{what}: '{e}'");
    let words = display_error(e, 200);
    let want = if status == 504 {
        SLOW.to_string()
    } else {
        format!("The service had a problem (HTTP {status})")
    };
    assert_eq!(words, want, "{what}");
}

#[tokio::test]
async fn an_event_update_through_outlook() {
    for status in GATEWAYS {
        let server = MockServer::start();
        let client = web(&server);
        server.json(
            "GET",
            &format!("{GRAPH}/me/events/EV1?"),
            200,
            json!({"subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "singleInstance",
                   "start": {"dateTime": "2026-12-01T18:00:00.0000000", "timeZone": "UTC"},
                   "end": {"dateTime": "2026-12-01T18:30:00.0000000", "timeZone": "UTC"},
                   "location": {"displayName": ""}, "attendees": []}),
        );
        server.on(
            "POST",
            &format!("{OWA}?action=UpdateCalendarEvent"),
            move |_| Reply::text(status, "<html>gateway</html>"),
        );
        let e = cal::send_event_update(&client, "EV1", &form())
            .await
            .unwrap_err();
        assert!(
            format!("{e:#}").contains(&format!("UpdateCalendarEvent: {status}")),
            "{e:#}"
        );
        shown_as_open("update", &json!({"form": {"subject": "Plan"}}), status, &e);
    }
}

#[tokio::test]
async fn an_event_form_save_through_outlook() {
    for status in GATEWAYS {
        let server = MockServer::start();
        let _client = web(&server);
        server.on(
            "POST",
            &format!("{OWA}?action=UpdateCalendarEvent"),
            move |_| Reply::status(status),
        );
        let field = teams_cli::api::event_form::set_field(
            "InboxReminders",
            teams_cli::api::event_form::inbox_reminders(&[json!({"offset": 60})]),
        );
        let e = teams_cli::api::event_form::save_now("EV1", vec![field])
            .await
            .unwrap_err();
        shown_as_open("emailReminders", &json!({"id": "EV1"}), status, &e);
    }
}

/// An answer the middle tier refused goes through Outlook: a gateway's
/// answer there is open too (Outlook may have sent it to the organizer).
#[tokio::test]
async fn an_answer_through_outlook() {
    for status in GATEWAYS {
        let server = MockServer::start();
        let client = web(&server);
        server.on("PUT", &format!("{MT}/v2.0/me/calendars/events/"), |_| {
            Reply::text(400, r#"{"errorCode":"BadRequest"}"#)
        });
        server.on(
            "POST",
            &format!("{OWA}?action=RespondToCalendarEvent"),
            move |_| Reply::status(status),
        );
        let ev = RsvpTarget {
            id: "AAkA-b_c".into(),
            ical_uid: "040000008200E00074C5B7101A82E008".into(),
            event_type: "singleInstance".into(),
            start_utc: "2026-12-01T18:00:00Z".into(),
        };
        let e = cal::respond(&client, &ev, "Accept", true, "")
            .await
            .unwrap_err();
        assert!(
            format!("{e:#}").contains(&format!("RespondToCalendarEvent: {status}")),
            "{e:#}"
        );
        shown_as_open("respond", &json!({"response": "Accept"}), status, &e);
    }
}

#[tokio::test]
async fn a_proposal_through_outlook() {
    for status in GATEWAYS {
        let server = MockServer::start();
        let client = web(&server);
        server.on(
            "POST",
            &format!("{OWA}?action=RespondToCalendarEvent"),
            move |_| Reply::status(status),
        );
        let ev = RsvpTarget {
            id: "AAkA-b_c".into(),
            ..Default::default()
        };
        let e = cal::propose_new_time(
            &client,
            &ev,
            "Decline",
            "2026-12-01T10:00:00-08:00",
            "2026-12-01T11:00:00-08:00",
            true,
            "",
        )
        .await
        .unwrap_err();
        // (Graph doesn't send the same proposal a second time.)
        assert!(
            server
                .requests_to(&format!("{GRAPH}/me/events/"))
                .iter()
                .all(|r| r.method != "POST"),
            "Graph sent the proposal again after a {status}"
        );
        shown_as_open("propose", &json!({"response": "Decline"}), status, &e);
    }
}

/// The middle tier's answer (Teams' own calendar service): a gateway's
/// answer is no definite no, so Outlook doesn't answer a second time.
#[tokio::test]
async fn an_answer_through_teams_calendar_service() {
    for status in GATEWAYS {
        let server = MockServer::start();
        let client = web(&server);
        server.on(
            "PUT",
            &format!("{MT}/v2.0/me/calendars/events/"),
            move |_| Reply::status(status),
        );
        let ev = RsvpTarget {
            id: "E1".into(),
            ical_uid: "040000008200E00074C5B7101A82E008".into(),
            event_type: "occurrence".into(),
            start_utc: "2026-12-01T18:00:00Z".into(),
        };
        let e = cal::respond(&client, &ev, "Accept", true, "")
            .await
            .unwrap_err();
        assert!(
            server
                .requests_to(&format!("{OWA}?action=RespondToCalendarEvent"))
                .is_empty(),
            "Outlook answered again after a {status}"
        );
        shown_as_open("respond", &json!({"response": "Accept"}), status, &e);
    }
}

#[tokio::test]
async fn a_meetings_update_through_the_middle_tier() {
    for status in GATEWAYS {
        let server = MockServer::start();
        server.mint_tokens();
        let client = server.sign_in();
        server.json(
            "POST",
            &format!("{GRAPH}/me/translateExchangeIds"),
            200,
            json!({"value": [{"targetId": "AAMk/rest+id="}]}),
        );
        server.json(
            "GET",
            &format!("{GRAPH}/me/events/IMMUTABLE-1?"),
            200,
            json!({"attendees": []}),
        );
        server.on(
            "PUT",
            &format!("{MT}/v2.0/me/calendars/events/"),
            move |_| Reply::status(status),
        );
        let e = cal::update_meeting(&client, "IMMUTABLE-1", &form(), &me(), "", "")
            .await
            .unwrap_err();
        assert!(format!("{e:#}").contains(&format!("{status}")), "{e}");
        shown_as_open("update", &json!({}), status, &e);
    }
}

#[tokio::test]
async fn a_channel_meetings_update() {
    for status in GATEWAYS {
        let server = MockServer::start();
        server.mint_tokens();
        let client = server.sign_in();
        server.json(
            "GET",
            &format!("{GRAPH}/groups/0a1b-2c?"),
            200,
            json!({"mail": "team@x.test"}),
        );
        server.json(
            "GET",
            &format!("{MT}/v2.0/groups/smtp:team@x.test/calendars/events/iCalUId/"),
            200,
            json!({"value": {"subject": "Old", "startTime": "2026-11-03T10:00:00-08:00",
            "skypeTeamsMeetingUrl": "https://teams.microsoft.com/l/meetup-join/x",
            "location": "Microsoft Teams Meeting", "showAs": "Busy",
            "attendees": [
                {"type": "Organizer", "address": "team@x.test"},
                {"type": "Required", "address": MAIL, "name": "Me"},
                {"type": "Required", "address": "ann@x.test", "name": "Ann", "response": "Accept"}
            ]}}),
        );
        server.on("PUT", &format!("{MT}/v2.0/groups/"), move |_| {
            Reply::status(status)
        });
        let mut f = form();
        f.online = true;
        f.attendees = vec![FormAttendee {
            address: "ann@x.test".into(),
            ..Default::default()
        }];
        let team_event = TeamEventRef {
            team_id: "0a1b-2c".into(),
            ical_uid: "ABCDEF01".into(),
            start_utc: "2026-12-01T18:00:00.0000000Z".into(),
            event_type: "occurrence".into(),
            ..Default::default()
        };
        let e = cal::update_team_meeting(&client, &team_event, &f, &me())
            .await
            .unwrap_err();
        shown_as_open("update", &json!({}), status, &e);
    }
}

#[tokio::test]
async fn a_forward() {
    for status in GATEWAYS {
        let server = MockServer::start();
        server.mint_tokens();
        let client = server.sign_in();
        server.json(
            "POST",
            &format!("{GRAPH}/me/translateExchangeIds"),
            200,
            json!({"value": [{"targetId": "REST/1"}]}),
        );
        server.on("POST", &format!("{MT}/v2.0/"), move |_| {
            Reply::status(status)
        });
        let people = [ForwardTo {
            address: "ann@x.test".into(),
            name: String::new(),
        }];
        let e = cal::forward_meeting(&client, "", "IMM1", &people, "")
            .await
            .unwrap_err();
        assert!(
            format!("{e:#}").contains("Couldn't forward the meeting"),
            "{e}"
        );
        shown_as_open("forward", &json!({}), status, &e);
    }
}

/// Teams free's writes: cancel, remove, edit, the tile menu's settings and
/// an answer.
#[tokio::test]
async fn a_personal_accounts_writes() {
    for status in GATEWAYS {
        let server = MockServer::start();
        let client = personal(&server);
        server.json(
            "GET",
            &format!("{MT}/v2.0/me/calendars/events/O1"),
            200,
            json!({"objectId": "O1", "subject": "Call", "showAs": "Busy", "isPrivate": false,
                   "startTime": "2026-12-08T18:00:00+00:00", "attendees": []}),
        );
        server.on(
            "DELETE",
            &format!("{MT}/v2.0/me/calendars/events/"),
            move |_| Reply::status(status),
        );
        server.on("PUT", &format!("{MT}/v2.0/me/calendars/"), move |_| {
            Reply::status(status)
        });
        let e = cal::delete_event(&client, "O1").await.unwrap_err();
        assert!(
            format!("{e:#}").contains("The meeting wasn't cancelled"),
            "{e}"
        );
        shown_as_open("cancel", &json!({"event": {"subject": "Call"}}), status, &e);

        let e = cal::personal_remove_from_calendar(&client, "O1")
            .await
            .unwrap_err();
        assert!(format!("{e:#}").contains("The event wasn't removed"), "{e}");
        shown_as_open("personalRemove", &json!({}), status, &e);

        let e = cal::send_event_update(&client, "O1", &form())
            .await
            .unwrap_err();
        assert!(format!("{e:#}").contains("The event wasn't updated"), "{e}");
        shown_as_open("update", &json!({}), status, &e);

        let e = cal::patch_event(&client, "O1", &json!({"showAs": "busy"}))
            .await
            .unwrap_err();
        assert!(format!("{e:#}").contains("The event wasn't updated"), "{e}");
        shown_as_open("patchEvent", &json!({}), status, &e);

        let ev = RsvpTarget {
            id: "O1".into(),
            ..Default::default()
        };
        let e = cal::respond(&client, &ev, "Accept", true, "")
            .await
            .unwrap_err();
        assert!(
            format!("{e:#}").contains("Your response wasn't sent"),
            "{e}"
        );
        shown_as_open("respond", &json!({"response": "Accept"}), status, &e);
    }
}

/// The writes that aren't an event's: a calendar's place (Outlook's REST),
/// a calendar setting (Outlook's service) and an attachment's upload.
#[tokio::test]
async fn outlooks_other_writes() {
    for status in GATEWAYS {
        let server = MockServer::start();
        let _client = web(&server);
        server.on(
            "POST",
            "https://outlook.office.com/api/v2.0/me/calendars/",
            move |_| Reply::text(status, "gateway"),
        );
        let e = cal::calendar_group_action("moveCalendar", &json!({"id": "Cal1"}))
            .await
            .unwrap_err();
        shown_in_words(
            "moveCalendar",
            status,
            &e,
            &format!("Outlook said {status}"),
        );

        server.on("POST", "https://outlook.office.com/ows/", move |_| {
            Reply::status(status)
        });
        let e = cal::ows(reqwest::Method::POST, "ows/v1/x", Some(&json!({})))
            .await
            .unwrap_err();
        shown_in_words("ows", status, &e, &format!("POST ows/v1/x: {status}"));

        server.on(
            "POST",
            &format!("{OWA}/CreateAttachmentFromLocalFile"),
            move |_| Reply::status(status),
        );
        let dir = std::env::temp_dir().join(format!(
            "ost-open-outcome-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("notes.txt");
        std::fs::write(&path, b"hello").unwrap();
        let e = teams_cli::api::event_form::attach_file("EV1", &path)
            .await
            .unwrap_err();
        let _ = std::fs::remove_dir_all(&dir);
        shown_in_words(
            "attachFile",
            status,
            &e,
            &format!("CreateAttachmentFromLocalFile: {status}"),
        );
    }
}

/// A new meeting's create with no clear answer (TASK-1213): what the form
/// says.
fn shown_as_maybe_made(e: &anyhow::Error, what: &str) {
    let refused = refused_words("schedule", &json!({"form": {"subject": "Plan"}}));
    let (words, open) = failed_write_shown("schedule", e, refused);
    assert!(open, "{what}: '{words}' isn't an open outcome");
    assert_eq!(words, cal::MAY_EXIST, "{what}");
    // (Its next Save is no first try: the meeting may be there.)
    assert!(
        cal::create_maybe_made(e) && !cal::create_refused(e),
        "{what}"
    );
    assert!(!cal::may_exist(e), "{what}: keeps its TransactionId");
}

/// A new meeting's form for your own calendar, another of yours, or a
/// channel.
fn new_meeting(kind: &str) -> MeetingForm {
    let mut f = form();
    f.transaction_id = "11-22-33-44-55".into();
    match kind {
        "own" => f.online = false,
        "other calendar" => f.calendar_id = "AAMk-cal_2".into(),
        "channel" => {
            f.channel = Some(cal::FormChannel {
                team_id: "0a1b-2c".into(),
                channel_id: "19:chan@thread.tacv2".into(),
                ..Default::default()
            });
        }
        _ => panic!("no such kind of meeting: {kind}"),
    }
    f
}

// TASK-1213: a new meeting's create whose answer never came may have made
// it, and the service makes a second one for the same TransactionId (read
// live 2026-12-28: a plain success, another event), so the form says that
// the meeting may exist and to look first, never just "Please try again":
// the middle tier's create, a channel meeting's, Graph's in another
// calendar, after a gateway's 502 or 504 and a server error with no answer
// of the service's own.
#[tokio::test]
async fn a_new_meetings_create_with_no_clear_answer_says_it_may_exist() {
    for status in GATEWAYS.into_iter().chain([500]) {
        for kind in ["own", "other calendar", "channel"] {
            let what = format!("{kind} {status}");
            let server = MockServer::start();
            server.mint_tokens();
            let client = server.sign_in();
            server.json(
                "GET",
                &format!("{GRAPH}/groups/0a1b-2c?"),
                200,
                json!({"mail": "team@x.test"}),
            );
            for to in [
                format!("{MT}/v2.0/me/calendars/default/events"),
                format!("{MT}/v2.0/groups/"),
                format!("{GRAPH}/me/calendars/"),
            ] {
                server.on("POST", &to, move |_| {
                    Reply::text(status, "<html>Bad</html>")
                });
            }
            let e = cal::schedule(&client, &new_meeting(kind), &me())
                .await
                .unwrap_err();
            assert_eq!(status_of("schedule", &e), status, "{what}");
            shown_as_maybe_made(&e, &what);
        }
    }
}

// The service's own no to a create is a refusal, a 500 that names its error
// and a 503 (refused before the work) too, and so is no answer to what is
// asked before the create (the Teams meeting): no event was made, so the
// form says Teams' words and its next Save is a first try.
#[tokio::test]
async fn a_new_meeting_that_was_not_made_can_be_tried_again() {
    let teams = "We could not schedule this meeting. Please try again.";
    let refused = refused_words("schedule", &json!({"form": {"subject": "Plan"}}));
    assert_eq!(refused, teams);
    let events = format!("{MT}/v2.0/me/calendars/default/events");
    let meeting = format!("{MT}/beta/me/calendarEvents/privateMeeting/schedulingService/create");
    let named = json!({"errorCode": "ErrorInternalServerError"});
    for (what, to, answer) in [
        ("500 named", &events, Reply::json(500, named)),
        ("503", &events, Reply::text(503, "")),
        ("before it, 504", &meeting, Reply::text(504, "")),
        ("before it, 500", &meeting, Reply::text(500, "")),
    ] {
        let server = MockServer::start();
        server.mint_tokens();
        let client = server.sign_in();
        server.json("POST", &meeting, 200, json!({"value": {}}));
        server.sequence("POST", to, vec![answer]);
        let mut f = form();
        f.online = true;
        let e = cal::schedule(&client, &f, &me()).await.unwrap_err();
        let (words, open) = failed_write_shown("schedule", &e, refused.clone());
        assert!(!open, "{what}: '{e:#}' taken as open");
        assert_eq!(words, teams, "{what}");
        assert!(cal::create_refused(&e), "{what}");
    }
}

// TASK-1213: a meeting the service says was made but that can't be read
// back may exist: the form says so (and stays open), and its next Save is a
// new create with a new id, which makes it.
#[tokio::test]
async fn a_meeting_that_may_exist_says_so_and_the_next_save_makes_it() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let mut f = form();
    f.transaction_id = "11-22-33-44-55".into();
    let args = json!({"form": {"subject": "Plan", "transactionId": f.transaction_id}});
    server.on(
        "POST",
        &format!("{MT}/v2.0/me/calendars/default/events"),
        |r| {
            if r.json()["calendarEvent"]["TransactionId"] == "11-22-33-44-55" {
                Reply::json(400, json!({"errorCode": "ErrorDuplicateTransactionId"}))
            } else {
                Reply::json(200, json!({"value": {"objectId": "OBJ-NEW"}}))
            }
        },
    );
    // (Not found in the calendar.)
    server.json(
        "GET",
        &format!("{GRAPH}/me/calendarView?"),
        200,
        json!({"value": []}),
    );
    let e = cal::schedule(&client, &f, &me()).await.unwrap_err();
    assert!(cal::may_exist(&e), "{e:#}");
    let refused = refused_words("schedule", &args);
    let (words, open) = failed_write_shown("schedule", &e, refused);
    assert!(!open);
    assert_eq!(words, cal::MAY_EXIST);
    // The form's next Save: a new id (MeetingForm.renewTransactionId).
    f.transaction_id = "66-77-88-99-10".into();
    let made = cal::schedule(&client, &f, &me()).await.unwrap();
    assert_eq!(made["objectId"], "OBJ-NEW");
    let ids: Vec<Value> = server
        .requests_to(&format!("{MT}/v2.0/me/calendars/default/events"))
        .into_iter()
        .map(|r| r.json()["calendarEvent"]["TransactionId"].clone())
        .collect();
    assert_eq!(ids, vec![json!("11-22-33-44-55"), json!("66-77-88-99-10")]);
}
