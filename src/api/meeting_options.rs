// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A meeting's options (Teams' Meeting options dialog, captured from Teams
//! desktop on 2026-11-10): `GET {mt}/beta/meetings/v1/options/{tenant}/
//! {organizer}/{thread}/0/0?monarch=true` lists every option (`name`,
//! `type`, `values`, `currentValue`, `category`, `isDisabled`); Apply POSTs
//! all of them back to the same URL, each in its type's shape, and the
//! reply carries them again with `success` on each.
//!
//! The thread goes in the path with its `:` as `_` (`19_meeting_…`), as
//! the dialog sends it, then the meeting's message id twice: `0/0` for a
//! scheduled meeting, the meeting post's id for a channel meeting
//! (`19_…@thread.tacv2/1794372973956/1794372973956`).

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use super::client::TeamsClient;

/// The meeting's Facilitator option's path (captured from Teams on the
/// web, 2026-11-16): `/beta/meetings/v1/facilitator/options/{organizer}/
/// {thread}/{message}?monarch=true`, the thread as it is.
pub fn facilitator_path(organizer: &str, thread: &str, message: &str) -> String {
    format!("/beta/meetings/v1/facilitator/options/{organizer}/{thread}/{message}?monarch=true")
}

/// Teams' More ▸ Facilitator ▸ Turn on / Turn off Facilitator:
/// `POST …/facilitator/options/…` with `{"options": [{"name":
/// "IsGroupCopilotEnabled", "type": "Boolean", "currentValue": on}]}`;
/// the reply lists the option as saved.
pub async fn set_facilitator(
    client: &TeamsClient,
    tenant: &str,
    organizer: &str,
    thread: &str,
    message: &str,
    on: bool,
) -> Result<bool> {
    check_ids(tenant, organizer, thread, message)?;
    let (base, token) = super::tabs::middle_tier(client).await?;
    let v: Value = client
        .http()
        .post(format!("{base}{}", facilitator_path(organizer, thread, message)))
        .bearer_auth(&token)
        .json(&json!({"options": [{"name": "IsGroupCopilotEnabled", "type": "Boolean", "currentValue": on}]}))
        .send()
        .await?
        .error_for_status()
        .context("Facilitator")?
        .json()
        .await?;
    if v["success"] != json!(true) {
        bail!("Facilitator wasn't changed");
    }
    Ok(v.pointer("/options/0/currentValue")
        .and_then(Value::as_bool)
        .unwrap_or(on))
}

/// The options URL's path under the middle tier.
pub fn options_path(tenant: &str, organizer: &str, thread: &str, message: &str) -> String {
    format!(
        "/beta/meetings/v1/options/{tenant}/{organizer}/{}/{message}/{message}?monarch=true",
        thread.replace(':', "_")
    )
}

pub(crate) fn check_ids(tenant: &str, organizer: &str, thread: &str, message: &str) -> Result<()> {
    let guid = |s: &str| uuid::Uuid::parse_str(s).is_ok();
    let thread_ok = thread.starts_with("19:")
        && (thread.ends_with("@thread.v2") || thread.ends_with("@thread.tacv2"))
        && thread[3..]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-=@.".contains(c));
    let message_ok = !message.is_empty() && message.bytes().all(|b| b.is_ascii_digit());
    if !guid(tenant) || !guid(organizer) || !thread_ok || !message_ok {
        bail!("Not a meeting");
    }
    Ok(())
}

/// The meeting's options and its invitees (whom the people pickers
/// offer: `{mri, upn, objectId, tenantId, meetingRole, ...}`; Teams'
/// dialog resolves their names itself).
/// `translations` holds the dialog's strings by key
/// (`meetingsOptions_<option>[_<value>]_Info` and the like).
#[derive(Debug, Clone, Default)]
pub struct MeetingOptions {
    pub options: Vec<Value>,
    pub invitees: Vec<Value>,
    pub translations: Value,
}

impl MeetingOptions {
    fn from_reply(v: &Value) -> Self {
        let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
        MeetingOptions {
            options: list("options"),
            invitees: list("invitees"),
            translations: v["translations"].clone(),
        }
    }
}

/// The meeting's options, as Teams lists them.
pub async fn get(
    client: &TeamsClient,
    tenant: &str,
    organizer: &str,
    thread: &str,
    message: &str,
) -> Result<MeetingOptions> {
    check_ids(tenant, organizer, thread, message)?;
    let (base, token) = super::tabs::middle_tier(client).await?;
    // Teams asks in its app language: the reply's `translations` (the
    // dialog's labels and descriptions) come back in it.
    let mut req = client
        .http()
        .get(format!(
            "{base}{}",
            options_path(tenant, organizer, thread, message)
        ))
        .bearer_auth(&token);
    let lang = crate::i18n::locale();
    if !lang.is_empty() {
        req = req.header("accept-language", lang);
    }
    let v: Value = req
        .send()
        .await?
        .error_for_status()
        .context("Meeting options")?
        .json()
        .await?;
    Ok(MeetingOptions::from_reply(&v))
}

