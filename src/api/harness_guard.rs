// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The test harness's one choke point for calendar changes (TASK-0841).
//!
//! In a harness run (a test-harness build started with a harness flag: the
//! desktop sets it with [`set_harness_run`]), every request that changes
//! something in a calendar passes [`check`] before it is sent: Outlook on
//! the web's service.svc actions, OWS, Teams' middle tier's calendar
//! requests (through [`GuardedSend`]) and Graph's calendar writes (through
//! [`crate::api::client::TeamsClient`]'s write methods). It gathers
//! everyone the request reaches: the people its body names, and the
//! people already on the event it acts on (organizer and attendees) or the
//! members of the team whose calendar it writes. It refuses unless every
//! one is an OST test account, and refuses when any of them can't be read.
//! The per-action code only builds requests; this decides. Off in a normal
//! run: real users invite anyone.
//!
//! Its scope is the calendar, and Graph's Teams meetings (onlineMeetings)
//! whose body names participants: its classification passes every other
//! request untouched, harness run or not (Graph's chat posts, reactions,
//! presence and files, a Teams meeting without participants, the middle
//! tier's chats). Chats' and calls' safety in a
//! harness run comes from the harness's choice of test-only chats (#662),
//! not from here.

use anyhow::{Result, bail};
use reqwest::Method;
use reqwest::header::HeaderMap;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};

