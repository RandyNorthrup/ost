// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Calendar domain's decisions, apart from its Qt glue
//! (backend_calendar.rs), so they're unit-tested.

use std::collections::HashMap;

use serde_json::{Value, json};
use teams_cli::api::{calendar, client::TeamsClient};

use super::tr;

/// Take a calendar action's `_from` (the calendar that asked: a Calendar
/// window's key, none for the main window's) out of its args.
pub(crate) fn take_from(args: &mut Value) -> String {
    args.as_object_mut()
        .and_then(|o| o.remove("_from"))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// A channel meeting's update, in its team's calendar; `args` as the page
/// sends them: {icalUid, startUtc, endUtc, eventType, seriesMasterId,
/// calendar}, the times those of the event it opened.
pub(crate) async fn update_channel_meeting(
    client: &TeamsClient,
    args: &Value,
    team_id: &str,
    form: &calendar::MeetingForm,
    me: &calendar::Me,
) -> anyhow::Result<()> {
    let s = |k: &str| args[k].as_str().unwrap_or_default().to_string();
    // (Teams' team events edit one event or the series.)
    if form.scope == "following" {
        return Err(calendar::for_the_person(
            "A channel meeting's series is edited as a whole or one event at a time",
        ));
    }
    let mut team_event = calendar::TeamEventRef {
        team_id: team_id.to_string(),
        ical_uid: s("icalUid"),
        start_utc: s("startUtc"),
        event_type: s("eventType"),
        opened_start: s("startUtc"),
        opened_end: s("endUtc"),
    };
    // Edit series: the series master (its iCalUId and start; in its
    // team's calendar for a page read from there).
    if form.scope == "series"
        && let Some(master) = args["seriesMasterId"]
            .as_str()
            .filter(|m| !m.is_empty() && !m.contains(['/', '?', '#']))
    {
        let path = calendar::event_path_in(&s("calendar"), master)?;
        let v: Value = client
            .graph_get(&format!("{path}?$select=iCalUId,start"))
            .await?
            .json()
            .await?;
        team_event.ical_uid = v["iCalUId"].as_str().unwrap_or_default().to_string();
        team_event.start_utc = v
            .pointer("/start/dateTime")
            .and_then(|t| t.as_str())
            .map(|t| format!("{}Z", t.split('.').next().unwrap_or(t)))
            .unwrap_or_default();
        team_event.event_type = "seriesMaster".into();
    }
    calendar::update_team_meeting(client, &team_event, form, me).await
}

/// A failed action's answer: the meeting it was for, as its success names
/// it, so the page that asked tells its own failure from another
/// meeting's (TASK-1091): a meeting's options by its join link, a personal
/// meeting's by the form's draft and the meeting. Other actions: "".
pub(crate) fn failed_answer(op: &str, args: &Value) -> String {
    match op {
        "eventOptions" | "setEventOptions" | "eventFacilitator" => {
            json!({ "joinUrl": args["joinUrl"].as_str().unwrap_or_default() }).to_string()
        }
        "personalMeetingOptions" | "setPersonalMeetingOptions" => {
            let meeting = args
                .get("meeting")
                .filter(|m| m.is_object())
                .cloned()
                .unwrap_or(Value::Null);
            json!({ "draft": args["draft"], "meeting": meeting }).to_string()
        }
        _ => String::new(),
    }
}

/// The status line's text while a calendar action runs; "" for an action
/// that shows none.
pub(crate) fn busy_text(op: &str) -> String {
    match op {
        "respond" => tr("Sending your response…"),
        "addToMyCalendar" => tr("Adding to your calendar…"),
        "schedule" => tr("Scheduling..."),
        "update" => tr("Sending update…"),
        "cancel" => tr("Cancelling…"),
        "forward" => tr("Forwarding…"),
        "propose" => tr("Sending your proposal…"),
        _ => String::new(),
    }
}

/// Whether a finished action changes events: its outcome goes to the
/// status line, and a success loads the shown calendars again.
pub(crate) fn changes_events(op: &str) -> bool {
    [
        "respond",
        "addToMyCalendar",
        "schedule",
        "update",
        "cancel",
        "forward",
        "propose",
        "charm",
        "patchEvent",
        "emailReminders",
        "newCategory",
        "personalRemove",
    ]
    .contains(&op)
}

/// A calendar write the server refused, in words (TASK-1174): what wasn't
/// saved and what the person can do, in Teams' own sentences (its calendar
/// toasts, by their ids), with the meeting's title where the action names
/// one. The status code and the server's answer are the log's
/// (refusal_detail), never the screen's. "" for an action that isn't a
/// write (changes_events).
pub(crate) fn refused_words(op: &str, args: &Value) -> String {
    use teams_cli::i18n::tr_id;
    if !changes_events(op) {
        return String::new();
    }
    // (The title as the call names it, or as its event does: a cancel
    // sends the whole event.)
    let subject = [&args["subject"], &args["event"]["subject"]]
        .into_iter()
        .find_map(|v| v.as_str().map(str::trim).filter(|t| !t.is_empty()))
        .map(str::to_string);
    // (Teams' sentence with the title, else the one without; each a
    // literal tr_id call, so desktop/i18n/l10n.py's gen keys it.)
    let named = |with_title: String, fallback: String| match &subject {
        Some(t) => with_title.replace("%1", t),
        None => fallback,
    };
    let problem = || {
        tr_id(
            "We ran into a problem. Try again later.",
            "calendar:k5sog7tgz",
        )
    };
    match op {
        "schedule" => tr_id(
            "We could not schedule this meeting. Please try again.",
            "calendar:kaodisrb8",
        ),
        "update" => tr_id(
            "We could not update this meeting. Please try again.",
            "calendar:ka2ftpeut",
        ),
        "cancel" => named(
            tr_id(
                "Unable to cancel '%1'. Close and try again.",
                "calendar:k309omxfc",
            ),
            tr_id(
                "Unable to cancel the event. Let’s try again later.",
                "calendar:k4vcgfqgc",
            ),
        ),
        // (A proposed new time is an answer too.)
        "respond" | "propose" => {
            let rsvp = || {
                tr_id(
                    "Couldn’t RSVP to the event. Try again.",
                    "calendar:kcm0f1j96",
                )
            };
            match args["response"].as_str().unwrap_or_default() {
                "Accept" => named(
                    tr_id(
                        "Unable to accept '%1'. Close and try again.",
                        "calendar:k8mdmh17a",
                    ),
                    rsvp(),
                ),
                "Decline" => named(
                    tr_id(
                        "Unable to decline '%1'. Close and try again.",
                        "calendar:kcuyxclkm",
                    ),
                    rsvp(),
                ),
                _ => named(
                    tr_id(
                        "Unable to respond to '%1'. Close and try again.",
                        "calendar:ka9nkhgzu",
                    ),
                    rsvp(),
                ),
            }
        }
        "addToMyCalendar" => named(
            tr_id(
                "Unable to add '%1' to your calendar. Close and try again.",
                "calendar:kaliil4js",
            ),
            problem(),
        ),
        // (Teams' toast for it is its title alone: its body says what to
        // do.)
        "forward" => match &subject {
            Some(t) => format!(
                "{}. {}",
                tr_id("Couldn't forward %1", "calendar:k9vlweia7").replace("%1", t),
                tr_id("Please try again.", "meetingCollaboration:k2yuqgp3f")
            ),
            None => problem(),
        },
        "personalRemove" => named(
            tr_id(
                "Unable to delete '%1'. Close and try again.",
                "calendar:k9gqqupzd",
            ),
            problem(),
        ),
        "newCategory" => tr_id(
            "Unable to update categories for this event",
            "calendar:k2hahmr9o",
        ),
        // (patchEvent, charm, emailReminders: a change saved at once.)
        _ => tr_id("Couldn’t update event. Try again.", "calendar:k7ncith3p"),
    }
}

/// A refused write for the log: the status code and the server's answer
/// (its first 600 characters, on one line), or the error's own words.
pub(crate) fn refusal_detail(e: &anyhow::Error) -> String {
    match e
        .chain()
        .find_map(|c| c.downcast_ref::<teams_cli::api::client::HttpError>())
    {
        Some(h) => {
            let body: String = h
                .body
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(600)
                .collect();
            format!("HTTP {}: {body}", h.status)
        }
        None => teams_cli::api::client::error_detail(e, 600),
    }
}

/// What a write that failed shows (TASK-1174), `refused` being Teams'
/// sentence for it (refused_words):
/// - words OST wrote for the person (api::calendar::ForThePerson, such as
///   KEPT_REPEAT_REFUSED: trying again never helps) as they are;
/// - None when the request may have been made with no answer back (timed
///   out or cut off after it was sent, a gateway's 502 or 504, or a 408),
///   from any service (Outlook's actions, the answers and proposed times
///   sent through it, the middle tier, Graph): the caller
///   keeps today's words for that ("The connection timed out"), since "try
///   again" could make it twice; but a new meeting's create from its form
///   sends the same TransactionId on every try, as Teams' does (TASK-1213),
///   so it says Teams' words ([`failed_write_shown`], [`retry_safe`]);
/// - Teams' sentence for the service's error code where Teams has one
///   ([`teams_error_words`], Teams 26334's calendar error map: by the
///   answer's code, not its status; the middle tier's errorCode, Graph's
///   error.code, Outlook's ResponseCode), such as its overload sentence for
///   ApplicationThrottled;
/// - else `refused`: a status code (an expired sign-in's 401 too, which
///   Teams' map leaves to the action's own sentence) never reaches the
///   screen.
pub(crate) fn refusal_words(e: &anyhow::Error, refused: String) -> Option<String> {
    use teams_cli::api::client::HttpError;
    if let Some(p) = e
        .chain()
        .find_map(|c| c.downcast_ref::<teams_cli::api::calendar::ForThePerson>())
    {
        return Some(p.0.clone());
    }
    if let Some(h) = e.chain().find_map(|c| c.downcast_ref::<HttpError>()) {
        // (408, 502, 504: maybe saved. A 503, with a Retry-After or not, is
        // the service refusing before the work: a refusal like the others.)
        if teams_cli::api::calendar::open_outcome_status(h.status) {
            return None;
        }
        return Some(
            service_code(&h.body)
                .and_then(|c| teams_error_words(&c))
                .unwrap_or(refused),
        );
    }
    // (Outlook's own no, answered: its code kept, TASK-1214.)
    if let Some(o) = e
        .chain()
        .find_map(|c| c.downcast_ref::<teams_cli::api::calendar::OutlookRefused>())
    {
        return Some(teams_error_words(&o.code).unwrap_or(refused));
    }
    match e.chain().find_map(|c| c.downcast_ref::<reqwest::Error>()) {
        // (No connection made: nothing was sent.)
        Some(r) if r.is_connect() => Some(refused),
        Some(_) => None,
        None => Some(refused),
    }
}

/// The words a failed write shows (refusal_words), and whether its
/// outcome is open: then today's words for it (open_outcome_words), or,
/// when trying again can't make it twice (`retry_safe`), the refusal's
/// (Teams' "We could not schedule this meeting. Please try again.").
pub(crate) fn failed_write_shown(
    e: &anyhow::Error,
    refused: String,
    retry_safe: bool,
) -> (String, bool) {
    match refusal_words(e, refused.clone()) {
        Some(w) => (w, false),
        None if retry_safe => (refused, true),
        None => (open_outcome_words(e), true),
    }
}

/// Whether a write can be tried again without making it twice (TASK-1213):
/// a new meeting's create whose form sends its TransactionId (the same on
/// every Save of that form); the service answers a repeat
/// ErrorDuplicateTransactionId, which the create takes as made.
pub(crate) fn retry_safe(op: &str, args: &Value) -> bool {
    op == "schedule"
        && args["form"]["transactionId"]
            .as_str()
            .is_some_and(|t| !t.trim().is_empty())
}

/// An open outcome's words: today's (display_error's), never a status
/// code: a gateway's 502 (and a 408) says what display_error says for a 504
/// ("The service didn't answer in time"), not "(HTTP 502)".
fn open_outcome_words(e: &anyhow::Error) -> String {
    use teams_cli::api::client::{HttpError, display_error};
    let gateway = e
        .chain()
        .filter_map(|c| c.downcast_ref::<HttpError>())
        .any(|h| teams_cli::api::calendar::open_outcome_status(h.status));
    if gateway {
        let slow = HttpError {
            status: 504,
            url: String::new(),
            body: String::new(),
            retry_after: None,
        };
        return display_error(&anyhow::Error::new(slow), 200);
    }
    display_error(e, 200)
}

/// The error code in a service's answer: the middle tier's `errorCode`,
/// Graph's and Outlook's `error.code`.
fn service_code(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    [&v["errorCode"], &v["error"]["code"]]
        .into_iter()
        .find_map(|c| c.as_str().filter(|c| !c.is_empty()).map(str::to_string))
}

/// The error code of a refused write: the service's answer's (an
/// HttpError's body), or Outlook's ResponseCode of an answered no
/// (TASK-1214).
pub(crate) fn refusal_code(e: &anyhow::Error) -> Option<String> {
    use teams_cli::api::client::HttpError;
    e.chain().find_map(|c| {
        c.downcast_ref::<HttpError>()
            .and_then(|h| service_code(&h.body))
            .or_else(|| {
                c.downcast_ref::<teams_cli::api::calendar::OutlookRefused>()
                    .map(|o| o.code.clone())
                    .filter(|c| !c.is_empty())
            })
    })
}

/// Teams' sentence for a calendar error code (Teams 26334's calendar error
/// map, services-io-calendar: code -> calendar string id; English from its
/// en-us locale; TASK-1214). Every code of Teams' map is here, also those
/// OST's own forms don't let happen, so the sentence is Teams' whichever
/// way the service says it; None: the action's own sentence stays.
pub(crate) fn teams_error_words(code: &str) -> Option<String> {
    use teams_cli::i18n::tr_id;
    Some(match code {
        "CalendarEventCreationFailedOccurrenceTimeSpanTooBig" | "ErrorOccurrenceTimeSpanTooBig" => {
            tr_id(
                "Unable to schedule overlapping occurrences. Change how often it occurs and try again.",
                "calendar:kbwotp7mx",
            )
        }
        "CalendarEventEndDateIsEarlierThanStartDate"
        | "ErrorCalendarEndDateIsEarlierThanStartDate" => {
            tr_id("Start time can't be after end time.", "calendar:k1g8wh0kx")
        }
        "CalendarEventNotFound" | "ErrorItemNotFound" => tr_id(
            "This meeting is no longer available, or you don't have permission to view it.",
            "calendar:k61dmt3kj",
        ),
        "CalendarEventNull"
        | "HtmlViewNotPresent"
        | "EmptySchedulingServiceMeetingSettings"
        | "EmptySchedulingServiceEvent" => tr_id(
            "Something went wrong. Edit event to try again.",
            "calendar:k32p9i9fp",
        ),
        "ErrorCalendarIsOrganizerForRsvp"
        | "ErrorCalendarIsOrganizerForAccept"
        | "ErrorCalendarIsOrganizerForDecline"
        | "ErrorCalendarIsOrganizerForTentative" => tr_id(
            "This event is already in your calendar.",
            "calendar:k55thxjs7",
        ),
        "ErrorCalendarIsCancelledForRsvp"
        | "ErrorCalendarIsCancelledForAccept"
        | "ErrorCalendarIsCancelledForDecline"
        | "ErrorCalendarIsCancelledForTentative" => {
            tr_id("This event has been canceled.", "calendar:kbmcmgjy4")
        }
        "ExchangeInvalidLicense" | "ErrorInvalidLicense" => tr_id(
            "Valid license missing for the account, please contact your system admin",
            "calendar:ka21gva15",
        ),
        "ErrorInvalidRecipients" => tr_id(
            "Some attendees won't be able to view the event. Try updating your event under Edit event -> Settings.",
            "calendar:k2jubxkc7",
        ),
        "ErrorNonExistentMailbox" => tr_id(
            "Mailbox not found, please contact your system admin",
            "calendar:k1qqecq8f",
        ),
        "ErrorTimeZone" => tr_id(
            "Time zone not currently supported. Choose a different one to continue.",
            "calendar:k5xdx3d43",
        ),
        "ErrorOccurrenceCrossingBoundary" => tr_id(
            "This time overlaps with future occurrences. Choose a new time to continue.",
            "calendar:k6xnnr99k",
        ),
        "ErrorCalendarIsNotOrganizer" => tr_id(
            "Only the organizer can cancel this event.",
            "calendar:kp7iuy18",
        ),
        "ErrorInSchedulingServiceOutdatedEvent" => tr_id(
            "This event has been changed. Refresh your calendar to get the latest.",
            "calendar:k1cs3sev",
        ),
        "InvalidCancellationMessageFormat" => tr_id(
            "Unable to cancel the event. Let’s try again later.",
            "calendar:k4vcgfqgc",
        ),
        "InvalidConversationId" => tr_id(
            "The conversation related to this event was deleted. Create a new event to continue.",
            "calendar:k7szr09f7",
        ),
        "InvalidExchangeId" | "InvalidICalUid" => {
            tr_id("Couldn’t update event. Try again.", "calendar:k7ncith3p")
        }
        "InvalidMailboxAddress" | "InvalidMailboxAddressOrGuid" => tr_id(
            "Unable to send invite. The email for this team is wrong. Contact your admin to fix.",
            "calendar:k2u2hbo5k",
        ),
        "InvalidMeetingOrganizer" => tr_id(
            "Couldn’t RSVP to the event. Try again.",
            "calendar:kcm0f1j96",
        ),
        "InvalidUpdateMessageFormat" => tr_id(
            "Unable to update the event. Let's try again later.",
            "calendar:k4lgauput",
        ),
        "ErrorQuotaExceeded" | "QuotaExceeded" => tr_id(
            "Due to limited storage, this meeting could not be updated. Contact your IT admin to resolve this.",
            "calendar:kci48hh4p",
        ),
        "ApplicationThrottled" => tr_id(
            "This request couldn't be completed due to a temporary system overload. Please try again.",
            "calendar:k1eyttcbb",
        ),
        _ => return None,
    })
}

/// Teams' title for a refused write, by its code ([`refusal_code`],
/// [`teams_error_title`]); OST's own words for the person have none.
pub(crate) fn refusal_title(e: &anyhow::Error) -> Option<String> {
    if e.chain().any(|c| {
        c.downcast_ref::<teams_cli::api::calendar::ForThePerson>()
            .is_some()
    }) {
        return None;
    }
    refusal_code(e).and_then(|c| teams_error_title(&c))
}

/// Teams' title for the error dialog of a calendar error code, where Teams
/// gives one (Teams 26334: the quota codes and ApplicationThrottled, the
/// codes it also takes as not worth trying again; TASK-1214).
pub(crate) fn teams_error_title(code: &str) -> Option<String> {
    use teams_cli::i18n::tr_id;
    match code {
        "ErrorQuotaExceeded" | "QuotaExceeded" => {
            Some(tr_id("Limited storage", "calendar:k5tmr8z42"))
        }
        "ApplicationThrottled" => Some(tr_id("System overload", "calendar:k4ruw57lc")),
        _ => None,
    }
}

/// The events just made, with a successful change to one of them applied
/// to its copy, so the copy shows the change until a read has the event
/// (Codex, #490): patchEvent's `patch` (moved times, show as, categories,
/// privacy, response requests) and an update's form (title, place, times).
/// Other events, and other actions, leave the list as it was.
pub(crate) fn patch_pending(pending: &[Pending], op: &str, args: &Value) -> Vec<Pending> {
    let id = args["id"].as_str().unwrap_or_default();
    // A time as the calendar keeps it, `YYYY-MM-DDTHH:MM:SSZ`.
    let utc = |t: &str| teams_cli::clock::parse_instant(t).map(teams_cli::clock::iso_secs);
    pending
        .iter()
        .map(|p| {
            let mut p = p.clone();
            if id.is_empty() || p.event["id"].as_str() != Some(id) {
                return p;
            }
            let e = &mut p.event;
            match op {
                "patchEvent" => {
                    let patch = &args["patch"];
                    for (k, f) in [("start", "start_utc"), ("end", "end_utc")] {
                        let t = patch[k]["dateTime"].as_str().unwrap_or_default();
                        if patch[k]["timeZone"].as_str() == Some("UTC")
                            && let Some(t) = utc(&format!("{}Z", t.split('.').next().unwrap_or(t)))
                        {
                            e[f] = json!(t);
                        }
                    }
                    for (k, f) in [
                        ("showAs", "show_as"),
                        ("categories", "categories"),
                        ("sensitivity", "sensitivity"),
                        ("responseRequested", "response_requested"),
                    ] {
                        if let Some(v) = patch.get(k) {
                            e[f] = v.clone();
                        }
                    }
                }
                "update" => {
                    let form = &args["form"];
                    for (k, f) in [("subject", "subject"), ("location", "location")] {
                        if let Some(v) = form[k].as_str() {
                            e[f] = json!(v);
                        }
                    }
                    for (k, f) in [("start", "start_utc"), ("end", "end_utc")] {
                        if let Some(t) = form[k].as_str().and_then(utc) {
                            e[f] = json!(t);
                        }
                    }
                }
                _ => {}
            }
            p
        })
        .collect()
}

/// Whether a finished action takes its event out of the calendar (a
/// cancel, a personal account's Remove from calendar): only these end a
/// made event's wait. After the others (an update, a category, privacy,
/// show as…) its copy stays until a read has the event.
pub(crate) fn removes_event(op: &str) -> bool {
    ["cancel", "personalRemove"].contains(&op)
}

/// Whether a calendar window's failed read leaves what it shows as it is:
/// it has its events already (a refresh of the same range failed), so its
/// meetings stay rather than give way to an error; a window with nothing
/// yet, or an error, takes the new error (what waits on it says so).
pub(crate) fn keeps_events_on_failure(shown: Option<&Value>) -> bool {
    shown.is_some_and(Value::is_array)
}

/// calendar_windows_json from each window's events: {key: [events]}, with
/// the events just made that a window's read doesn't have yet (shown only:
/// a window's copy is no read, so it ends no wait). A window whose read
/// failed keeps its {error} as it is, so what waits on it (Activity's
/// meeting lookup) says so and offers Try again, rather than taking it for
/// an empty week.
pub(crate) fn windows_json(
    events: &HashMap<String, Value>,
    pending: &[Pending],
    now_ms: u64,
) -> String {
    let all: serde_json::Map<String, Value> = events
        .iter()
        .map(|(k, v)| {
            let shown = if v.is_array() {
                merge_pending(v, pending, now_ms).0
            } else {
                v.clone()
            };
            (k.clone(), shown)
        })
        .collect();
    Value::Object(all).to_string()
}

/// The live meetings to watch, from QML's [{threadId, callId}]: (thread,
/// call); entries without a thread are left out, bad JSON watches none.
pub(crate) fn wanted_meetings(json: &str) -> Vec<(String, String)> {
    serde_json::from_str::<Vec<Value>>(json)
        .unwrap_or_default()
        .iter()
        .filter_map(|m| {
            Some((
                m["threadId"].as_str()?.to_string(),
                m["callId"].as_str().unwrap_or_default().to_string(),
            ))
        })
        .collect()
}

/// attendance_json while a report loads: another meeting's (`key`) state
/// starts over; the same meeting keeps its history.
pub(crate) fn attendance_loading(previous: &str, key: &str, call: &str) -> Value {
    let mut state: Value = serde_json::from_str(previous).unwrap_or(json!({}));
    if state["key"] != json!(key) {
        state = json!({ "key": key, "reports": [] });
    }
    state["loading"] = json!(true);
    state["error"] = json!("");
    state["callId"] = json!(call);
    state
}

/// The report to show: `call` names it by its callId or a chat's
/// call-ended ngcCallId; none named, the newest (the first).
pub(crate) fn report_call_id(reports: &[Value], call: &str) -> String {
    if call.is_empty() {
        return reports
            .first()
            .and_then(|r| r["callId"].as_str())
            .unwrap_or_default()
            .to_string();
    }
    reports
        .iter()
        .find(|r| r["callId"].as_str() == Some(call) || r["ngcCallId"].as_str() == Some(call))
        .and_then(|r| r["callId"].as_str())
        .unwrap_or(call)
        .to_string()
}

/// attendance_json once a load for `key` finished; None when another
/// meeting's view has replaced it since.
pub(crate) fn attendance_done(
    previous: &str,
    key: &str,
    result: Result<(Vec<Value>, String, Value), String>,
) -> Option<Value> {
    let mut state: Value = serde_json::from_str(previous).unwrap_or(json!({}));
    if state["key"] != json!(key) {
        return None;
    }
    state["loading"] = json!(false);
    match result {
        Ok((reports, call, report)) => {
            state["reports"] = json!(reports);
            state["callId"] = json!(call);
            state["report"] = report;
        }
        Err(e) => state["error"] = json!(e),
    }
    Some(state)
}

/// An event you just made, kept on show until a read of the calendar has
/// it (TASK-0768): the event as the calendar shows it, and when it was made
/// (ms).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pending {
    pub event: Value,
    pub made_ms: u64,
}