/// The meeting's lobby chat (Teams' organizers messaging people in the
/// lobby; captured from Teams desktop 2026-11-11): `POST {mt}/beta/
/// meetings/lobby/getOrCreateLobbyChatThreadId` with `{messageId,
/// organizerId, tenantId, threadId}` answers `{lobbyThreadId}`, a
/// LobbyChat thread the people waiting join as masked, read-only members.
pub async fn lobby_chat_thread(
    client: &TeamsClient,
    tenant: &str,
    organizer: &str,
    thread: &str,
    message: &str,
) -> Result<String> {
    check_ids(tenant, organizer, thread, message)?;
    let (base, token) = super::tabs::middle_tier(client).await?;
    let v: Value = client
        .http()
        .post(format!("{base}/beta/meetings/lobby/getOrCreateLobbyChatThreadId"))
        .bearer_auth(&token)
        .json(&json!({ "messageId": message, "organizerId": organizer, "tenantId": tenant, "threadId": thread }))
        .send()
        .await?
        .error_for_status()
        .context("Lobby chat")?
        .json()
        .await?;
    let id = v["lobbyThreadId"].as_str().unwrap_or_default();
    if !id.starts_with("19:") || !id.ends_with("@thread.v2") {
        bail!("No lobby chat");
    }
    Ok(id.to_string())
}

/// A picked person as Teams' pickers send them: `upn`, `mri`, `objectId`,
/// `userType` ("Member") and the `tenantId` when known.
pub fn picked_person(p: &Value) -> Value {
    let mut out = json!({
        "upn": p["upn"], "mri": p["mri"], "objectId": p["objectId"],
        "userType": p.get("userType").filter(|t| t.is_string()).cloned().unwrap_or(json!("Member")),
    });
    if let Some(t) = p.get("tenantId").filter(|t| t.is_string()) {
        out["tenantId"] = t.clone();
    }
    out
}

/// One option as Apply sends it back: its name and type, the value (people
/// pickers send `selectedPeople`), `isRecommended: null`, plus the fields
/// Teams adds for its type.
pub fn post_option(o: &Value, value: Option<&Value>) -> Value {
    let name = o["name"].clone();
    let ty = o["type"].as_str().unwrap_or_default();
    let current = value.cloned().unwrap_or_else(|| o["currentValue"].clone());
    match ty {
        "PeopleSelection" | "PresenterSelection" => json!({
            "name": name, "type": ty,
            "selectedPeople": value
                .or_else(|| o.get("selectedPeople"))
                .and_then(|v| v.as_array())
                .map(|people| people.iter().map(picked_person).collect::<Vec<_>>())
                .unwrap_or_default(),
            "isValid": true, "isRecommended": null,
        }),
        "Interpretation" => json!({
            "name": name, "type": ty, "currentValue": current,
            "isValid": true, "category": o["category"], "isRecommended": null,
        }),
        "ExternalFeed" => json!({
            "name": name, "type": ty, "currentValue": current,
            "refreshKey": false,
            "isBackupEnabled": o.get("isBackupEnabled").cloned().unwrap_or(json!(false)),
            "sslEnabled": o.get("sslEnabled").cloned().unwrap_or(json!(false)),
            "isRecommended": null,
        }),
        _ => json!({ "name": name, "type": ty, "currentValue": current, "isRecommended": null }),
    }
}

/// Apply's body: every option, with `changes` (name, new value) applied.
pub fn post_body(options: &[Value], changes: &[(&str, Value)]) -> Value {
    // An option the reply lists twice (MeetingSpokenLanguage, seen
    // 2026-11-24) goes once: the service refuses a repeated key.
    let mut seen = std::collections::HashSet::new();
    json!({
        "options": options
            .iter()
            .filter(|o| seen.insert(o["name"].as_str().unwrap_or_default().to_string()))
            .map(|o| {
                let change = changes.iter().find(|(n, _)| o["name"].as_str() == Some(*n)).map(|(_, v)| v);
                post_option(o, change)
            })
            .collect::<Vec<_>>()
    })
}