static HARNESS_RUN: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
thread_local! {
    static TEST_RUN: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Turns the check on for this process (the desktop, at start, for a
/// harness run: [`harness_flags`]).
pub fn set_harness_run(on: bool) {
    HARNESS_RUN.store(on, Ordering::Relaxed);
}

/// Whether this is a harness run.
pub fn harness_run() -> bool {
    #[cfg(test)]
    if let Some(on) = TEST_RUN.with(std::cell::Cell::get) {
        return on;
    }
    HARNESS_RUN.load(Ordering::Relaxed)
}

/// A test's own harness run (this thread only).
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn harness_run_in_tests(on: bool) {
    TEST_RUN.with(|c| c.set(Some(on)));
}

/// OST's ordinary options (a release build takes them too: the desktop's
/// release_argument_error): no harness run.
const ORDINARY_OPTIONS: &[&str] = &[
    "--help",
    "--version",
    "--room",
    "--print-policy",
    "--autostart",
    "--check-web",
];

/// Whether a launch is a harness run: a test-harness build started with a
/// harness flag (an argument "--…" other than OST's ordinary options).
/// Never in a normal build.
pub fn harness_flags(harness_build: bool, args: &[String]) -> bool {
    harness_build
        && args
            .iter()
            .any(|a| a.starts_with("--") && !ORDINARY_OPTIONS.contains(&a.as_str()))
}

/// The keys whose string is a person's address in a request's JSON.
const ADDRESS_KEYS: &[&str] = &[
    "address",
    "email",
    "emailaddress",
    "mail",
    "upn",
    "userprincipalname",
    "organizeraddress",
    "emailaddressstring",
];

/// An OST test account: the test tenant's (ost-…@scnetsolutions.com), or
/// one of the addresses in OST_HARNESS_ACCOUNTS (comma separated: the
/// personal test accounts, kept out of the source).
pub fn is_test_account(address: &str) -> bool {
    is_test_account_in(address, extra_test_accounts())
}

/// OST_HARNESS_ACCOUNTS's addresses (lower case): the test accounts
/// besides the test tenant's (the pages' guard gets them too).
pub fn extra_test_accounts() -> &'static [String] {
    static EXTRA: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    EXTRA.get_or_init(|| {
        std::env::var("OST_HARNESS_ACCOUNTS")
            .unwrap_or_default()
            .split(',')
            .map(|a| a.trim().to_ascii_lowercase())
            .filter(|a| a.contains('@'))
            .collect()
    })
}

/// [`is_test_account`] with its extra addresses given.
fn is_test_account_in(address: &str, extra: &[String]) -> bool {
    let a = address
        .trim()
        .trim_start_matches("mailto:")
        .trim_start_matches("SMTP:")
        .trim_start_matches("smtp:")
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
/// mail address): it can't be checked.
fn mri_only(m: &serde_json::Map<String, Value>) -> bool {
    m.get("mri")
        .and_then(Value::as_str)
        .is_some_and(|r| r.starts_with("8:"))
        && !m.iter().any(|(k, x)| {
            ADDRESS_KEYS.contains(&k.to_ascii_lowercase().as_str())
                && x.as_str().is_some_and(|s| s.contains('@'))
        })
}

/// Whether an object is a Teams meeting's participant named only by their
/// directory id (Graph's meetingParticipantInfo with an identity and no
/// upn): it can't be checked.
fn identity_only(m: &serde_json::Map<String, Value>) -> bool {
    m.get("identity").and_then(|i| i.get("user")).is_some()
        && !m.iter().any(|(k, x)| {
            ADDRESS_KEYS.contains(&k.to_ascii_lowercase().as_str())
                && x.as_str().is_some_and(|s| s.contains('@'))
        })
}

/// The people a JSON value names who aren't OST test accounts (addresses;
/// a person known only by an MRI or a directory id counts as one).
pub fn non_test_addresses(v: &Value) -> Vec<String> {
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                if mri_only(m) {
                    out.push(m["mri"].as_str().unwrap_or_default().to_string());
                }
                if identity_only(m) {
                    out.push("identity-only participant".to_string());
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
    walk(v, &mut out);
    out
}

/// What a calendar change reaches besides the people its body names.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Target {
    /// No existing event or team (a new event, a setting).
    Nothing,
    /// An event by its Graph or Outlook id (Outlook's EWS ids taken to
    /// Graph's form), or a personal account's middle-tier objectId.
    Event(String),
    /// An event by its iCalUId (Teams' middle tier's calendar requests).
    ICalUid(String),
    /// A team's calendar, by its group id: its members, and the people
    /// of the event the request names in it (by id or iCalUId), if any.
    Group(String, Option<String>),
    /// A team's calendar, by its group mailbox (the middle tier's
    /// groups/smtp:…), and the event the request names in it.
    GroupMail(String, Option<String>),
}

/// Outlook's service.svc actions that change nothing.
fn owa_reads(action: &str) -> bool {
    action.starts_with("Get") || action.starts_with("Find") || action.starts_with("Subscribe")
}

/// An EWS id in Graph's form: the same base64 URL-safe, its padding kept
/// (Graph's ids keep their `=`; without it the id is malformed, TASK-0869).
fn rest_id(ews: &str) -> String {
    ews.replace('/', "-").replace('+', "_")
}

/// The fields of an Outlook action's body that name an event (not a
/// calendar group's or a folder's ItemId, which share its type).
const EVENT_ID_KEYS: &[&str] = &[
    "EventId",
    "ItemId",
    "ParentItemId",
    "CalendarItemId",
    "AssociatedCalendarItemId",
];

/// The event an Outlook action's body names: the first ItemId:#Exchange
/// under one of [`EVENT_ID_KEYS`] (EventId, an ItemChange's ItemId…).
fn owa_event(body: &Value) -> Option<String> {
    fn id_of(v: &Value) -> Option<String> {
        (v.get("__type").and_then(Value::as_str) == Some("ItemId:#Exchange"))
            .then(|| v.get("Id").and_then(Value::as_str))
            .flatten()
            .filter(|i| !i.is_empty())
            .map(rest_id)
    }
    fn walk(v: &Value) -> Option<String> {
        match v {
            Value::Object(m) => m.iter().find_map(|(k, x)| {
                if EVENT_ID_KEYS.contains(&k.as_str()) {
                    id_of(x).or_else(|| walk(x))
                } else {
                    walk(x)
                }
            }),
            Value::Array(a) => a.iter().find_map(walk),
            _ => None,
        }
    }
    walk(body)
}

/// Whether an Outlook gateway GraphQL body only reads (every operation a
/// query, as the work plan's and colleagues' schedules are; a mutation
/// changes something).
fn graphql_reads(body: &Value) -> bool {
    let ops: Vec<&Value> = match body {
        Value::Array(a) => a.iter().collect(),
        v => vec![v],
    };
    !ops.is_empty()
        && ops.iter().all(|o| {
            o["query"].as_str().is_some_and(|q| {
                let q = q.trim_start();
                q.starts_with("query") || q.starts_with('{')
            })
        })
}

/// Whether a request is a calendar change, and what it reaches beyond its
/// body; None for a read or for something that isn't a calendar's.
pub(crate) fn classify(
    method: &Method,
    url: &reqwest::Url,
    headers: &HeaderMap,
    body: &Value,
) -> Option<Target> {
    if *method == Method::GET || *method == Method::HEAD || *method == Method::OPTIONS {
        return None;
    }
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    let segs: Vec<String> = url
        .path_segments()
        .map(|s| s.map(|x| x.to_string()).collect())
        .unwrap_or_default();
    let lower: Vec<String> = segs.iter().map(|s| s.to_ascii_lowercase()).collect();
    let last = lower.last().cloned().unwrap_or_default();
    let has = |k: &str| lower.iter().any(|s| s == k);
    match host.as_str() {
        "graph.microsoft.com" => {
            // A Teams meeting made or changed through Graph invites the
            // participants its body names: in scope when it names any.
            if lower.iter().any(|s| s == "onlinemeetings") {
                return body.get("participants").map(|_| Target::Nothing);
            }
            // (Free/busy and time suggestions are reads, sent as POSTs.)
            if ["getschedule", "findmeetingtimes"].contains(&last.as_str()) {
                return None;
            }
            let calendar = lower.iter().any(|s| {
                s == "events"
                    || s == "calendar"
                    || s == "calendars"
                    || s == "calendarview"
                    || s == "calendargroups"
            });
            if !calendar {
                return None;
            }
            if lower.get(1).map(String::as_str) == Some("groups") {
                let event = lower
                    .iter()
                    .position(|s| s == "events")
                    .and_then(|i| segs.get(i + 1).cloned());
                return Some(Target::Group(
                    segs.get(2).cloned().unwrap_or_default(),
                    event,
                ));
            }
            match lower.iter().position(|s| s == "events") {
                Some(i) if i + 1 < segs.len() => Some(Target::Event(segs[i + 1].clone())),
                _ => Some(Target::Nothing),
            }
        }
        "outlook.office.com" | "outlook.office365.com" => {
            if has("startupdata.ashx") || has("lang.owa") || last == "findmeetingtimes" {
                return None;
            }
            if has("graphql") && graphql_reads(body) {
                return None;
            }
            if has("service.svc") {
                let action = url
                    .query_pairs()
                    .find(|(k, _)| k == "action")
                    .map(|(_, v)| v.to_string())
                    .or_else(|| {
                        headers
                            .get("action")
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_string)
                    })
                    .unwrap_or_default();
                if owa_reads(&action) {
                    return None;
                }
            }
            Some(owa_event(body).map_or(Target::Nothing, Target::Event))
        }
        _ if (host.ends_with("teams.microsoft.com")
            || host.ends_with("teams.cloud.microsoft")
            || host.ends_with("teams.live.com"))
            && has("mt") =>
        {
            if !has("calendars") && !has("groups") {
                return None;
            }
            if last == "schedules" || last == "findmeetingtimes" {
                return None;
            }
            if let Some(g) = segs.iter().find_map(|s| s.strip_prefix("smtp:")) {
                let event = lower
                    .iter()
                    .position(|s| s == "events")
                    .and_then(|i| segs.get(i + 1).cloned());
                return Some(Target::GroupMail(g.to_string(), event));
            }
            match lower.iter().position(|s| s == "events") {
                Some(i) if i + 1 < segs.len() => {
                    let x = &segs[i + 1];
                    if x.len() >= 32 && x.bytes().all(|b| b.is_ascii_hexdigit()) {
                        Some(Target::ICalUid(x.clone()))
                    } else {
                        Some(Target::Event(x.clone()))
                    }
                }
                _ => Some(Target::Nothing),
            }
        }
        _ => None,
    }
}

/// The people a target reaches, as read now.
async fn people(target: &Target) -> Result<Value> {
    use crate::api::client::TeamsClient;
    if *target == Target::Nothing {
        return Ok(json!([]));
    }
    let client = TeamsClient::new().await?;
    match target {
        Target::Nothing => Ok(json!([])),
        Target::Event(id) => crate::api::calendar::event_people(&client, id).await,
        Target::ICalUid(uid) => crate::api::calendar::event_people_by_ical(&client, uid).await,
        Target::Group(gid, event) => team_and_event(&client, gid, event.as_deref()).await,
        Target::GroupMail(mail, event) => {
            let gid = crate::api::calendar::group_id_of_mail(&client, mail).await?;
            team_and_event(&client, &gid, event.as_deref()).await
        }
    }
}

/// A team's members and, when the request names one, its event's people
/// (a channel meeting's attendees need not be members).
async fn team_and_event(
    client: &crate::api::client::TeamsClient,
    gid: &str,
    event: Option<&str>,
) -> Result<Value> {
    let members = crate::api::calendar::team_member_addresses(client, gid).await?;
    let event = match event {
        Some(e) => crate::api::calendar::group_event_people(client, gid, e).await?,
        None => json!([]),
    };
    Ok(json!([members, event]))
}

/// The body a request sends as JSON: its body, or Outlook's
/// x-owa-urlpostdata header (URL-encoded JSON); Null when neither is JSON.
fn request_json(headers: &HeaderMap, body: Option<&[u8]>) -> Value {
    if let Some(v) = body.and_then(|b| serde_json::from_slice::<Value>(b).ok()) {
        return v;
    }
    headers
        .get("x-owa-urlpostdata")
        .and_then(|v| v.to_str().ok())
        .and_then(crate::text::percent_decode_strict)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null)
}

