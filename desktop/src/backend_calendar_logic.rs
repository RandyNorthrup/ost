// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Calendar domain's decisions, apart from its Qt glue
//! (backend_calendar.rs), so they're unit-tested.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::tr;

/// Take a calendar action's `_from` (the calendar that asked: a Calendar
/// window's key, none for the main window's) out of its args.
pub(crate) fn take_from(args: &mut Value) -> String {
    args.as_object_mut()
        .and_then(|o| o.remove("_from"))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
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

/// calendar_windows_json from each window's events: {key: [events]}, with
/// the events just made that a window's read doesn't have yet (shown only:
/// a window's copy is no read, so it ends no wait).
pub(crate) fn windows_json(
    events: &HashMap<String, Value>,
    pending: &[Pending],
    now_ms: u64,
) -> String {
    let all: serde_json::Map<String, Value> = events
        .iter()
        .map(|(k, v)| (k.clone(), merge_pending(v, pending, now_ms).0))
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

/// The calendar actions that send to other people: an invitation, an
/// update, a forward, a cancellation, a proposal (TASK-0841).
const SENDS: &[&str] = &["schedule", "update", "forward", "cancel", "propose"];

/// The keys whose string is a person's address in a calendar action's
/// arguments (the form's attendees, Forward's people, an event's).
const ADDRESS_KEYS: &[&str] = &[
    "address",
    "email",
    "emailaddress",
    "mail",
    "upn",
    "userprincipalname",
];

/// An OST test account: the test tenant's (ost-…@scnetsolutions.com), or
/// one of the addresses in OST_HARNESS_ACCOUNTS (comma separated: the
/// personal test accounts, kept out of the source).
pub(crate) fn is_test_account(address: &str) -> bool {
    static EXTRA: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let extra = EXTRA.get_or_init(|| {
        std::env::var("OST_HARNESS_ACCOUNTS")
            .unwrap_or_default()
            .split(',')
            .map(|a| a.trim().to_ascii_lowercase())
            .filter(|a| a.contains('@'))
            .collect()
    });
    is_test_account_in(address, extra)
}

/// [`is_test_account`] with its extra addresses given.
fn is_test_account_in(address: &str, extra: &[String]) -> bool {
    let a = address
        .trim()
        .trim_start_matches("mailto:")
        .to_ascii_lowercase();
    extra.contains(&a)
        || a.split_once('@').is_some_and(|(local, domain)| {
            domain == "scnetsolutions.com"
                && local.strip_prefix("ost-").is_some_and(|rest| {
                    !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
        })
}

/// Whether a bare string reads as a mail address (not a thread id such as
/// 19:…@thread.v2, nor text).
fn mail_like(s: &str) -> bool {
    let s = s.trim().trim_start_matches("mailto:");
    s.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty()
            && !local.contains(':')
            && domain.contains('.')
            && !domain.starts_with("thread.")
            && !domain.starts_with("unq.")
            && !s.chars().any(char::is_whitespace)
    })
}

/// Whether an object is a person known only by their Teams id (an MRI, no
/// mail address): a personal account's contact added from Teams.
fn mri_only(m: &serde_json::Map<String, Value>) -> bool {
    m.get("mri")
        .and_then(Value::as_str)
        .is_some_and(|r| r.starts_with("8:"))
        && !m.iter().any(|(k, x)| {
            ADDRESS_KEYS.contains(&k.to_ascii_lowercase().as_str())
                && x.as_str().is_some_and(|s| s.contains('@'))
        })
}

/// The addresses a calendar action's arguments name that aren't OST test
/// accounts; a person known only by an MRI counts as one (it can't be
/// checked).
pub(crate) fn non_test_addresses(args: &Value) -> Vec<String> {
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                if mri_only(m) {
                    out.push(m["mri"].as_str().unwrap_or_default().to_string());
                }
                for (k, x) in m {
                    match x.as_str() {
                        Some(s) if ADDRESS_KEYS.contains(&k.to_ascii_lowercase().as_str()) => {
                            if s.contains('@') && !is_test_account(s) {
                                out.push(s.trim().to_string());
                            }
                        }
                        Some(_) => {}
                        None => walk(x, out),
                    }
                }
            }
            Value::Array(a) => {
                for x in a {
                    match x.as_str() {
                        Some(s) if mail_like(s) && !is_test_account(s) => {
                            out.push(s.trim().to_string())
                        }
                        Some(_) => {}
                        None => walk(x, out),
                    }
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(args, &mut out);
    out
}

/// OST's ordinary options (a release build takes them too: main.rs's
/// release_argument_error): no harness run.
const ORDINARY_OPTIONS: &[&str] = &[
    "--help",
    "--version",
    "--room",
    "--print-policy",
    "--autostart",
    "--check-web",
];

/// Whether the refusal is on: a test-harness build started with a harness
/// flag (an argument "--…" other than OST's ordinary options). Never in a
/// normal build, so real users invite anyone (TASK-0841).
pub(crate) fn guard_active(harness_build: bool, args: &[String]) -> bool {
    harness_build
        && args
            .iter()
            .any(|a| a.starts_with("--") && !ORDINARY_OPTIONS.contains(&a.as_str()))
}

/// This run's [`guard_active`].
pub(crate) fn harness_run() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    guard_active(cfg!(feature = "test-harness"), &args)
}

/// Why a harness run refuses a calendar action (one that sends to people
/// and names someone who isn't an OST test account); None when it may go.
pub(crate) fn harness_refusal(active: bool, op: &str, args: &Value) -> Option<String> {
    if !active || !SENDS.contains(&op) {
        return None;
    }
    let bad = non_test_addresses(args);
    (!bad.is_empty()).then(|| {
        format!(
            "Refused in a test run: {op} names {} address(es) that aren't OST test accounts",
            bad.len()
        )
    })
}

/// Whether a calendar action sends something to the people already on
/// an event (its organizer, its attendees): an update (and whoever it
/// removes), a forward, a cancellation, a response or a new time, an email
/// reminder to all attendees. A harness run checks the event's own people
/// too, since the arguments don't name them all.
pub(crate) fn acts_on_event(op: &str, args: &Value) -> bool {
    match op {
        "update" | "forward" | "cancel" | "propose" => true,
        "respond" => args["send"].as_bool() != Some(false),
        "emailReminders" => args["reminders"]
            .as_array()
            .is_some_and(|r| r.iter().any(|x| x["sendOption"] == "AllAttendees")),
        _ => false,
    }
}

/// Whether a calendar action sends to people at all (to those its
/// arguments name, or to an event's or a team's own).
pub(crate) fn sends(op: &str, args: &Value) -> bool {
    SENDS.contains(&op) || acts_on_event(op, args)
}

/// The team a channel meeting's action names (its `teamId`, its event's
/// `team_id`, its form's channel's `teamId`); "" for none.
pub(crate) fn team_of(args: &Value) -> String {
    ["/teamId", "/event/team_id", "/form/channel/teamId"]
        .iter()
        .find_map(|p| {
            args.pointer(p)
                .and_then(Value::as_str)
                .filter(|i| !i.is_empty())
        })
        .unwrap_or_default()
        .to_string()
}

/// The event such an action names (its `event`'s id, else its `id`).
pub(crate) fn event_id_of(args: &Value) -> String {
    ["/event/id", "/id"]
        .iter()
        .find_map(|p| {
            args.pointer(p)
                .and_then(Value::as_str)
                .filter(|i| !i.is_empty())
        })
        .unwrap_or_default()
        .to_string()
}

/// Why a harness run refuses to act on an event whose people (as read:
/// its organizer and attendees, None when they couldn't be read) include
/// anyone who isn't an OST test account.
pub(crate) fn harness_refuses_people(active: bool, people: Option<&Value>) -> Option<String> {
    if !active {
        return None;
    }
    match people {
        None => Some("Refused in a test run: the event's people couldn't be read".to_string()),
        Some(p) => {
            let bad = non_test_addresses(p).len();
            (bad > 0).then(|| {
                format!(
                    "Refused in a test run: the event has {bad} people who aren't OST test accounts"
                )
            })
        }
    }
}

/// [`harness_refusal`] for createEvent's attendee list.
pub(crate) fn harness_refuses_attendees(active: bool, attendees: &[String]) -> Option<String> {
    let bad = attendees.iter().filter(|a| !is_test_account(a)).count();
    (active && bad > 0)
        .then(|| format!("Refused in a test run: {bad} attendee(s) that aren't OST test accounts"))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn only_ost_test_accounts_count_as_test_accounts() {
        for ok in [
            "ost-test1@scnetsolutions.com",
            "OST-Test5@ScNetSolutions.com",
            "mailto:ost-test-room@scnetsolutions.com",
            " ost-testpk@scnetsolutions.com ",
        ] {
            assert!(is_test_account(ok), "{ok}");
        }
        for bad in [
            "someone@scnetsolutions.com",
            "ost-test1@example.com",
            "ost-@scnetsolutions.com",
            "ost-test1@scnetsolutions.com.evil.example",
            "ost-te st@scnetsolutions.com",
            "",
        ] {
            assert!(!is_test_account(bad), "{bad}");
        }
    }

    #[test]
    fn a_harness_run_refuses_a_non_test_attendee_in_any_shape() {
        let form = json!({ "form": { "title": "x", "required": [{ "address": "ost-test5@scnetsolutions.com", "name": "OST Test 5" }],
            "optional": [{ "address": "Someone@Example.com", "name": "Someone" }] } });
        assert_eq!(
            non_test_addresses(&form),
            vec!["Someone@Example.com".to_string()]
        );
        assert!(harness_refusal(true, "schedule", &form).is_some_and(|w| w.contains("1 address")));
        let forward = json!({ "people": [{ "address": "a@b.example" }, { "address": "ost-test2@scnetsolutions.com" }] });
        assert!(harness_refusal(true, "forward", &forward).is_some());
        let plain = json!({ "attendees": ["x@y.example", "ost-test3@scnetsolutions.com"] });
        assert_eq!(non_test_addresses(&plain).len(), 1);
        let cancel = json!({ "event": { "id": "AAMk", "attendees": [{ "email": "z@y.example", "name": "Z" }] } });
        assert!(harness_refusal(true, "cancel", &cancel).is_some());
    }

    #[test]
    fn thread_ids_and_test_accounts_go_through() {
        let ok = json!({ "form": { "required": [{ "address": "ost-test5@scnetsolutions.com" }], "channel": "19:abc@thread.tacv2",
            "links": ["19:meeting_x@thread.v2", "48:notes@unq.gbl.spaces", "a sentence with @ in it"] }, "teamId": "19:t@thread.skype" });
        assert!(non_test_addresses(&ok).is_empty());
        assert_eq!(harness_refusal(true, "schedule", &ok), None);
        // (Reads never refuse: they send nothing.)
        assert_eq!(
            harness_refusal(
                true,
                "availability",
                &json!({ "people": [{ "address": "a@b.example" }] })
            ),
            None
        );
    }

    #[test]
    fn a_virtual_appointments_guests_are_checked() {
        // MeetingForm's guests: { displayName, emailAddress }.
        let va = json!({ "form": { "virtualAppointment": { "guests": [
            { "displayName": "Guest", "emailAddress": "guest@example.com" },
            { "displayName": "OST Test 5", "emailAddress": "ost-test5@scnetsolutions.com" } ] } } });
        assert_eq!(
            non_test_addresses(&va),
            vec!["guest@example.com".to_string()]
        );
        assert!(harness_refusal(true, "schedule", &va).is_some());
        // (Graph's attendee shape: emailAddress an object.)
        let graph = json!({ "attendees": [{ "emailAddress": { "address": "x@example.com", "name": "X" } }] });
        assert_eq!(non_test_addresses(&graph).len(), 1);
    }

    #[test]
    fn ordinary_options_make_no_harness_run() {
        for ordinary in [
            "--autostart",
            "--room",
            "--check-web",
            "--print-policy",
            "--version",
            "--help",
        ] {
            assert!(!guard_active(true, &[ordinary.to_string()]), "{ordinary}");
        }
        assert!(guard_active(
            true,
            &["--room".to_string(), "--cal-test".to_string()]
        ));
        assert!(!guard_active(
            false,
            &["--room".to_string(), "--cal-test".to_string()]
        ));
    }

    #[test]
    fn actions_on_an_event_check_its_own_people() {
        // The QML's shapes: CalendarView's propose and respond, MeetingForm's
        // update (the remaining attendees only), an email reminder to all
        // attendees; none names everyone the event's people are.
        let propose = json!({ "event": { "id": "AAMkP", "ical_uid": "040", "event_type": "singleInstance", "start_utc": "2026-12-17T21:00:00Z" },
            "response": "tentativelyAccepted", "start": "2026-12-17T22:00:00", "end": "2026-12-17T22:30:00", "send": true, "note": "n" });
        assert!(acts_on_event("propose", &propose));
        assert_eq!(event_id_of(&propose), "AAMkP");
        assert!(acts_on_event(
            "respond",
            &json!({ "id": "AAMk", "response": "accepted" })
        ));
        assert!(!acts_on_event(
            "respond",
            &json!({ "id": "AAMk", "send": false })
        ));
        let update = json!({ "id": "AAMkU", "form": { "required": [{ "address": "ost-test5@scnetsolutions.com" }] } });
        assert!(acts_on_event("update", &update));
        assert_eq!(event_id_of(&update), "AAMkU");
        assert!(acts_on_event(
            "emailReminders",
            &json!({ "id": "AAMkR", "reminders": [{ "sendOption": "AllAttendees", "message": "m" }] })
        ));
        assert!(!acts_on_event(
            "emailReminders",
            &json!({ "id": "AAMkR", "reminders": [{ "sendOption": "User" }] })
        ));
        assert!(!acts_on_event("schedule", &json!({})));
        // The event as read: removing its last non-test attendee is still refused.
        let people = json!({ "organizer": { "emailAddress": { "address": "ost-test6@scnetsolutions.com" } },
            "attendees": [{ "emailAddress": { "address": "ost-test5@scnetsolutions.com" } }, { "emailAddress": { "address": "someone@example.com" } }] });
        assert!(
            harness_refuses_people(true, Some(&people)).is_some_and(|w| w.contains("1 people"))
        );
        let tests_only = json!({ "organizer": { "emailAddress": { "address": "ost-test6@scnetsolutions.com" } },
            "attendees": [{ "emailAddress": { "address": "ost-test5@scnetsolutions.com" } }] });
        assert_eq!(harness_refuses_people(true, Some(&tests_only)), None);
        assert!(harness_refuses_people(true, None).is_some_and(|w| w.contains("couldn't be read")));
        assert_eq!(harness_refuses_people(false, Some(&people)), None);
        assert_eq!(harness_refuses_people(false, None), None);
    }

    #[test]
    fn extra_test_accounts_come_from_the_environment_list() {
        let extra = vec!["ost.personal.x@outlook.example".to_string()];
        assert!(is_test_account_in("OST.Personal.X@Outlook.example", &extra));
        assert!(!is_test_account_in("someone@outlook.example", &extra));
        assert!(is_test_account_in("ost-test2@scnetsolutions.com", &[]));
    }

    #[test]
    fn a_channel_meetings_team_is_found_in_each_shape() {
        assert_eq!(
            team_of(&json!({ "event": { "id": "x", "team_id": "t1" }, "teamId": "" })),
            "t1"
        );
        assert_eq!(team_of(&json!({ "teamId": "t2" })), "t2");
        assert_eq!(
            team_of(
                &json!({ "form": { "channel": { "teamId": "t3", "channelId": "19:c@thread.tacv2" } } })
            ),
            "t3"
        );
        assert_eq!(team_of(&json!({ "form": {} })), "");
        assert!(
            sends("schedule", &json!({}))
                && sends("respond", &json!({}))
                && !sends("availability", &json!({}))
        );
        // A team's members as read (mail, else their sign-in name).
        let members = json!([{ "address": "ost-test2@scnetsolutions.com" }, { "address": "someone@example.com" }]);
        assert!(harness_refuses_people(true, Some(&members)).is_some());
        assert_eq!(
            harness_refuses_people(
                true,
                Some(&json!([{ "address": "ost-test2@scnetsolutions.com" }]))
            ),
            None
        );
    }

    #[test]
    fn a_person_known_only_by_an_mri_is_refused() {
        // PersonalEventPage's attendees: { address: "", mri, name }.
        let page = json!({ "attendees": [{ "address": "", "mri": "8:live:someone", "name": "Someone" },
            { "address": "ost-test2@scnetsolutions.com", "mri": "8:orgid:abc", "name": "OST Test 2" }] });
        assert_eq!(
            non_test_addresses(&page),
            vec!["8:live:someone".to_string()]
        );
        assert!(harness_refusal(true, "update", &page).is_some());
    }

    #[test]
    fn a_normal_build_never_refuses() {
        let real = json!({ "form": { "required": [{ "address": "a.person@example.com" }] } });
        let flags = vec!["--cal-test".to_string()];
        // A normal (release) build: off whatever it was started with.
        assert!(!guard_active(false, &flags));
        assert!(!guard_active(false, &[]));
        assert_eq!(
            harness_refusal(guard_active(false, &flags), "schedule", &real),
            None
        );
        assert_eq!(
            harness_refuses_attendees(
                guard_active(false, &flags),
                &["a.person@example.com".to_string()]
            ),
            None
        );
        // A test-harness build started without harness flags (or with just a link): off too.
        assert!(!guard_active(true, &[]));
        assert!(!guard_active(
            true,
            &["msteams:/l/meetup-join/19%3ameeting_a%40thread.v2/0".to_string()]
        ));
        // A harness run: on.
        assert!(guard_active(true, &flags));
        assert!(harness_refusal(guard_active(true, &flags), "schedule", &real).is_some());
        assert!(harness_refuses_attendees(true, &["a.person@example.com".to_string()]).is_some());
        assert_eq!(
            harness_refuses_attendees(true, &["ost-test2@scnetsolutions.com".to_string()]),
            None
        );
        // This test binary is no harness run (cargo test's own arguments aside).
        assert!(!harness_run() || cfg!(feature = "test-harness"));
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