/// Save options (Teams' Apply): re-reads them, applies `changes` and posts
/// the whole set. Returns the options as saved. A people picker's value
/// is its list of people (`{mri, upn, objectId, tenantId}`).
pub async fn set(
    client: &TeamsClient,
    tenant: &str,
    organizer: &str,
    thread: &str,
    message: &str,
    changes: &[(&str, Value)],
) -> Result<MeetingOptions> {
    let before = get(client, tenant, organizer, thread, message).await?;
    let options = before.options;
    for (name, _) in changes {
        if !options.iter().any(|o| o["name"].as_str() == Some(*name)) {
            bail!("This meeting has no option {name}");
        }
    }
    let (base, token) = super::tabs::middle_tier(client).await?;
    let resp = client
        .http()
        .post(format!(
            "{base}{}",
            options_path(tenant, organizer, thread, message)
        ))
        .bearer_auth(&token)
        .json(&post_body(&options, changes))
        .send()
        .await?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(Refused::new(status, &text).into());
    }
    let v: Value = serde_json::from_str(&text).context("Meeting options")?;
    if v["success"] != json!(true) {
        bail!("Meeting options weren't saved");
    }
    // The reply lists the options; the invitees and strings only when it
    // has them.
    let mut saved = MeetingOptions::from_reply(&v);
    if v.get("invitees").is_none() {
        saved.invitees = before.invitees;
    }
    if !saved.translations.is_object() {
        saved.translations = before.translations;
    }
    Ok(saved)
}

/// A personal meeting's options path (Teams for personal use's Meeting
/// options dialog, captured on teams.live.com 2026-11-29): `{mt}/beta/
/// meetings/v2/options/<meeting ID>`, the ID being the
/// `teams.live.com/meet/<ID>` link's digits. The reply has the work
/// dialog's shape (`options` with `values`, `currentValue`, `category`,
/// `isDisabled`, plus `isPremium` on what a free plan can't change, and
/// `translations`); Apply POSTs every option back, as for work meetings.
pub fn personal_options_path(meeting_id: &str) -> Result<String> {
    if meeting_id.is_empty() || !meeting_id.bytes().all(|b| b.is_ascii_digit()) {
        bail!("Not a meeting ID");
    }
    Ok(format!("/beta/meetings/v2/options/{meeting_id}"))
}

/// A personal meeting's ID from its `teams.live.com/meet/<ID>?p=…` link.
pub fn personal_meeting_id(join_url: &str) -> Option<String> {
    let rest = join_url.strip_prefix(crate::calling::consumer::MEET_LINK_BASE)?;
    let id = rest.split(['?', '/', '#']).next()?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

/// A personal meeting's options (Teams free's middle tier, with the Skype
/// token).
pub async fn personal_get(client: &TeamsClient, meeting_id: &str) -> Result<MeetingOptions> {
    let path = personal_options_path(meeting_id)?;
    let (base, token) = super::tabs::middle_tier(client).await?;
    let mut req = client.middle_tier_auth(client.http().get(format!("{base}{path}")), &token);
    let lang = crate::i18n::locale();
    if !lang.is_empty() {
        req = req.header("accept-language", lang);
    }
    let v: Value = req
        .send()
        .await?
        .error_for_status()
        .context("Meeting options")?
        .json()
        .await?;
    Ok(MeetingOptions::from_reply(&v))
}

/// Save a personal meeting's options (Teams free's Apply: every option,
/// with `changes` applied). Returns them as saved.
pub async fn personal_set(
    client: &TeamsClient,
    meeting_id: &str,
    changes: &[(&str, Value)],
) -> Result<MeetingOptions> {
    let before = personal_get(client, meeting_id).await?;
    for (name, _) in changes {
        let o = before
            .options
            .iter()
            .find(|o| o["name"].as_str() == Some(*name));
        match o {
            None => bail!("This meeting has no option {name}"),
            Some(o) if o["isDisabled"] == json!(true) => bail!("{name} needs Microsoft 365"),
            _ => {}
        }
    }
    let path = personal_options_path(meeting_id)?;
    let (base, token) = super::tabs::middle_tier(client).await?;
    let resp = client
        .middle_tier_auth(client.http().post(format!("{base}{path}")), &token)
        .json(&post_body(&before.options, changes))
        .send()
        .await?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(Refused::new(status, &text).into());
    }
    let v: Value = serde_json::from_str(&text).context("Meeting options")?;
    if v["success"] != json!(true) {
        bail!("Meeting options weren't saved");
    }
    let mut saved = MeetingOptions::from_reply(&v);
    if !saved.translations.is_object() {
        saved.translations = before.translations;
    }
    Ok(saved)
}

/// What came of a new meeting's options as its form picked them
/// (TASK-1091): the ones set, the ones not set, and why when any weren't.
/// The meeting exists either way; nothing here makes it again.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct NewMeetingOptions {
    pub set: Vec<String>,
    pub failed: Vec<String>,
    pub error: String,
    /// The picked options' values as the meeting had them before anything
    /// was sent: a Try again sends nothing if they changed since.
    pub seen: serde_json::Map<String, Value>,
    /// The meeting, or its Teams meeting, isn't there any more (its
    /// options answer 404 or 410): nothing can be set, now or later.
    pub gone: bool,
    /// A Try again found the options changed since `seen` (someone set
    /// them another way): nothing was sent.
    pub changed: bool,
}

