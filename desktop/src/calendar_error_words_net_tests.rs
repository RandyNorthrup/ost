// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! TASK-1214: a calendar write the service refused with an error code that
//! Teams 26334's calendar error map knows shows Teams' sentence for that
//! code (and Teams' title where Teams gives one), from each service's
//! answer as it sends it: the middle tier's `errorCode`, Graph's
//! `error.code`, Outlook's `ResponseCode` (an answered 200 whose message
//! says Error). The codes a person can get through OST's writes: not found
//! (an event deleted since the calendar was read), cancelled (an answer to
//! a meeting cancelled since), quota (a full mailbox) and Outlook's
//! overload (ApplicationThrottled).

use super::calendar_logic::{failed_write_shown, refusal_title, refused_words};
use serde_json::{Value, json};
use teams_cli::api::calendar::{self as cal, Me, MeetingForm, RsvpTarget};
use teams_cli::test_support::{self as ts, MockServer, Reply};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const OWA: &str = "https://outlook.office.com/owa/service.svc";

const NOT_FOUND: &str =
    "This meeting is no longer available, or you don't have permission to view it.";
const CANCELLED: &str = "This event has been canceled.";
const QUOTA: &str = "Due to limited storage, this meeting could not be updated. Contact your IT admin to resolve this.";
const OVERLOAD: &str =
    "This request couldn't be completed due to a temporary system overload. Please try again.";