/// The decision ([`check`]) with the target's people given: refused unless
/// everyone the body names and everyone the target reaches is an OST test
/// account; people who couldn't be read (Err) refuse too.
pub(crate) fn decide(what: &str, body: &Value, people: Result<&Value, String>) -> Result<()> {
    let mut bad = non_test_addresses(body);
    match people {
        Ok(p) => bad.extend(non_test_addresses(p)),
        Err(e) => bail!("Refused in a test run: {what} reaches people who couldn't be read ({e})"),
    }
    if !bad.is_empty() {
        bail!(
            "Refused in a test run: {what} reaches {} people who aren't OST test accounts",
            bad.len()
        );
    }
    Ok(())
}

/// The choke point: in a harness run, a calendar change goes ahead only if
/// everyone it reaches is an OST test account. A read, a request that
/// isn't a calendar's, or a normal run passes untouched.
pub async fn check(
    method: &Method,
    url: &reqwest::Url,
    headers: &HeaderMap,
    body: Option<&[u8]>,
) -> Result<()> {
    if !harness_run() {
        return Ok(());
    }
    let json = request_json(headers, body);
    let Some(target) = classify(method, url, headers, &json) else {
        return Ok(());
    };
    let what = format!(
        "{method} {}{}",
        url.host_str().unwrap_or_default(),
        url.path()
    );
    let read = people(&target).await.map_err(|e| e.to_string());
    let r = decide(&what, &json, read.as_ref().map_err(String::clone));
    if let Err(e) = &r {
        tracing::warn!("{e}");
    }
    r
}