impl NewMeetingOptions {
    fn none_set(changes: &[(&str, Value)], why: impl std::fmt::Display) -> Self {
        NewMeetingOptions {
            failed: changes.iter().map(|(n, _)| n.to_string()).collect(),
            error: why.to_string(),
            ..Default::default()
        }
    }
}

/// Whether a request failed because what it names is gone (404 or 410).
fn is_gone(e: &anyhow::Error) -> bool {
    e.chain().any(|c| {
        c.downcast_ref::<reqwest::Error>()
            .and_then(|r| r.status())
            .or_else(|| c.downcast_ref::<Refused>().map(|r| r.status))
            .is_some_and(|s| s.as_u16() == 404 || s.as_u16() == 410)
    })
}

/// An options save the service refused, with its HTTP status (a meeting
/// gone since, 404/410, is told from other refusals by it).
#[derive(Debug)]
struct Refused {
    status: reqwest::StatusCode,
    text: String,
}

impl Refused {
    fn new(status: reqwest::StatusCode, text: &str) -> Self {
        Refused {
            status,
            text: text.chars().take(300).collect(),
        }
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Meeting options: {} {}", self.status, self.text)
    }
}

impl std::error::Error for Refused {}

/// Which of `changes` `options` don't confirm: an option counts as set
/// only when it's listed with the value asked for and not refused
/// (`success: false`).
pub fn unconfirmed(changes: &[(&str, Value)], options: &[Value]) -> Vec<String> {
    changes
        .iter()
        .filter(|(name, want)| {
            !options.iter().any(|o| {
                o["name"].as_str() == Some(*name)
                    && o.get("success") != Some(&json!(false))
                    && &o["currentValue"] == want
            })
        })
        .map(|(name, _)| name.to_string())
        .collect()
}

/// A new meeting's options, set on its join link once it's made (the
/// scheduling form's Options pane; Teams' own form sets them on the
/// meeting it made). Only the options picked are sent, each checked in
/// the answer; one the meeting doesn't have, or that your organization
/// locks (`isDisabled`), isn't sent and counts as not set. Never fails:
/// what wasn't set is named in the answer.
pub async fn set_for_new_meeting(
    client: &TeamsClient,
    join_url: &str,
    changes: &[(&str, Value)],
) -> NewMeetingOptions {
    set_for_new_meeting_since(client, join_url, changes, None).await
}