fn me() -> Me {
    Me {
        name: "Test User".into(),
        mail: "test.user@example.test".into(),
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

/// A work account signed in through Teams web (Outlook's actions work).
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

/// Outlook's answered no: a 200 whose first response message says Error,
/// with `code`.
fn outlook_no(code: &str) -> Reply {
    Reply::json(
        200,
        json!({"Body": {"ResponseMessages": {"Items": [{
            "__type": "UpdateItemResponseMessage:#Exchange",
            "ResponseClass": "Error", "ResponseCode": code,
            "MessageText": "The operation couldn't be done.", "MessageKey": code}]}}}),
    )
}

/// Outlook's own no to an answer (RespondToCalendarEvent): its class and
/// code in the answer's Body, as owa_action reads a refused action (the
/// answer to an RSVP has no ResponseMessages list to read; a refused one
/// had its code and text there, live 2026-12-31).
fn outlook_answer_no(code: &str) -> Reply {
    Reply::json(
        200,
        json!({"Body": {"ResponseClass": "Error", "ResponseCode": code,
            "MessageText": "The operation couldn't be done."}}),
    )
}

/// An event Graph reads, for an update through Outlook.
fn event(server: &MockServer, id: &str) {
    server.json(
        "GET",
        &format!("{GRAPH}/me/events/{id}?"),
        200,
        json!({"subject": "Plan", "isAllDay": false, "showAs": "busy", "type": "singleInstance",
               "start": {"dateTime": "2026-12-01T18:00:00.0000000", "timeZone": "UTC"},
               "end": {"dateTime": "2026-12-01T18:30:00.0000000", "timeZone": "UTC"},
               "location": {"displayName": ""}, "attendees": []}),
    );
}

/// The failure as the desktop shows it: refused (not an open outcome), in
/// `want`, with `title` (Teams' error dialog title) or none.
fn shown(op: &str, args: &Value, e: &anyhow::Error, want: &str, title: Option<&str>) {
    let (words, open) = failed_write_shown(op, e, refused_words(op, args));
    assert!(!open, "{op}: '{e:#}' taken as open");
    assert_eq!(words, want, "{op}: '{e:#}'");
    assert_eq!(refusal_title(e).as_deref(), title, "{op}: '{e:#}'");
}

/// Not found: Graph's `error.code` (the event read before Outlook's
/// update), Outlook's ResponseCode (its update), the middle tier's
/// `errorCode` (its update of a meeting).
#[tokio::test]
async fn an_event_deleted_since_says_teams_not_found_sentence() {
    let server = MockServer::start();
    let client = web(&server);
    server.json(
        "GET",
        &format!("{GRAPH}/me/events/GONE?"),
        404,
        json!({"error": {"code": "ErrorItemNotFound", "message": "The specified object was not found in the store."}}),
    );
    let e = cal::send_event_update(&client, "GONE", &form())
        .await
        .unwrap_err();
    shown(
        "update",
        &json!({"form": {"subject": "Plan"}}),
        &e,
        NOT_FOUND,
        None,
    );

    event(&server, "EV1");
    server.on("POST", &format!("{OWA}?action=UpdateCalendarEvent"), |_| {
        outlook_no("ErrorItemNotFound")
    });
    let mut f = form();
    f.subject = "Plan B".into();
    let e = cal::send_event_update(&client, "EV1", &f)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("ErrorItemNotFound"), "{e:#}");
    shown(
        "update",
        &json!({"form": {"subject": "Plan B"}}),
        &e,
        NOT_FOUND,
        None,
    );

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
    server.on("PUT", &format!("{MT}/v2.0/me/calendars/events/"), |_| {
        Reply::json(
            404,
            json!({"errorCode": "CalendarEventNotFound", "message": "Event not found."}),
        )
    });
    let e = cal::update_meeting(&client, "IMMUTABLE-1", &form(), &me(), "", "")
        .await
        .unwrap_err();
    shown("update", &json!({}), &e, NOT_FOUND, None);
}

/// Cancelled: an answer to a meeting cancelled since, Outlook's
/// ResponseCode (a work account's answer goes on to Outlook after the
/// middle tier's no) and the middle tier's `errorCode` (a personal
/// account's).
#[tokio::test]
async fn an_answer_to_a_meeting_cancelled_since_says_teams_cancelled_sentence() {
    let server = MockServer::start();
    let client = web(&server);
    server.on("PUT", &format!("{MT}/v2.0/me/calendars/events/"), |_| {
        Reply::text(400, r#"{"errorCode":"BadRequest"}"#)
    });
    server.on(
        "POST",
        &format!("{OWA}?action=RespondToCalendarEvent"),
        |_| outlook_answer_no("ErrorCalendarIsCancelledForAccept"),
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
    shown(
        "respond",
        &json!({"response": "Accept"}),
        &e,
        CANCELLED,
        None,
    );

    let server = MockServer::start();
    let client = personal(&server);
    server.on("PUT", &format!("{MT}/v2.0/me/calendars/"), |_| {
        Reply::json(
            400,
            json!({"errorCode": "ErrorCalendarIsCancelledForTentative", "message": "The meeting is cancelled."}),
        )
    });
    let ev = RsvpTarget {
        id: "O1".into(),
        ..Default::default()
    };
    let e = cal::respond(&client, &ev, "Tentative", true, "")
        .await
        .unwrap_err();
    shown(
        "respond",
        &json!({"response": "Tentative"}),
        &e,
        CANCELLED,
        None,
    );
}

/// The refusals Microsoft really gave an answer to a meeting cancelled since
/// the calendar was read (live 2026-12-31, Accept and Tentative as a guest):
/// its general code from both, first Teams' calendar service.
fn refused_in_general(server: &MockServer) {
    server.on("PUT", &format!("{MT}/v2.0/me/calendars/events/"), |_| {
        Reply::json(
            400,
            json!({"errorCode": "ErrorInvalidRequest", "message": "Failed to execute Office365 backend request RespondCalendarEventRequest_User. Request Method: POST, Response Status Code: BadRequest, Response Error Code: ErrorInvalidRequest, Response Error Message: Your request can't be completed. You can't respond to a meeting that's been canceled."}),
        )
    });
    server.on(
        "POST",
        &format!("{OWA}?action=RespondToCalendarEvent"),
        |_| {
            Reply::json(
                200,
                json!({"Body": {"ResponseClass": "Error", "ResponseCode": "ErrorInvalidRequest",
                    "MessageText": "The request is invalid., Your request can't be completed. You can't respond to a meeting that's been canceled."}}),
            )
        },
    );
}

/// That general refusal says "This event has been canceled." only when the
/// meeting, read once more, is cancelled; else, and when the read fails, the
/// answer's own sentence stays, whatever Microsoft's text says. (Decline
/// wasn't tried live.)
#[tokio::test]
async fn a_general_refusal_of_an_answer_goes_by_the_meeting_itself() {
    let ev = RsvpTarget {
        id: "AAkA-b_c".into(),
        ical_uid: "040000008200E00074C5B7101A82E008".into(),
        event_type: "singleInstance".into(),
        start_utc: "2026-12-01T18:00:00Z".into(),
    };
    let one = format!("{GRAPH}/me/events/AAkA-b_c?$select=isCancelled");
    for response in ["Accept", "Tentative", "Decline"] {
        let args = json!({"response": response, "subject": "Plan"});
        let own = refused_words("respond", &args);
        assert_ne!(own, CANCELLED);
        for (status, read, want) in [
            (200, json!({"isCancelled": true}), CANCELLED),
            (200, json!({"isCancelled": false}), own.as_str()),
            (200, json!({}), own.as_str()),
            (
                404,
                json!({"error": {"code": "ErrorItemNotFound"}}),
                own.as_str(),
            ),
            (500, json!({}), own.as_str()),
        ] {
            let server = MockServer::start();
            let client = web(&server);
            refused_in_general(&server);
            server.json("GET", &one, status, read.clone());
            let e = cal::respond(&client, &ev, response, true, "")
                .await
                .unwrap_err();
            let what = format!("{response}, read {status} {read}");
            shown("respond", &args, &e, want, None);
            assert_eq!(cal::meeting_cancelled(&e), want == CANCELLED, "{what}");
            assert_eq!(server.requests_to(&one).len(), 1, "one read: {what}");
        }
    }

    // Signed in with a device code: Teams' calendar service alone answers.
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    refused_in_general(&server);
    server.json("GET", &one, 200, json!({"isCancelled": true}));
    let e = cal::respond(&client, &ev, "Accept", true, "")
        .await
        .unwrap_err();
    shown(
        "respond",
        &json!({"response": "Accept"}),
        &e,
        CANCELLED,
        None,
    );

    // A personal account's event is read where its calendar is.
    let server = MockServer::start();
    let client = personal(&server);
    refused_in_general(&server);
    server.json(
        "GET",
        &format!("{MT}/v2.0/me/calendars/events/O1"),
        200,
        json!({"value": {"isCancelled": true}}),
    );
    let ev = RsvpTarget {
        id: "O1".into(),
        ..Default::default()
    };
    let e = cal::respond(&client, &ev, "Decline", true, "")
        .await
        .unwrap_err();
    shown(
        "respond",
        &json!({"response": "Decline"}),
        &e,
        CANCELLED,
        None,
    );
}

/// Another refusal isn't looked into: no read of the meeting.
#[tokio::test]
async fn another_refusal_of_an_answer_reads_nothing_more() {
    let server = MockServer::start();
    let client = web(&server);
    server.on("PUT", &format!("{MT}/v2.0/me/calendars/events/"), |_| {
        Reply::text(400, r#"{"errorCode":"ErrorInvalidRequest"}"#)
    });
    server.on(
        "POST",
        &format!("{OWA}?action=RespondToCalendarEvent"),
        |_| outlook_answer_no("ErrorAccessDenied"),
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
    assert!(!cal::meeting_cancelled(&e));
    assert!(
        server
            .requests_to(&format!("{GRAPH}/me/events/"))
            .is_empty()
    );
}

/// A full mailbox: the middle tier's create (`errorCode`), Graph's patch
/// (`error.code`) and Outlook's update (ResponseCode), titled "Limited
/// storage" as Teams' dialog is.
#[tokio::test]
async fn a_full_mailbox_says_teams_quota_sentence_titled_limited_storage() {
    let server = MockServer::start();
    let client = web(&server);
    server.on(
        "POST",
        &format!("{MT}/v2.0/me/calendars/default/events"),
        |_| {
            Reply::json(
                507,
                json!({"errorCode": "ErrorQuotaExceeded", "message": "The mailbox is full."}),
            )
        },
    );
    let e = cal::schedule(&client, &form(), &me()).await.unwrap_err();
    shown(
        "schedule",
        &json!({"form": {"subject": "Plan"}}),
        &e,
        QUOTA,
        Some("Limited storage"),
    );

    server.json(
        "PATCH",
        &format!("{GRAPH}/me/events/EV1"),
        403,
        json!({"error": {"code": "ErrorQuotaExceeded", "message": "The mailbox is full."}}),
    );
    let e = cal::patch_event(&client, "EV1", &json!({"categories": ["Red category"]}))
        .await
        .unwrap_err();
    shown("patchEvent", &json!({}), &e, QUOTA, Some("Limited storage"));

    event(&server, "EV2");
    server.on("POST", &format!("{OWA}?action=UpdateCalendarEvent"), |_| {
        outlook_no("ErrorQuotaExceeded")
    });
    let mut f = form();
    f.subject = "Plan B".into();
    let e = cal::send_event_update(&client, "EV2", &f)
        .await
        .unwrap_err();
    shown(
        "update",
        &json!({"form": {"subject": "Plan B"}}),
        &e,
        QUOTA,
        Some("Limited storage"),
    );
}

/// Outlook asked to wait (ApplicationThrottled): Teams' overload sentence,
/// titled "System overload"; and a code Teams' map doesn't know keeps the
/// action's own sentence, with no title.
#[tokio::test]
async fn an_overload_is_titled_and_an_unknown_code_keeps_the_actions_words() {
    let server = MockServer::start();
    let client = web(&server);
    server.json(
        "PATCH",
        &format!("{GRAPH}/me/events/EV1"),
        429,
        json!({"error": {"code": "ApplicationThrottled", "message": "Application is over its MailboxConcurrency limit."}}),
    );
    let e = cal::patch_event(&client, "EV1", &json!({"showAs": "busy"}))
        .await
        .unwrap_err();
    shown(
        "patchEvent",
        &json!({}),
        &e,
        OVERLOAD,
        Some("System overload"),
    );

    event(&server, "EV2");
    server.on("POST", &format!("{OWA}?action=UpdateCalendarEvent"), |_| {
        outlook_no("ErrorAccessDenied")
    });
    let mut f = form();
    f.subject = "Plan B".into();
    let e = cal::send_event_update(&client, "EV2", &f)
        .await
        .unwrap_err();
    let args = json!({"form": {"subject": "Plan B"}});
    shown("update", &args, &e, &refused_words("update", &args), None);
}