/// A request sent through the choke point ([`check`] first in a harness
/// run): the calendar code's Outlook, OWS and middle-tier requests.
pub trait GuardedSend {
    fn send_guarded(self) -> impl std::future::Future<Output = Result<reqwest::Response>> + Send;
    /// [`GuardedSend::send_guarded`] for Graph's writes, timed as the
    /// client's other Graph requests ([`crate::net::TimedSend`]).
    fn send_timed_guarded(
        self,
    ) -> impl std::future::Future<Output = Result<reqwest::Response>> + Send;
    /// A read the check itself makes to learn who an event reaches (a
    /// personal event's middle-tier GET): sent as it is, never checked (a
    /// read changes nothing, and checking it would loop), refused unless it
    /// is a GET.
    fn send_read(self) -> impl std::future::Future<Output = Result<reqwest::Response>> + Send;
}

impl GuardedSend for reqwest::RequestBuilder {
    async fn send_guarded(self) -> Result<reqwest::Response> {
        if !harness_run() {
            return Ok(self.send().await?);
        }
        let (client, request) = self.build_split();
        let request = request?;
        check(
            request.method(),
            request.url(),
            request.headers(),
            request.body().and_then(|b| b.as_bytes()),
        )
        .await?;
        Ok(client.execute(request).await?)
    }

    async fn send_read(self) -> Result<reqwest::Response> {
        let (client, request) = self.build_split();
        let request = request?;
        if request.method() != Method::GET {
            bail!("Not a read: {}", request.method());
        }
        Ok(client.execute(request).await?)
    }

    async fn send_timed_guarded(self) -> Result<reqwest::Response> {
        if !harness_run() {
            return Ok(crate::net::TimedSend::send_timed(self).await?);
        }
        let (client, request) = self.build_split();
        let request = request?;
        check(
            request.method(),
            request.url(),
            request.headers(),
            request.body().and_then(|b| b.as_bytes()),
        )
        .await?;
        // (Timed as the client's other Graph requests: the perf tools
        // count a harness run's requests too.)
        let builder = reqwest::RequestBuilder::from_parts(client, request);
        Ok(crate::net::TimedSend::send_timed(builder).await?)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "harness_guard_tests.rs"]
mod tests;