/// [`set_for_new_meeting`] for a Try again: `seen` the values the first
/// try read (its answer's `seen`). If the meeting's values for the picked
/// options are no longer those (and not the picks either), someone
/// changed them since: nothing is sent and the answer says `changed`. A
/// meeting that's gone says `gone`.
pub async fn set_for_new_meeting_since(
    client: &TeamsClient,
    join_url: &str,
    changes: &[(&str, Value)],
    seen: Option<&serde_json::Map<String, Value>>,
) -> NewMeetingOptions {
    if changes.is_empty() {
        return NewMeetingOptions::default();
    }
    let personal = personal_meeting_id(join_url);
    let work = crate::calling::outgoing::MeetingLink::parse(join_url)
        .filter(|l| l.tenant_id.is_some() && l.organizer_id.is_some() && !l.thread_id.is_empty());
    let read = async || match (&personal, &work) {
        (Some(id), _) => personal_get(client, id).await,
        (None, Some(l)) => {
            get(
                client,
                l.tenant_id.as_deref().unwrap_or_default(),
                l.organizer_id.as_deref().unwrap_or_default(),
                &l.thread_id,
                &l.message_id,
            )
            .await
        }
        (None, None) => bail!("The new meeting has no Teams meeting link"),
    };
    let before = match read().await {
        Ok(b) => b,
        Err(e) => {
            let mut got = NewMeetingOptions::none_set(changes, format!("{e:#}"));
            got.gone = is_gone(&e);
            return got;
        }
    };
    let value_of = |name: &str| {
        before
            .options
            .iter()
            .find(|o| o["name"].as_str() == Some(name))
            .map(|o| o["currentValue"].clone())
            .unwrap_or(Value::Null)
    };
    let seen_now: serde_json::Map<String, Value> = changes
        .iter()
        .map(|(n, _)| (n.to_string(), value_of(n)))
        .collect();
    if let Some(seen) = seen {
        let moved = changes.iter().any(|(n, want)| {
            let now = value_of(n);
            seen.get(*n).is_some_and(|was| *was != now) && now != *want
        });
        if moved {
            let mut got =
                NewMeetingOptions::none_set(changes, "The meeting's options were changed since");
            got.changed = true;
            got.seen = seen_now;
            return got;
        }
    }
    type Changes<'a> = Vec<(&'a str, Value)>;
    let (sent, locked): (Changes, Changes) = changes.iter().cloned().partition(|(name, _)| {
        before
            .options
            .iter()
            .any(|o| o["name"].as_str() == Some(*name) && o["isDisabled"] != json!(true))
    });
    let mut gone = false;
    let mut failed: Vec<String> = locked.iter().map(|(n, _)| n.to_string()).collect();
    let mut error = if failed.is_empty() {
        String::new()
    } else {
        "Your organization doesn't let this option be changed for this meeting".to_string()
    };
    if !sent.is_empty() {
        let saved = match (&personal, &work) {
            (Some(id), _) => personal_set(client, id, &sent).await,
            (None, Some(l)) => {
                set(
                    client,
                    l.tenant_id.as_deref().unwrap_or_default(),
                    l.organizer_id.as_deref().unwrap_or_default(),
                    &l.thread_id,
                    &l.message_id,
                    &sent,
                )
                .await
            }
            (None, None) => unreachable!("read above"),
        };
        match saved {
            Err(e) => {
                gone = is_gone(&e);
                failed.extend(sent.iter().map(|(n, _)| n.to_string()));
                error = [error, format!("{e:#}")]
                    .iter()
                    .filter(|x| !x.is_empty())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("; ");
            }
            Ok(saved) => {
                let mut not = unconfirmed(&sent, &saved.options);
                // (An answer that doesn't list an option: read back.)
                let unlisted = not
                    .iter()
                    .any(|n| !saved.options.iter().any(|o| o["name"].as_str() == Some(n)));
                if unlisted {
                    match read().await {
                        Ok(after) => {
                            let listed: Vec<Value> = saved
                                .options
                                .iter()
                                .cloned()
                                .chain(after.options.into_iter().filter(|o| {
                                    !saved.options.iter().any(|s| s["name"] == o["name"])
                                }))
                                .collect();
                            not = unconfirmed(&sent, &listed);
                        }
                        Err(e) => error = format!("{e:#}"),
                    }
                }
                if !not.is_empty() && error.is_empty() {
                    error = "Teams didn't confirm the option".to_string();
                }
                failed.extend(not);
            }
        }
    }
    let set = changes
        .iter()
        .map(|(n, _)| n.to_string())
        .filter(|n| !failed.contains(n))
        .collect();
    if failed.is_empty() {
        error.clear();
    }
    NewMeetingOptions {
        set,
        failed,
        error,
        seen: seen_now,
        gone,
        changed: false,
    }
}

/// A new meeting's picks waiting to be set (TASK-1091): kept in a file
/// from the moment the meeting is made until an answer about them is
/// given, so that OST closed in between sets them at its next start
/// instead of leaving the meeting open to more people than picked.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PendingOptions {
    #[serde(rename = "joinUrl")]
    pub join_url: String,
    pub subject: String,
    pub picks: serde_json::Map<String, Value>,
    /// The organizer's account (its MRI): another account's are left alone.
    pub account: String,
    /// A Try again's: the values the first try read.
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub seen: serde_json::Map<String, Value>,
    /// When they stop being set at a later start (ms since the epoch): the
    /// meeting's end, at most [`KEEP_PICKS_MS`] after it was made. A start
    /// days later sets nothing; 0 (unknown) is past.
    #[serde(default)]
    pub expires: i64,
    /// When a run took them to set (ms since the epoch; 0: nobody):
    /// another run (a second OST of the same account) leaves them alone
    /// until [`CLAIM_STALE_MS`] have passed (a run that died meanwhile).
    #[serde(default)]
    pub claimed: i64,
}

/// How long a new meeting's picks are kept for a later start at most.
pub const KEEP_PICKS_MS: i64 = 24 * 3600 * 1000;
/// How long a run's claim on picks holds against another run's.
pub const CLAIM_STALE_MS: i64 = 2 * 60 * 1000;

impl PendingOptions {
    fn changes(&self) -> Vec<(&str, Value)> {
        self.picks
            .iter()
            .map(|(n, v)| (n.as_str(), v.clone()))
            .collect()
    }
}

/// What names one meeting in two of its links: a personal meeting's id,
/// else the work meeting's thread and message (the same meeting's link can
/// come encoded two ways).
pub fn link_key(join_url: &str) -> String {
    if let Some(id) = personal_meeting_id(join_url) {
        return format!("p:{id}");
    }
    match crate::calling::outgoing::MeetingLink::parse(join_url) {
        Some(l) if !l.thread_id.is_empty() => format!("w:{}/{}", l.thread_id, l.message_id),
        _ => format!("u:{join_url}"),
    }
}