/// How long a made event waits for a read to have it: past that, reads
/// alone say what the calendar holds.
pub(crate) const PENDING_MS: u64 = 60_000;

/// Whether `read` (an event of a read) is `made`: the same iCalUId (the
/// middle tier's create and Graph's read name it alike) or the same id.
fn same_event(read: &Value, made: &Value) -> bool {
    let key = |e: &Value, k: &str| {
        e.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let (a, b) = (key(read, "ical_uid"), key(made, "ical_uid"));
    if !a.is_empty() && !b.is_empty() {
        return a == b;
    }
    let (a, b) = (key(read, "id"), key(made, "id"));
    !a.is_empty() && a == b
}

/// A read of the calendar (a JSON array of events) with the events just
/// made that it doesn't have yet, and those still waiting (a read that has
/// one ends its wait, and so does a minute).
pub(crate) fn merge_pending(
    read: &Value,
    pending: &[Pending],
    now_ms: u64,
) -> (Value, Vec<Pending>) {
    let mut events = read.as_array().cloned().unwrap_or_default();
    let mut keep = Vec::new();
    for p in pending {
        if now_ms.saturating_sub(p.made_ms) > PENDING_MS
            || events.iter().any(|e| same_event(e, &p.event))
        {
            continue;
        }
        events.push(p.event.clone());
        keep.push(p.clone());
    }
    (Value::Array(events), keep)
}

/// The events just made still waiting: each until every view's read
/// (`reads`: the main calendar's and each Calendar window's) has it, a
/// minute at most.
pub(crate) fn still_waiting(pending: &[Pending], reads: &[&Value], now_ms: u64) -> Vec<Pending> {
    pending
        .iter()
        .filter(|p| {
            now_ms.saturating_sub(p.made_ms) <= PENDING_MS
                && reads.iter().any(|r| {
                    !r.as_array()
                        .is_some_and(|a| a.iter().any(|e| same_event(e, &p.event)))
                })
        })
        .cloned()
        .collect()
}

/// The events just made that a change (a cancel, an update, an answer…)
/// doesn't name, so a read without one it cancelled can't bring it back:
/// the change's args name its event by id or iCalUId (`id`, `icalUid`,
/// `event.id`, `event.ical_uid`).
pub(crate) fn forget_pending(pending: &[Pending], args: &Value) -> Vec<Pending> {
    let named: Vec<&str> = ["/id", "/icalUid", "/event/id", "/event/ical_uid"]
        .iter()
        .filter_map(|p| args.pointer(p).and_then(Value::as_str))
        .filter(|s| !s.is_empty())
        .collect();
    pending
        .iter()
        .filter(|p| {
            !["id", "ical_uid"].iter().any(|k| {
                p.event
                    .get(*k)
                    .and_then(Value::as_str)
                    .is_some_and(|v| named.contains(&v))
            })
        })
        .cloned()
        .collect()
}

/// This and all following events (TASK-1039) from the occurrence that first
/// started at `original_start` (UTC; `all_day`, it is all-day): how many
/// meetings a save sends for a series with a number of them, from
/// `kept_repeat_text`'s arguments. None for the whole series (no
/// `original_start`) or one without a number.
fn kept_left(a: &Value, tz: &jiff::tz::TimeZone) -> Option<u64> {
    let mark = |i: usize| a["marks"][i].as_bool().unwrap_or(false);
    teams_cli::api::calendar::kept_count_left(
        &a["read"],
        &a["recurrence"],
        [mark(0), mark(1), mark(2)],
        a["original_start"].as_str()?,
        a["all_day"].as_bool().unwrap_or(false),
        tz,
    )
}

/// The event form's words for a series' kept repeat (TASK-1065): its
/// arguments as JSON ({read: Graph's recurrence, recurrence: the form's
/// {pattern, range} as a save sends it, marks: [interval set, range set,
/// start set], start: the event's start, ISO 8601}), "" for none. With
/// `count` (this and all following events, TASK-1039): `kept_left`'s number
/// ("11"; "0": none would be left), "" for a series without one. With
/// `middle_tier` (a channel meeting's save; TASK-1038): the words for the
/// rule the middle tier's path sends.
pub fn kept_repeat_text(args_json: &str, tz: &jiff::tz::TimeZone) -> String {
    let a: Value = serde_json::from_str(args_json).unwrap_or_default();
    let mark = |i: usize| a["marks"][i].as_bool().unwrap_or(false);
    if a["count"].as_bool() == Some(true) {
        return kept_left(&a, tz).map(|n| n.to_string()).unwrap_or_default();
    }
    let start = a["start"]
        .as_str()
        .and_then(|s| s.parse::<jiff::Timestamp>().ok());
    // (A channel meeting's save goes through the middle tier: its words
    // for the rule that path sends; TASK-1038.)
    let words = if a["middle_tier"].as_bool() == Some(true) {
        teams_cli::api::calendar::kept_repeat_text_mt
    } else {
        teams_cli::api::calendar::kept_repeat_text
    };
    match start {
        Some(start) => words(
            &a["read"],
            &a["recurrence"],
            [mark(0), mark(1), mark(2)],
            start,
            tz,
        )
        .unwrap_or_default(),
        None => String::new(),
    }
}

/// The rule a save sends for a series' kept repeat, for Outlook's time
/// line (TASK-1159): `kept_repeat_text`'s arguments as JSON to Graph's
/// `{pattern, range}` (and `last` for a numbered one), "" for none. This
/// and all following events carry the meetings left (`kept_left`), so
/// `last` is the new series' last one; no `last` where none is left, or
/// where their number can't be told (a zone OST doesn't know, TASK-1121).
pub fn kept_series_rule(args_json: &str, tz: &jiff::tz::TimeZone) -> String {
    let mut a: Value = serde_json::from_str(args_json).unwrap_or_default();
    if !a["read"].is_object() {
        return String::new();
    }
    let left = kept_left(&a, tz);
    if let Some(n) = left.filter(|n| *n > 0) {
        a["read"]["range"]["numberOfOccurrences"] = n.into();
    }
    let mark = |i: usize| a["marks"][i].as_bool().unwrap_or(false);
    let mut rule = teams_cli::api::calendar::kept_series_rule(
        &a["read"],
        &a["recurrence"],
        [mark(0), mark(1), mark(2)],
    );
    if a["original_start"].is_string()
        && left.is_none_or(|n| n == 0)
        && let Some(r) = rule.as_object_mut()
    {
        r.remove("last");
    }
    rule.to_string()
}

/// The account whose kept meeting options a start sets (TASK-1091): the
/// signed-in client's own, as the new meeting's picks were kept under it.
/// The backend's copy (`mine`) only when the client names none: at a
/// start it's set after the sign-in is said, so it may still be empty, or
/// another account's. None when neither names one: nothing is resumed.
pub(crate) fn options_account(client: Option<String>, mine: &str) -> Option<String> {
    client
        .map(|m| m.to_ascii_lowercase())
        .filter(|m| !m.is_empty())
        .or_else(|| Some(mine.to_string()).filter(|m| !m.is_empty()))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    // TASK-1174: the middle tier's answer to a new yearly repeat, as
    // captured (2026-12-25 22:12:48 UTC; the log kept its first 200
    // characters).
    const MT_REFUSED: &str = r#"{"errorCode":"ErrorInvalidRequest","message":"Failed to execute Office365 backend request CreateEventRequest_User. Request Method: POST, Response Status Code: BadRequest, Response Err"#;

    fn refused(status: u16, body: &str) -> anyhow::Error {
        anyhow::Error::new(teams_cli::api::client::HttpError {
            status,
            url: "https://example.invalid/v2.0/me/calendars/default/events?isOnlineMeeting=true"
                .into(),
            body: body.into(),
            retry_after: None,
        })
        .context("Create event")
    }

    // #1: a refused write says in words what wasn't saved and what to do;
    // the status code and the server's JSON are the log's, not the screen's.
    #[test]
    fn a_refused_create_says_so_in_words_and_logs_the_answer() {
        let e = refused(400, MT_REFUSED);
        let words = refused_words("schedule", &json!({ "form": { "subject": "Plan" } }));
        assert_eq!(
            words,
            "We could not schedule this meeting. Please try again."
        );
        for raw in [
            "400",
            "Bad Request",
            "errorCode",
            "ErrorInvalidRequest",
            "{",
        ] {
            assert!(!words.contains(raw), "{raw} on screen: {words}");
        }
        let log = refusal_detail(&e);
        assert!(
            log.starts_with("HTTP 400: {\"errorCode\":\"ErrorInvalidRequest\""),
            "{log}"
        );
        assert!(log.contains("CreateEventRequest_User"), "{log}");
        assert!(
            !log.contains("example.invalid"),
            "no URL in the log line: {log}"
        );
    }

    // #1: every write has its words, none with a status code; the meeting's
    // title where Teams' sentence names it; not a write: none.
    #[test]
    fn every_refused_write_has_teams_words() {
        let plan = json!({ "subject": "Plan" });
        let cases = [
            (
                "update",
                json!({}),
                "We could not update this meeting. Please try again.",
            ),
            (
                "cancel",
                json!({ "event": { "subject": "Plan" } }),
                "Unable to cancel 'Plan'. Close and try again.",
            ),
            (
                "cancel",
                json!({ "event": {} }),
                "Unable to cancel the event. Let’s try again later.",
            ),
            (
                "respond",
                json!({ "subject": "Plan", "response": "Accept" }),
                "Unable to accept 'Plan'. Close and try again.",
            ),
            (
                "respond",
                json!({ "subject": "Plan", "response": "Decline" }),
                "Unable to decline 'Plan'. Close and try again.",
            ),
            (
                "respond",
                json!({ "subject": "Plan", "response": "Tentative" }),
                "Unable to respond to 'Plan'. Close and try again.",
            ),
            (
                "respond",
                json!({ "response": "Accept" }),
                "Couldn’t RSVP to the event. Try again.",
            ),
            (
                "propose",
                json!({ "subject": "Plan", "response": "Tentative" }),
                "Unable to respond to 'Plan'. Close and try again.",
            ),
            (
                "addToMyCalendar",
                plan.clone(),
                "Unable to add 'Plan' to your calendar. Close and try again.",
            ),
            (
                "forward",
                plan.clone(),
                "Couldn't forward Plan. Please try again.",
            ),
            (
                "forward",
                json!({}),
                "We ran into a problem. Try again later.",
            ),
            (
                "personalRemove",
                plan.clone(),
                "Unable to delete 'Plan'. Close and try again.",
            ),
            (
                "newCategory",
                json!({}),
                "Unable to update categories for this event",
            ),
            ("patchEvent", json!({}), "Couldn’t update event. Try again."),
            ("charm", json!({}), "Couldn’t update event. Try again."),
            (
                "emailReminders",
                json!({}),
                "Couldn’t update event. Try again.",
            ),
        ];
        for (op, args, want) in cases {
            assert_eq!(refused_words(op, &args), want, "{op} {args}");
        }
        for op in [
            "respond",
            "addToMyCalendar",
            "schedule",
            "update",
            "cancel",
            "forward",
            "propose",
            "charm",
            "patchEvent",
            "emailReminders",
            "newCategory",
            "personalRemove",
        ] {
            assert!(changes_events(op));
            let w = refused_words(op, &plan);
            assert!(
                !w.is_empty() && !w.chars().any(|c| c.is_ascii_digit()),
                "{op}: {w}"
            );
        }
        assert_eq!(refused_words("detail", &plan), "");
        assert_eq!(refused_words("availability", &plan), "");
    }

    // Each sentence is keyed to its Teams id in ids.json (so it is shown
    // in the app language): the same English, the same id.
    #[test]
    fn the_refused_words_are_keyed_to_teams_ids() {
        let ids: Vec<Value> = serde_json::from_str(teams_cli::i18n::IDS).unwrap();
        let src = include_str!("backend_calendar_logic.rs");
        let start = src.find("pub(crate) fn refused_words").unwrap();
        let end = src[start..].find("\n}\n").unwrap() + start;
        let body = &src[start..end];
        // (Every id literal, with the English literal before it.)
        let quoted: Vec<&str> = body.split('"').skip(1).step_by(2).collect();
        let is_id = |q: &str| {
            q.split_once(':').is_some_and(|(ns, k)| {
                !ns.is_empty()
                    && !k.is_empty()
                    && q.chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == ':' || c == '_')
            })
        };
        let mut n = 0;
        for w in quoted.windows(2).filter(|w| is_id(w[1])) {
            let (english, id) = (w[0], w[1]);
            assert!(
                ids.iter()
                    .any(|r| r[0] == english && r[1] == id && r[2] == id),
                "ids.json has no row [{english:?}, {id:?}, {id:?}, …]"
            );
            n += 1;
        }
        assert!(n >= 15, "the sentences found: {n}");
    }

    // The log line of an error that isn't an HTTP answer: its own words.
    #[test]
    fn a_refusal_without_an_answer_logs_its_words() {
        let e = anyhow::anyhow!("Unknown calendar action x");
        assert_eq!(refusal_detail(&e), "Unknown calendar action x");
    }

    // TASK-1174, the coordinator's review: words OST wrote for the person
    // get through as they are; trying again never helps with them.
    #[test]
    fn a_kept_repeat_refusal_arrives_word_for_word() {
        use teams_cli::api::calendar::{KEPT_REPEAT_REFUSED, for_the_person};
        let refused = refused_words("update", &json!({ "subject": "Plan" }));
        let e = for_the_person(KEPT_REPEAT_REFUSED).context("update");
        assert_eq!(
            refusal_words(&e, refused.clone()).as_deref(),
            Some(KEPT_REPEAT_REFUSED)
        );
        // (The same words as a plain error are a refusal like any other.)
        let e = anyhow::anyhow!(KEPT_REPEAT_REFUSED);
        assert_eq!(refusal_words(&e, refused.clone()), Some(refused));
    }

    // The bails that carry a status or a service's code show Teams' words
    // with no code: the code goes to the log (refusal_detail).
    #[test]
    fn a_refusal_with_a_code_shows_no_code() {
        let refused = refused_words("cancel", &json!({ "event": { "subject": "Plan" } }));
        for text in [
            "The meeting wasn't cancelled (500 Internal Server Error)",
            "The event wasn't removed (404 Not Found)",
            "The event wasn't updated (409 Conflict)",
            "Outlook refused it (\"ErrorItemNotFound\")",
            "Outlook said 400 Bad Request: ErrorInvalidRequest",
            "Outlook didn't set the charm: ErrorAccessDenied",
            "Your response wasn't sent (400 Bad Request): no",
            "Couldn't forward the meeting (403 Forbidden): no",
        ] {
            let shown = refusal_words(&anyhow::anyhow!(text.to_string()), refused.clone()).unwrap();
            assert_eq!(shown, refused, "{text}");
            assert!(!shown.chars().any(|c| c.is_ascii_digit()), "{shown}");
        }
        // An expired sign-in: Teams' map leaves it to the action's words.
        let e: anyhow::Error = refused_http(401, "{}");
        assert_eq!(refusal_words(&e, refused.clone()), Some(refused.clone()));
        // Asked to wait: Teams' overload words for ApplicationThrottled
        // (the answer's code, as Teams' map reads it); another 429 is a
        // refusal like any other.
        let e = refused_http(
            429,
            r#"{"error":{"code":"ApplicationThrottled","message":"x"}}"#,
        );
        assert_eq!(
            refusal_words(&e, refused.clone()).as_deref(),
            Some(
                "This request couldn't be completed due to a temporary system overload. Please try again."
            )
        );
        let e = refused_http(429, r#"{"errorCode":"ApplicationThrottled"}"#);
        assert!(
            refusal_words(&e, refused.clone())
                .unwrap()
                .contains("overload")
        );
        let e = refused_http(429, "busy");
        assert_eq!(refusal_words(&e, refused.clone()), Some(refused));
    }

    // TASK-1213: only a new meeting's create whose form sends its
    // TransactionId can be tried again safely.
    #[test]
    fn only_a_create_with_its_forms_transaction_id_is_retry_safe() {
        let with = json!({"form": {"subject": "Plan", "transactionId": "1-2-3-4-5"}});
        assert!(retry_safe("schedule", &with));
        // (No form of its own: a new TransactionId on each call.)
        assert!(!retry_safe(
            "schedule",
            &json!({"form": {"subject": "Plan"}})
        ));
        assert!(!retry_safe(
            "schedule",
            &json!({"form": {"transactionId": "  "}})
        ));
        // (An update, a cancel, an answer: none sends one.)
        for op in ["update", "cancel", "respond", "forward"] {
            assert!(!retry_safe(op, &with), "{op}");
        }
    }

    /// Every code of Teams 26334's calendar error map (services-io-calendar,
    /// module 894670) says Teams' en-us sentence for it; an unknown code
    /// leaves the action's own (TASK-1214).
    #[test]
    fn every_code_of_teams_calendar_error_map_says_teams_sentence() {
        let map = [
            (
                "CalendarEventCreationFailedOccurrenceTimeSpanTooBig",
                "Unable to schedule overlapping occurrences. Change how often it occurs and try again.",
            ),
            (
                "ErrorOccurrenceTimeSpanTooBig",
                "Unable to schedule overlapping occurrences. Change how often it occurs and try again.",
            ),
            (
                "CalendarEventEndDateIsEarlierThanStartDate",
                "Start time can't be after end time.",
            ),
            (
                "ErrorCalendarEndDateIsEarlierThanStartDate",
                "Start time can't be after end time.",
            ),
            (
                "CalendarEventNotFound",
                "This meeting is no longer available, or you don't have permission to view it.",
            ),
            (
                "ErrorItemNotFound",
                "This meeting is no longer available, or you don't have permission to view it.",
            ),
            (
                "CalendarEventNull",
                "Something went wrong. Edit event to try again.",
            ),
            (
                "HtmlViewNotPresent",
                "Something went wrong. Edit event to try again.",
            ),
            (
                "EmptySchedulingServiceMeetingSettings",
                "Something went wrong. Edit event to try again.",
            ),
            (
                "EmptySchedulingServiceEvent",
                "Something went wrong. Edit event to try again.",
            ),
            (
                "ErrorCalendarIsOrganizerForRsvp",
                "This event is already in your calendar.",
            ),
            (
                "ErrorCalendarIsOrganizerForAccept",
                "This event is already in your calendar.",
            ),
            (
                "ErrorCalendarIsOrganizerForDecline",
                "This event is already in your calendar.",
            ),
            (
                "ErrorCalendarIsOrganizerForTentative",
                "This event is already in your calendar.",
            ),
            (
                "ErrorCalendarIsCancelledForRsvp",
                "This event has been canceled.",
            ),
            (
                "ErrorCalendarIsCancelledForAccept",
                "This event has been canceled.",
            ),
            (
                "ErrorCalendarIsCancelledForDecline",
                "This event has been canceled.",
            ),
            (
                "ErrorCalendarIsCancelledForTentative",
                "This event has been canceled.",
            ),
            (
                "ExchangeInvalidLicense",
                "Valid license missing for the account, please contact your system admin",
            ),
            (
                "ErrorInvalidLicense",
                "Valid license missing for the account, please contact your system admin",
            ),
            (
                "ErrorInvalidRecipients",
                "Some attendees won't be able to view the event. Try updating your event under Edit event -> Settings.",
            ),
            (
                "ErrorNonExistentMailbox",
                "Mailbox not found, please contact your system admin",
            ),
            (
                "ErrorTimeZone",
                "Time zone not currently supported. Choose a different one to continue.",
            ),
            (
                "ErrorOccurrenceCrossingBoundary",
                "This time overlaps with future occurrences. Choose a new time to continue.",
            ),
            (
                "ErrorCalendarIsNotOrganizer",
                "Only the organizer can cancel this event.",
            ),
            (
                "ErrorInSchedulingServiceOutdatedEvent",
                "This event has been changed. Refresh your calendar to get the latest.",
            ),
            (
                "InvalidCancellationMessageFormat",
                "Unable to cancel the event. Let’s try again later.",
            ),
            (
                "InvalidConversationId",
                "The conversation related to this event was deleted. Create a new event to continue.",
            ),
            ("InvalidExchangeId", "Couldn’t update event. Try again."),
            ("InvalidICalUid", "Couldn’t update event. Try again."),
            (
                "InvalidMailboxAddress",
                "Unable to send invite. The email for this team is wrong. Contact your admin to fix.",
            ),
            (
                "InvalidMailboxAddressOrGuid",
                "Unable to send invite. The email for this team is wrong. Contact your admin to fix.",
            ),
            (
                "InvalidMeetingOrganizer",
                "Couldn’t RSVP to the event. Try again.",
            ),
            (
                "InvalidUpdateMessageFormat",
                "Unable to update the event. Let's try again later.",
            ),
            (
                "ErrorQuotaExceeded",
                "Due to limited storage, this meeting could not be updated. Contact your IT admin to resolve this.",
            ),
            (
                "QuotaExceeded",
                "Due to limited storage, this meeting could not be updated. Contact your IT admin to resolve this.",
            ),
            (
                "ApplicationThrottled",
                "This request couldn't be completed due to a temporary system overload. Please try again.",
            ),
        ];
        assert_eq!(map.len(), 37);
        for (code, words) in map {
            assert_eq!(teams_error_words(code).as_deref(), Some(words), "{code}");
        }
        assert_eq!(teams_error_words("ErrorAccessDenied"), None);
        assert_eq!(teams_error_words(""), None);
        // Teams' dialog titles: the quota codes and the overload only.
        for code in ["ErrorQuotaExceeded", "QuotaExceeded"] {
            assert_eq!(teams_error_title(code).as_deref(), Some("Limited storage"));
        }
        assert_eq!(
            teams_error_title("ApplicationThrottled").as_deref(),
            Some("System overload")
        );
        assert_eq!(teams_error_title("ErrorItemNotFound"), None);
    }

    fn refused_http(status: u16, body: &str) -> anyhow::Error {
        anyhow::Error::new(teams_cli::api::client::HttpError {
            status,
            url: "https://example.test/x".into(),
            body: body.into(),
            retry_after: None,
        })
    }

    // A request that may have been made with no answer back: today's words
    // ("The connection timed out"), never "try again", which could make a
    // second meeting. One never sent (no connection) is "not saved".
    #[tokio::test]
    async fn a_timeout_after_sending_keeps_todays_words() {
        let refused = refused_words("schedule", &json!({}));
        // (A server that takes the request and never answers.)
        let quiet = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = quiet.local_addr().unwrap();
        let held = tokio::spawn(async move {
            let mut kept = Vec::new();
            loop {
                let (s, _) = quiet.accept().await.unwrap();
                kept.push(s);
            }
        });
        let client = teams_cli::test_support::loopback_client()
            .timeout(std::time::Duration::from_millis(300))
            .build()
            .unwrap();
        let e: anyhow::Error = client
            .post(format!("http://{at}/events"))
            .body("{}")
            .send()
            .await
            .unwrap_err()
            .into();
        held.abort();
        assert_eq!(refusal_words(&e, refused.clone()), None);
        // (A gateway's 502 or 504: the same.)
        assert_eq!(refusal_words(&refused_http(504, ""), refused.clone()), None);
        assert_eq!(refusal_words(&refused_http(502, ""), refused.clone()), None);
        // (A 408 too; a 503, with a Retry-After or not, is a refusal before
        // the work.)
        assert_eq!(refusal_words(&refused_http(408, ""), refused.clone()), None);
        assert_eq!(
            refusal_words(&refused_http(503, ""), refused.clone()),
            Some(refused.clone())
        );
        // What the screen finally shows for them: no status code, no "try
        // again".
        for (what, e) in [
            ("timeout", &e),
            ("504", &refused_http(504, "")),
            ("502", &refused_http(502, "")),
        ] {
            let (shown, open) = failed_write_shown(e, refused.clone(), false);
            assert!(open, "{what}: not open");
            assert!(!shown.is_empty(), "{what}: no words");
            assert!(
                !shown.chars().any(|c| c.is_ascii_digit()),
                "{what}: {shown}"
            );
            assert!(
                !shown.to_lowercase().contains("try again"),
                "{what}: {shown}"
            );
            // TASK-1213: a new meeting's create from its form, which sends
            // the same TransactionId on every Save, says Teams' words: a
            // Save again can't make a second meeting.
            let (shown, open) = failed_write_shown(e, refused.clone(), true);
            assert!(open, "{what}: still logged as open");
            assert_eq!(shown, refused, "{what}");
        }
        // (Nobody there: nothing was sent.)
        let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = gone.local_addr().unwrap();
        drop(gone);
        let e: anyhow::Error = client
            .post(format!("http://{at}/events"))
            .send()
            .await
            .unwrap_err()
            .into();
        assert_eq!(refusal_words(&e, refused.clone()), Some(refused));
    }

    // TASK-1091 (third review of #954): a failed options read or Apply
    // names its meeting, as its success does, so a late failure for one
    // meeting isn't taken as another's.
    #[test]
    fn a_failed_options_answer_names_its_meeting() {
        let link = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_A%40thread.v2/0";
        for op in ["eventOptions", "setEventOptions", "eventFacilitator"] {
            let v: Value =
                serde_json::from_str(&failed_answer(op, &json!({ "joinUrl": link, "on": true })))
                    .unwrap();
            assert_eq!(v, json!({ "joinUrl": link }), "{op}");
        }
        let meeting = json!({ "links": { "join": "https://teams.live.com/meet/1" } });
        let v: Value = serde_json::from_str(&failed_answer(
            "setPersonalMeetingOptions",
            &json!({ "meeting": meeting, "draft": 3, "changes": {} }),
        ))
        .unwrap();
        assert_eq!(v, json!({ "draft": 3, "meeting": meeting }));
        // (A new personal meeting not made yet: its draft alone.)
        let v: Value = serde_json::from_str(&failed_answer(
            "personalMeetingOptions",
            &json!({ "draft": 4 }),
        ))
        .unwrap();
        assert_eq!(v, json!({ "draft": 4, "meeting": null }));
        assert_eq!(failed_answer("schedule", &json!({ "joinUrl": link })), "");
    }

    // TASK-1065: the form's words for a kept repeat come back through the
    // invokable's JSON; none without a start.
    #[test]
    fn a_kept_repeat_has_teams_words() {
        let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
        let args = json!({
            "read": {"pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth"},
                     "range": {"type": "numbered", "startDate": "2026-12-24", "numberOfOccurrences": 12}},
            "recurrence": {"pattern": {"patternType": 3, "monthly": {"interval": 2, "dayOfMonth": 24}},
                           "range": {"startDate": "2026-12-24T00:00:00-08:00"}},
            "marks": [true, false, false],
            "start": "2026-12-24T19:00:00.000Z"
        });
        let t = kept_repeat_text(&args.to_string(), &pst);
        assert!(
            t.contains("Fourth") && t.contains("Thursday") && t.contains("11:00 AM"),
            "{t}"
        );
        assert!(!t.contains("day 24"), "{t}");
        let mut none = args.clone();
        none["start"] = json!("");
        assert_eq!(kept_repeat_text(&none.to_string(), &pst), "");
    }

    // TASK-1159: Outlook's time line asks for the rule a save sends through
    // the invokable's JSON (the same arguments); none without a rule read.
    #[test]
    fn a_kept_repeat_gives_the_rule_its_save_sends() {
        let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
        let args = json!({
            "read": {"pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth"},
                     "range": {"type": "numbered", "startDate": "2026-12-24", "numberOfOccurrences": 12}},
            "recurrence": {"pattern": {"patternType": 3, "monthly": {"interval": 2, "dayOfMonth": 24}},
                           "range": {"startDate": "2026-12-24T00:00:00-08:00"}},
            "marks": [true, false, false],
            "start": "2026-12-24T19:00:00.000Z"
        });
        let rule: Value = serde_json::from_str(&kept_series_rule(&args.to_string(), &pst)).unwrap();
        assert_eq!(rule["pattern"]["type"], json!("relativeMonthly"));
        assert_eq!(rule["pattern"]["index"], json!("fourth"));
        assert_eq!(rule["pattern"]["interval"], json!(2));
        // Every 2 months from Dec 24 2026, 12 times: the 12th is Oct 26 2028.
        assert_eq!(rule["last"], json!("2028-10-26"));
        let mut none = args.clone();
        none["read"] = Value::Null;
        assert_eq!(kept_series_rule(&none.to_string(), &pst), "");
        assert_eq!(kept_series_rule("not json", &pst), "");
    }

    /// TASK-1091: a start resumes the picks under the signed-in client's
    /// account, also before the backend has its copy (or has another
    /// account's), and nothing at all when no account is known.
    #[test]
    fn kept_picks_resume_under_the_signed_in_account() {
        assert_eq!(
            options_account(Some("8:orgid:AB-1".into()), ""),
            Some("8:orgid:ab-1".to_string())
        );
        assert_eq!(
            options_account(Some("8:orgid:ab-1".into()), "8:orgid:old-2"),
            Some("8:orgid:ab-1".to_string())
        );
        assert_eq!(
            options_account(None, "8:orgid:ab-1"),
            Some("8:orgid:ab-1".to_string())
        );
        assert_eq!(options_account(Some(String::new()), ""), None);
        assert_eq!(options_account(None, ""), None);
    }

    // TASK-1038: `middle_tier` (a channel meeting's save) asks for the
    // words of the middle tier's rule: a series every two years with its
    // Until set ends on the new date there, and stays as read on Outlook's.
    #[test]
    fn a_channel_meeting_gets_the_middle_tiers_words() {
        let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
        let args = |middle_tier: bool| {
            json!({
                "read": {"pattern": {"type": "absoluteYearly", "interval": 2, "month": 1, "dayOfMonth": 4},
                         "range": {"type": "noEnd", "startDate": "2027-01-04"}},
                "recurrence": {"pattern": {"patternType": 5, "yearly": {"interval": 2, "month": 1, "dayOfMonth": 4}},
                               "range": {"startDate": "2027-01-04T00:00:00-08:00", "endDate": "2035-06-29T00:00:00-08:00"}},
                "marks": [false, true, false],
                "start": "2027-01-04T18:00:00.000Z",
                "middle_tier": middle_tier
            })
            .to_string()
        };
        let mt = kept_repeat_text(&args(true), &pst);
        assert!(mt.contains("June 29"), "{mt}");
        let outlook = kept_repeat_text(&args(false), &pst);
        assert!(
            !outlook.is_empty() && !outlook.contains("June 29"),
            "{outlook}"
        );
    }

    // TASK-1039: this and all following events from a numbered series'
    // occurrence (`original_start`): how many meetings a save sends (T1 D2: from
    // January 28, moved to February 4, 11 of 12), 0 with the Start date
    // past its last meeting, none for the whole series or without a count.
    #[test]
    fn this_and_following_says_how_many_meetings_are_left() {
        let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
        // (The form names the new start's place: Thursday 4, First 0.)
        let args = |from: &str, weekday: u64, place: u64| {
            json!({
                "read": {"pattern": {"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["thursday"], "index": "fourth"},
                         "range": {"type": "numbered", "startDate": "2026-12-24", "numberOfOccurrences": 12}},
                "recurrence": {"pattern": {"patternType": 4, "relativeMonthly": {"interval": 1, "dayOfTheWeek": weekday, "dayOfTheWeekIndex": place}},
                               "range": {"startDate": format!("{from}T00:00:00-08:00")}},
                "marks": [false, false, true],
                "start": "2027-02-04T21:00:00.000Z",
                "original_start": "2027-01-28T21:00:00Z",
                "count": true
            })
        };
        assert_eq!(
            kept_repeat_text(&args("2027-02-04", 4, 0).to_string(), &pst),
            "11"
        );
        assert_eq!(
            kept_repeat_text(&args("2027-11-26", 5, 3).to_string(), &pst),
            "0"
        );
        // Without an original start: none.
        let mut whole = args("2027-02-04", 4, 0);
        whole["original_start"] = json!(null);
        assert_eq!(kept_repeat_text(&whole.to_string(), &pst), "");
        // Without `count`: the words, as before.
        let mut words = args("2027-02-04", 4, 0);
        words["count"] = json!(false);
        let t = kept_repeat_text(&words.to_string(), &pst);
        assert!(t.contains("First") && t.contains("Thursday"), "{t}");
        // Outlook's time line: the first Thursday from February 4, its 11th
        // and last on December 2; the whole series' 12th is January 6.
        let rule = |a: Value| -> Value {
            serde_json::from_str(&kept_series_rule(&a.to_string(), &pst)).unwrap()
        };
        let following = rule(args("2027-02-04", 4, 0));
        assert_eq!(following["pattern"]["index"], json!("first"));
        assert_eq!(following["range"]["numberOfOccurrences"], json!(11));
        assert_eq!(following["last"], json!("2027-12-02"));
        let mut whole = args("2027-02-04", 4, 0);
        whole["original_start"] = json!(null);
        assert_eq!(rule(whole)["last"], json!("2028-01-06"));
        // None left: no last day to say.
        assert_eq!(rule(args("2027-11-26", 5, 3)).get("last"), None);
        // In a zone OST doesn't know the number can't be told (TASK-1121):
        // no last day, not the whole series' own.
        let mut unknown = args("2027-02-04", 4, 0);
        unknown["read"]["range"]["recurrenceTimeZone"] = json!("Atlantis Standard Time");
        let unknown = rule(unknown);
        assert_eq!(unknown["pattern"]["index"], json!("first"));
        assert_eq!(unknown.get("last"), None);
    }

    // TASK-1039: the day split at is the series' own (its
    // recurrenceTimeZone), as the save takes it, not the PC's: a daily
    // series of 10 made in Pacific from January 1, its 3rd (3:30 PM
    // Pacific, already the 4th in Berlin) edited from the 5th on a PC in
    // Berlin: 8 left, where Berlin's day would leave 7. All-day, at 00:00
    // UTC: its date (in Pacific the day before would leave 9).
    #[test]
    fn the_meetings_left_count_from_the_series_day() {
        let berlin = jiff::tz::TimeZone::fixed(jiff::tz::offset(1));
        let pst = jiff::tz::TimeZone::fixed(jiff::tz::offset(-8));
        let args = |at: &str, all_day: bool, zone: Option<&str>| {
            let mut range =
                json!({"type": "numbered", "startDate": "2027-01-01", "numberOfOccurrences": 10});
            if let Some(z) = zone {
                range["recurrenceTimeZone"] = json!(z);
            }
            json!({
                "read": {"pattern": {"type": "daily", "interval": 1}, "range": range},
                "recurrence": {"pattern": {"patternType": 1, "daily": {"interval": 1}},
                               "range": {"startDate": "2027-01-05T00:00:00+01:00"}},
                "marks": [false, false, true],
                "start": "2027-01-05T09:00:00.000Z",
                "original_start": at,
                "all_day": all_day,
                "count": true
            })
            .to_string()
        };
        let late = "2027-01-03T23:30:00Z";
        assert_eq!(
            kept_repeat_text(&args(late, false, Some("Pacific Standard Time")), &berlin),
            "8"
        );
        assert_eq!(
            kept_repeat_text(&args(late, false, None), &berlin),
            "7",
            "no zone: the PC's"
        );
        let day = "2027-01-03T00:00:00Z";
        assert_eq!(
            kept_repeat_text(&args(day, true, Some("Pacific Standard Time")), &pst),
            "8"
        );
        assert_eq!(
            kept_repeat_text(&args(day, true, Some("W. Europe Standard Time")), &berlin),
            "8"
        );
        // A zone OST doesn't know (TASK-1121): no number rather than the
        // PC's (the save counts from the first meeting, which isn't here);
        // all-day, still its date's.
        let unknown = Some("Atlantis Standard Time");
        assert_eq!(kept_repeat_text(&args(late, false, unknown), &berlin), "");
        assert_eq!(kept_repeat_text(&args(day, true, unknown), &berlin), "8");
    }

    #[test]
    fn a_change_to_a_made_event_ends_its_wait() {
        let made = Pending {
            event: json!({ "id": "AAMkMT1", "ical_uid": "040000-1" }),
            made_ms: 0,
        };
        let other = Pending {
            event: json!({ "id": "AAMkMT2", "ical_uid": "040000-2" }),
            made_ms: 0,
        };
        let both = vec![made.clone(), other.clone()];
        // Cancelled by its id, or by its iCalUId: only the other one waits on.
        assert_eq!(
            forget_pending(&both, &json!({ "event": { "id": "AAMkMT1" } })),
            vec![other.clone()]
        );
        assert_eq!(
            forget_pending(&both, &json!({ "icalUid": "040000-1" })),
            vec![other.clone()]
        );
        // A change to something else leaves both.
        assert_eq!(forget_pending(&both, &json!({ "id": "g9" })), both);
        assert_eq!(forget_pending(&both, &json!({})), both);
    }

    #[test]
    fn a_made_event_shows_until_a_read_has_it() {
        let made = Pending {
            event: json!({ "id": "AAMkMT1", "ical_uid": "040000-1", "subject": "New" }),
            made_ms: 1_000,
        };
        // A read without it yet: shown, and still waiting.
        let read = json!([{ "id": "g1", "ical_uid": "040000-0", "subject": "Old" }]);
        let (shown, keep) = merge_pending(&read, std::slice::from_ref(&made), 5_000);
        assert_eq!(shown.as_array().unwrap().len(), 2);
        assert_eq!(shown[1]["subject"], "New");
        assert_eq!(keep, vec![made.clone()]);
        // A read with it (Graph's id, the same iCalUId): the read's copy only.
        let read = json!([{ "id": "AAMkGraph", "ical_uid": "040000-1", "subject": "New" }]);
        let (shown, keep) = merge_pending(&read, std::slice::from_ref(&made), 9_000);
        assert_eq!(shown, read);
        assert!(keep.is_empty());
    }

    #[test]
    fn a_change_to_a_made_event_shows_on_its_copy() {
        let made = Pending {
            event: json!({ "id": "AAkALg1", "subject": "New", "start_utc": "2026-12-16T20:00:00Z",
                "end_utc": "2026-12-16T20:30:00Z", "show_as": "busy", "categories": [], "sensitivity": "normal" }),
            made_ms: 1_000,
        };
        let other = Pending {
            event: json!({ "id": "AAkALg2", "subject": "Other" }),
            made_ms: 1_000,
        };
        let both = vec![made.clone(), other.clone()];
        // Moved, as the calendar's drag sends it (UTC, no Z).
        let moved = patch_pending(
            &both,
            "patchEvent",
            &json!({ "id": "AAkALg1", "patch": {
            "start": { "dateTime": "2026-12-16T21:00:00", "timeZone": "UTC" },
            "end": { "dateTime": "2026-12-16T21:30:00.000", "timeZone": "UTC" } } }),
        );
        assert_eq!(moved[0].event["start_utc"], "2026-12-16T21:00:00Z");
        assert_eq!(moved[0].event["end_utc"], "2026-12-16T21:30:00Z");
        assert_eq!(moved[0].made_ms, 1_000);
        assert_eq!(moved[1], other);
        // Show as, categories and privacy.
        let shown = patch_pending(
            &both,
            "patchEvent",
            &json!({ "id": "AAkALg1", "patch": {
            "showAs": "tentative", "categories": ["Red category"], "sensitivity": "private" } }),
        );
        assert_eq!(shown[0].event["show_as"], "tentative");
        assert_eq!(shown[0].event["categories"], json!(["Red category"]));
        assert_eq!(shown[0].event["sensitivity"], "private");
        // An update's form: title, place and times (with their offset).
        let updated = patch_pending(
            &both,
            "update",
            &json!({ "id": "AAkALg1", "form": {
            "subject": "Renamed", "location": "Room 12",
            "start": "2026-12-17T10:00:00-08:00", "end": "2026-12-17T10:30:00-08:00" } }),
        );
        assert_eq!(updated[0].event["subject"], "Renamed");
        assert_eq!(updated[0].event["location"], "Room 12");
        assert_eq!(updated[0].event["start_utc"], "2026-12-17T18:00:00Z");
        assert_eq!(updated[0].event["end_utc"], "2026-12-17T18:30:00Z");
        // Another event's change, or another action, changes nothing.
        assert_eq!(
            patch_pending(
                &both,
                "patchEvent",
                &json!({ "id": "g9", "patch": { "showAs": "free" } })
            ),
            both
        );
        assert_eq!(
            patch_pending(&both, "charm", &json!({ "id": "AAkALg1", "charm": "x" })),
            both
        );
    }

    #[test]
    fn only_a_cancel_or_a_remove_ends_a_made_events_wait() {
        assert!(removes_event("cancel") && removes_event("personalRemove"));
        for op in [
            "patchEvent",
            "update",
            "charm",
            "newCategory",
            "schedule",
            "respond",
        ] {
            assert!(!removes_event(op), "{op}");
        }
    }

    #[test]
    fn a_made_event_waits_until_every_views_read_has_it() {
        let made = Pending {
            event: json!({ "id": "AAMkMT1", "ical_uid": "040000-1" }),
            made_ms: 1_000,
        };
        let with = json!([{ "id": "AAMkGraph", "ical_uid": "040000-1" }]);
        let without = json!([{ "id": "g1", "ical_uid": "040000-0" }]);
        let pending = std::slice::from_ref(&made);
        // The main calendar's read has it, a window's doesn't yet: it waits.
        assert_eq!(
            still_waiting(pending, &[&with, &without], 5_000),
            vec![made.clone()]
        );
        // Every view's read has it: done.
        assert!(still_waiting(pending, &[&with, &with], 5_000).is_empty());
        // No view has it, past a minute: done too.
        assert!(still_waiting(pending, &[&without], 1_000 + PENDING_MS + 1).is_empty());
        // The main calendar alone (no windows), as before.
        assert_eq!(
            still_waiting(pending, &[&without], 5_000),
            vec![made.clone()]
        );
        assert!(still_waiting(pending, &[&with], 5_000).is_empty());
    }

    #[test]
    fn a_made_event_waits_a_minute_at_most_and_matches_by_id_without_a_uid() {
        let made = Pending {
            event: json!({ "id": "AQMk2", "subject": "New" }),
            made_ms: 0,
        };
        let (shown, keep) = merge_pending(&json!([]), std::slice::from_ref(&made), PENDING_MS + 1);
        assert_eq!(shown, json!([]));
        assert!(keep.is_empty());
        let (shown, keep) = merge_pending(&json!([{ "id": "AQMk2" }]), &[made], 10);
        assert_eq!(shown.as_array().unwrap().len(), 1);
        assert!(keep.is_empty());
    }

    #[test]
    fn from_is_taken_out_of_the_args() {
        let mut a = json!({ "_from": "win1", "id": "e" });
        assert_eq!(take_from(&mut a), "win1");
        assert_eq!(a, json!({ "id": "e" }));
        let mut b = json!({ "id": "e" });
        assert_eq!(take_from(&mut b), "");
        let mut c = json!({ "_from": 3 });
        assert_eq!(take_from(&mut c), "");
        assert_eq!(c, json!({}));
        let mut d = json!([1]);
        assert_eq!(take_from(&mut d), "");
    }

    #[test]
    fn busy_text_only_for_changes_sent() {
        // (No catalogue loaded in tests: the English.)
        assert_eq!(busy_text("respond"), "Sending your response…");
        assert_eq!(busy_text("schedule"), "Scheduling...");
        for op in ["addToMyCalendar", "update", "cancel", "forward", "propose"] {
            assert!(!busy_text(op).is_empty(), "{op}");
        }
        for op in ["detail", "availability", "findTimes", ""] {
            assert_eq!(busy_text(op), "", "{op}");
        }
        // Every action with a busy text reports its outcome too.
        for op in [
            "respond",
            "addToMyCalendar",
            "schedule",
            "update",
            "cancel",
            "forward",
            "propose",
        ] {
            assert!(changes_events(op), "{op}");
        }
    }

    #[test]
    fn reads_change_no_events() {
        for op in [
            "charm",
            "patchEvent",
            "emailReminders",
            "newCategory",
            "personalRemove",
        ] {
            assert!(changes_events(op), "{op}");
        }
        for op in [
            "detail",
            "outlookEvent",
            "findTimes",
            "availability",
            "castMeetNow",
            "",
        ] {
            assert!(!changes_events(op), "{op}");
        }
    }

    #[test]
    fn windows_json_by_key() {
        let mut m = HashMap::new();
        assert_eq!(windows_json(&m, &[], 0), "{}");
        m.insert("a".to_string(), json!([{ "subject": "x" }]));
        m.insert("b".to_string(), json!([]));
        let v: Value = serde_json::from_str(&windows_json(&m, &[], 0)).unwrap();
        assert_eq!(v, json!({ "a": [{ "subject": "x" }], "b": [] }));
        // A failed read stays an error (not an empty week), with events
        // just made or not.
        m.insert("c".to_string(), json!({ "error": "HTTP 503" }));
        let made = Pending {
            event: json!({ "id": "AAMkMT9", "subject": "New" }),
            made_ms: 0,
        };
        let v: Value =
            serde_json::from_str(&windows_json(&m, std::slice::from_ref(&made), 1)).unwrap();
        assert_eq!(v["c"], json!({ "error": "HTTP 503" }));
    }

    // A window with its events keeps them through a failed refresh; one with
    // none yet, or an error, takes the error.
    #[test]
    fn a_failed_refresh_keeps_a_windows_events() {
        assert!(keeps_events_on_failure(Some(&json!([{ "subject": "x" }]))));
        assert!(keeps_events_on_failure(Some(&json!([]))));
        assert!(!keeps_events_on_failure(None));
        assert!(!keeps_events_on_failure(Some(
            &json!({ "error": "HTTP 503" })
        )));
    }

    #[test]
    fn a_calendar_window_shows_a_made_event_until_its_read_has_it() {
        let made = Pending {
            event: json!({ "id": "AAMkMT1", "ical_uid": "040000-1", "subject": "New" }),
            made_ms: 1_000,
        };
        let mut m = HashMap::new();
        m.insert(
            "w".to_string(),
            json!([{ "id": "g1", "ical_uid": "040000-0" }]),
        );
        let v: Value =
            serde_json::from_str(&windows_json(&m, std::slice::from_ref(&made), 5_000)).unwrap();
        assert_eq!(v["w"].as_array().unwrap().len(), 2);
        assert_eq!(v["w"][1]["subject"], "New");
        // Shown only: the window's read is what it was.
        assert_eq!(m["w"].as_array().unwrap().len(), 1);
        // A window read with it (Graph's id, the same iCalUId): its copy only.
        let read = json!([{ "id": "AAMkGraph", "ical_uid": "040000-1" }]);
        m.insert("w".to_string(), read.clone());
        let v: Value =
            serde_json::from_str(&windows_json(&m, std::slice::from_ref(&made), 9_000)).unwrap();
        assert_eq!(v["w"], read);
    }

    #[test]
    fn wanted_meetings_need_a_thread() {
        let w = wanted_meetings(
            r#"[{"threadId":"t1","callId":"c1"},{"threadId":"t2"},{"callId":"c3"},{"threadId":5}]"#,
        );
        assert_eq!(
            w,
            vec![("t1".into(), "c1".into()), ("t2".into(), String::new())]
        );
        assert!(wanted_meetings("not json").is_empty());
        assert!(wanted_meetings("[]").is_empty());
    }

    #[test]
    fn attendance_loading_keeps_the_same_meetings_history() {
        let prev = json!({ "key": "t|", "reports": [{ "callId": "a" }], "report": { "x": 1 } })
            .to_string();
        let s = attendance_loading(&prev, "t|", "b");
        assert_eq!(s["reports"], json!([{ "callId": "a" }]));
        assert_eq!(s["loading"], json!(true));
        assert_eq!(s["error"], json!(""));
        assert_eq!(s["callId"], json!("b"));
        let other = attendance_loading(&prev, "u|m", "");
        assert_eq!(
            other,
            json!({ "key": "u|m", "reports": [], "loading": true, "error": "", "callId": "" })
        );
        assert_eq!(attendance_loading("", "k", "")["key"], json!("k"));
    }

    #[test]
    fn report_call_id_by_call_or_ngc_id() {
        let reports = vec![
            json!({ "callId": "new", "ngcCallId": "ngc-new" }),
            json!({ "callId": "old", "ngcCallId": "ngc-old" }),
        ];
        assert_eq!(report_call_id(&reports, ""), "new");
        assert_eq!(report_call_id(&reports, "old"), "old");
        assert_eq!(report_call_id(&reports, "ngc-old"), "old");
        assert_eq!(report_call_id(&reports, "unknown"), "unknown");
        assert_eq!(report_call_id(&[], ""), "");
    }

    #[test]
    fn attendance_done_only_for_the_shown_meeting() {
        let loading = attendance_loading("", "t|", "").to_string();
        let ok = attendance_done(
            &loading,
            "t|",
            Ok((
                vec![json!({ "callId": "c" })],
                "c".into(),
                json!({ "summary": 1 }),
            )),
        )
        .unwrap();
        assert_eq!(ok["loading"], json!(false));
        assert_eq!(ok["callId"], json!("c"));
        assert_eq!(ok["report"], json!({ "summary": 1 }));
        let failed = attendance_done(&loading, "t|", Err("Forbidden".into())).unwrap();
        assert_eq!(failed["error"], json!("Forbidden"));
        assert_eq!(failed["loading"], json!(false));
        assert!(attendance_done(&loading, "other|", Err("x".into())).is_none());
    }
}