/// (One change of the file at a time in this run.)
static PENDING_FILE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// One change of the file at a time across runs too (two OST of the same
/// profile): `<file>.lock`, made exclusively, removed after; one older
/// than a few seconds was left by a run that died and is taken over.
struct FileLock(std::path::PathBuf);

impl FileLock {
    fn take(file: &std::path::Path) -> Result<FileLock> {
        let lock = file.with_extension("lock");
        if let Some(dir) = file.parent() {
            crate::private_fs::create_private_dir(dir)?;
        }
        for _ in 0..200 {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock)
            {
                Ok(_) => return Ok(FileLock(lock)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let old = std::fs::metadata(&lock)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|age| age > std::time::Duration::from_secs(10));
                    if old {
                        let _ = std::fs::remove_file(&lock);
                    } else {
                        std::thread::sleep(std::time::Duration::from_millis(20));
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
        bail!("Pending meeting options are locked")
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn pending_read(file: &std::path::Path) -> Vec<PendingOptions> {
    std::fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn pending_change(
    file: &std::path::Path,
    change: impl FnOnce(&mut Vec<PendingOptions>),
) -> Result<()> {
    let _one = PENDING_FILE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let _all = FileLock::take(file)?;
    let mut all = pending_read(file);
    change(&mut all);
    if all.is_empty() {
        match std::fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => return Ok(()),
        }
    }
    let dir = file.parent().context("Pending options folder")?;
    crate::private_fs::create_private_dir(dir)?;
    crate::private_fs::write_private(file, &serde_json::to_vec(&all)?)?;
    Ok(())
}

/// Keep `p` until [`pending_remove`] (one entry per meeting), claimed by
/// this run at `now` (it sets them now).
pub fn pending_add(file: &std::path::Path, p: &PendingOptions, now: i64) -> Result<()> {
    let key = link_key(&p.join_url);
    pending_change(file, |all| {
        all.retain(|o| link_key(&o.join_url) != key);
        all.push(PendingOptions {
            claimed: now,
            ..p.clone()
        });
    })
}

/// The meeting's picks are answered for: not kept any more.
pub fn pending_remove(file: &std::path::Path, join_url: &str) -> Result<()> {
    let key = link_key(join_url);
    pending_change(file, |all| all.retain(|o| link_key(&o.join_url) != key))
}

/// The picks still waiting for `account`'s meetings that no other run is
/// setting, claimed for this run at `now`; picks past their time are
/// dropped from the file, never set.
pub fn pending_claim(file: &std::path::Path, account: &str, now: i64) -> Vec<PendingOptions> {
    let mut got = Vec::new();
    let done = pending_change(file, |all| {
        all.retain(|p| p.expires > now);
        for p in all.iter_mut() {
            if p.account == account && (p.claimed == 0 || now - p.claimed > CLAIM_STALE_MS) {
                p.claimed = now;
                got.push(p.clone());
            }
        }
    });
    if let Err(e) = done {
        tracing::warn!("pending meeting options: {e:#}");
        return Vec::new();
    }
    got
}

/// The picks still waiting for the meeting at `join_url` (not past their
/// time at `now`), if any.
pub fn pending_for(file: &std::path::Path, join_url: &str, now: i64) -> Option<PendingOptions> {
    let key = link_key(join_url);
    let _one = PENDING_FILE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    pending_read(file)
        .into_iter()
        .find(|p| link_key(&p.join_url) == key && p.expires > now)
}

/// A meeting's options as read while its picks are still being set: each
/// picked option shows its pick, not the value it's about to lose. The
/// names shown that way come back too ("being set").
pub fn with_picks(options: &[Value], p: &PendingOptions) -> (Vec<Value>, Vec<String>) {
    let mut shown = Vec::new();
    let out = options
        .iter()
        .map(|o| {
            match o["name"]
                .as_str()
                .and_then(|n| p.picks.get(n).map(|v| (n, v)))
            {
                Some((n, v)) if o["currentValue"] != *v => {
                    shown.push(n.to_string());
                    let mut o = o.clone();
                    o["currentValue"] = v.clone();
                    o
                }
                _ => o.clone(),
            }
        })
        .collect();
    (out, shown)
}

/// Set `p`'s picks on its meeting and say what came of it, as the
/// calendar's `newMeetingOptions` answer: `{joinUrl, subject, picks,
/// set, failed, error, seen, gone, changed}`. Once answered they're no
/// longer kept in `file` (the answer says what wasn't set; a Try again
/// keeps them again). Never fails.
pub async fn settle(
    client: &TeamsClient,
    p: &PendingOptions,
    file: Option<&std::path::Path>,
) -> Value {
    let seen = (!p.seen.is_empty()).then_some(&p.seen);
    let got = set_for_new_meeting_since(client, &p.join_url, &p.changes(), seen).await;
    if let Some(file) = file
        && let Err(e) = pending_remove(file, &p.join_url)
    {
        tracing::warn!("pending meeting options: {e:#}");
    }
    let mut v = serde_json::to_value(got).unwrap_or_else(|_| json!({}));
    v["joinUrl"] = p.join_url.clone().into();
    v["subject"] = p.subject.clone().into();
    v["picks"] = Value::Object(p.picks.clone());
    v
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn personal_meeting_ids() {
        assert_eq!(
            personal_meeting_id("https://teams.live.com/meet/9345427998231?p=nLcCwYAKpin3EtxYWZ")
                .as_deref(),
            Some("9345427998231")
        );
        assert_eq!(
            personal_meeting_id("https://teams.microsoft.com/meet/123?p=x"),
            None
        );
        assert_eq!(
            personal_meeting_id("https://teams.live.com/meet/12a3"),
            None
        );
        assert_eq!(
            personal_options_path("9345427998231").unwrap(),
            "/beta/meetings/v2/options/9345427998231"
        );
        assert!(personal_options_path("../x").is_err());
    }

    #[test]
    fn personal_apply_posts_every_option() {
        // Teams free's Apply (captured 2026-11-29): the five options of a
        // free meeting, each as name, type, currentValue, isRecommended.
        let options: Vec<Value> = serde_json::from_str(
            r#"[{"values":["InvitedUsers","Everyone","OrganizerOnly"],"currentValue":"InvitedUsers","name":"AutoAdmittedUsers","type":"List","category":"MEETING_ACCESS","isDisabled":false},
                {"values":["Everyone","OrganizerOnly"],"currentValue":"Everyone","name":"PresenterOption","type":"List","category":"ROLES","isDisabled":false},
                {"values":["Enabled","Disabled","InMeeting"],"currentValue":"Enabled","name":"AllowMeetingChat","type":"List","category":"PARTICIPATION","isDisabled":true,"isPremium":true},
                {"values":["UnRestricted","DisableAudio","DisableVideo"],"currentValue":"UnRestricted","invertToggleFlags":"011","name":"AttendeeRestrictions","type":"BitMask","category":"PARTICIPATION","isDisabled":true,"isPremium":true},
                {"values":[true,false],"currentValue":true,"name":"AllowTeamsMeetingReactions","type":"Boolean","category":"PARTICIPATION","isDisabled":true,"isPremium":true}]"#,
        )
        .unwrap();
        let body = post_body(
            &options,
            &[
                ("AutoAdmittedUsers", json!("OrganizerOnly")),
                ("PresenterOption", json!("OrganizerOnly")),
            ],
        );
        assert_eq!(
            body,
            json!({"options":[
                {"name":"AutoAdmittedUsers","type":"List","currentValue":"OrganizerOnly","isRecommended":null},
                {"name":"PresenterOption","type":"List","currentValue":"OrganizerOnly","isRecommended":null},
                {"name":"AllowMeetingChat","type":"List","currentValue":"Enabled","isRecommended":null},
                {"name":"AttendeeRestrictions","type":"BitMask","currentValue":"UnRestricted","isRecommended":null},
                {"name":"AllowTeamsMeetingReactions","type":"Boolean","currentValue":true,"isRecommended":null}]})
        );
    }

    #[test]
    fn premium_watermark_rows_post_their_pattern_and_level() {
        // Teams Premium's Advanced protection rows (TASK-0855; their
        // shapes as test2's meeting's options carried them, 2026-12-20): a
        // RadioGroup posts its value's name, a Range its number.
        let options: Vec<Value> = serde_json::from_str(
            r#"[{"values":[true,false],"currentValue":false,"name":"WatermarkVbssEnabled","type":"Boolean","category":"ADVANCED_PROTECTION","isDisabled":false,"isPremium":true},
                {"values":["tiled","single"],"currentValue":"tiled","name":"WatermarkForScreenSharingPattern","type":"RadioGroup","category":"ADVANCED_PROTECTION","isDisabled":false},
                {"currentValue":30,"minAllowedValue":1,"maxAllowedValue":100,"name":"WatermarkForScreenSharingOpacity","type":"Range","category":"ADVANCED_PROTECTION","isDisabled":false}]"#,
        )
        .unwrap();
        let body = post_body(
            &options,
            &[
                ("WatermarkVbssEnabled", json!(true)),
                ("WatermarkForScreenSharingPattern", json!("single")),
                ("WatermarkForScreenSharingOpacity", json!(55)),
            ],
        );
        assert_eq!(
            body,
            json!({"options":[
                {"name":"WatermarkVbssEnabled","type":"Boolean","currentValue":true,"isRecommended":null},
                {"name":"WatermarkForScreenSharingPattern","type":"RadioGroup","currentValue":"single","isRecommended":null},
                {"name":"WatermarkForScreenSharingOpacity","type":"Range","currentValue":55,"isRecommended":null}]})
        );
    }

    #[test]
    fn path_uses_underscored_thread() {
        assert_eq!(
            options_path("t", "o", "19:meeting_YTQy@thread.v2", "0"),
            "/beta/meetings/v1/options/t/o/19_meeting_YTQy@thread.v2/0/0?monarch=true"
        );
        assert_eq!(
            options_path("t", "o", "19:ekCP@thread.tacv2", "1794372973956"),
            "/beta/meetings/v1/options/t/o/19_ekCP@thread.tacv2/1794372973956/1794372973956?monarch=true"
        );
    }

    #[test]
    fn a_repeated_option_goes_once() {
        let got = vec![
            json!({"values":["en-us"],"currentValue":"en-us","name":"MeetingSpokenLanguage","type":"List"}),
            json!({"values":["en-us"],"currentValue":"en-us","name":"MeetingSpokenLanguage","type":"List"}),
        ];
        assert_eq!(
            post_body(&got, &[])["options"].as_array().map(|a| a.len()),
            Some(1)
        );
    }

    #[test]
    fn apply_body_as_teams() {
        // Shapes from Teams' own Apply (winpc, 2026-11-10).
        let got = vec![
            json!({"values":["Everyone","OrganizerOnly"],"currentValue":"Everyone","name":"AutoAdmittedUsers","type":"List","category":"MEETING_ACCESS","isDisabled":false}),
            json!({"values":[true,false],"currentValue":false,"name":"AllowPstnUsersToBypassLobby","type":"Boolean","category":"MEETING_ACCESS","isDisabled":false}),
            json!({"maxPeopleSelectionAllowed":10,"name":"CoOrganizers","type":"PeopleSelection","category":"ROLES","isDisabled":false}),
            json!({"values":[true,false],"currentValue":false,"name":"Interpretation","type":"Interpretation","category":"ROLES","isDisabled":false}),
            json!({"values":[true,false],"currentValue":false,"showKeyField":false,"isSslSupported":false,"isBackupSupported":false,"name":"CARTExternalFeed","type":"ExternalFeed","category":"ACCESSIBILITY","isDisabled":false}),
        ];
        let body = post_body(&got, &[("AutoAdmittedUsers", json!("OrganizerOnly"))]);
        assert_eq!(
            body,
            json!({"options":[
                {"name":"AutoAdmittedUsers","type":"List","currentValue":"OrganizerOnly","isRecommended":null},
                {"name":"AllowPstnUsersToBypassLobby","type":"Boolean","currentValue":false,"isRecommended":null},
                {"name":"CoOrganizers","type":"PeopleSelection","selectedPeople":[],"isValid":true,"isRecommended":null},
                {"name":"Interpretation","type":"Interpretation","currentValue":false,"isValid":true,"category":"ROLES","isRecommended":null},
                {"name":"CARTExternalFeed","type":"ExternalFeed","currentValue":false,"refreshKey":false,"isBackupEnabled":false,"sslEnabled":false,"isRecommended":null}
            ]})
        );
    }

    #[test]
    fn picked_people_as_teams() {
        // The GET lists picked people without userType; Apply sends them
        // as Teams' picker does.
        let got = vec![
            json!({"name":"CoOrganizers","type":"PeopleSelection","selectedPeople":[{"mri":"8:orgid:b","objectId":"b","tenantId":"t","upn":"b@x"}]}),
        ];
        assert_eq!(
            post_body(&got, &[])["options"][0]["selectedPeople"],
            json!([{"upn":"b@x","mri":"8:orgid:b","objectId":"b","userType":"Member","tenantId":"t"}])
        );
        let picked = json!([{"mri":"8:orgid:c","objectId":"c","upn":"c@x","name":"C"}]);
        assert_eq!(
            post_body(&got, &[("CoOrganizers", picked)])["options"][0]["selectedPeople"],
            json!([{"upn":"c@x","mri":"8:orgid:c","objectId":"c","userType":"Member"}])
        );
    }

    #[test]
    fn rejects_bad_ids() {
        assert!(check_ids("x", "y", "19:meeting_a@thread.v2", "0").is_err());
        let g = "2716d134-5614-4856-a48d-2002edd9a570";
        assert!(check_ids(g, g, "19:meeting_a@thread.v2", "0").is_ok());
        assert!(check_ids(g, g, "19:a@thread.tacv2", "1794372973956").is_ok());
        assert!(check_ids(g, g, "19:meeting_a/../x@thread.v2", "0").is_err());
        assert!(check_ids(g, g, "19:meeting_a@thread.v2", "0/x").is_err());
    }
}

#[cfg(test)]
#[path = "meeting_options_net_tests.rs"]
mod net_tests;
