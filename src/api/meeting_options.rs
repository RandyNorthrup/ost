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

/// Adds the people with these mail addresses to `o`'s invitees, whom the
/// people pickers offer: a new meeting's form has named them, nobody is
/// invited yet. Teams' form hands its dialog the same list (26334's
/// `getInvitees`). Someone without a Teams account isn't offered; a lookup
/// that fails offers nobody more.
pub async fn offer_attendees(client: &TeamsClient, o: &mut MeetingOptions, addresses: &[String]) {
    if addresses.is_empty() {
        return;
    }
    let profiles = match super::rooms::profiles_by_mail(client, addresses).await {
        Ok(p) => p,
        Err(e) => {
            tracing::info!("the attendees aren't offered in the people pickers: {e:#}");
            return;
        }
    };
    for p in profiles.iter().filter_map(invitee_from_profile) {
        let mri = |p: &Value| p["mri"].as_str().unwrap_or_default().to_lowercase();
        if !o.invitees.iter().any(|i| mri(i) == mri(&p)) {
            o.invitees.push(p);
        }
    }
}

/// A profile as the pickers take an invitee: `{mri, upn, objectId}` with the
/// `tenantId` when known, and whether they are of another organization. None
/// without one of the three, as in Teams 26334.
fn invitee_from_profile(p: &Value) -> Option<Value> {
    let text = |k: &str| p[k].as_str().filter(|s| !s.is_empty());
    if text("email") == Some(super::rooms::UNKNOWN_EMAIL) {
        return None;
    }
    let mri = text("mri")?;
    let object_id = text("objectId").or_else(|| crate::identity::work_object_id(mri))?;
    let upn = text("userPrincipalName").or_else(|| text("email"))?;
    let mut out = json!({
        "mri": mri, "upn": upn, "objectId": object_id,
        "isFederated": p["type"] == "Federated",
    });
    if let Some(t) = text("tenantId") {
        out["tenantId"] = t.into();
    }
    Some(out)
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
    set_on(client, tenant, organizer, thread, message, before, changes).await
}

/// [`set`] over options already read (`before`): the post carries their
/// values with `changes` made, nothing read again in between (TASK-1091: a
/// Try again posts over exactly the values it checked for changes).
pub async fn set_on(
    client: &TeamsClient,
    tenant: &str,
    organizer: &str,
    thread: &str,
    message: &str,
    before: MeetingOptions,
    changes: &[(&str, Value)],
) -> Result<MeetingOptions> {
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
    personal_set_on(client, meeting_id, before, changes).await
}

/// [`personal_set`] over options already read (`before`), as [`set_on`].
pub async fn personal_set_on(
    client: &TeamsClient,
    meeting_id: &str,
    before: MeetingOptions,
    changes: &[(&str, Value)],
) -> Result<MeetingOptions> {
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
    /// The meeting, or its Teams meeting, isn't there any more: nothing
    /// can be set, now or later. Said on 410; on 404 only once the
    /// meeting's options were read before (`seen`): until then a 404 may be
    /// the options service not knowing the new meeting yet, so it's
    /// `failed`, with Try again.
    pub gone: bool,
    /// A Try again found the options changed since `seen` (someone set
    /// them another way): nothing was sent.
    pub changed: bool,
    /// A 404 for a meeting never read: the picks stay kept (set at a later
    /// start, until their time is up) as well as tried again from the
    /// notice.
    #[serde(skip)]
    pub not_found_yet: bool,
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

/// The HTTP status a request failed with, if it was answered.
fn status_of(e: &anyhow::Error) -> Option<u16> {
    e.chain().find_map(|c| {
        c.downcast_ref::<reqwest::Error>()
            .and_then(|r| r.status())
            .or_else(|| c.downcast_ref::<Refused>().map(|r| r.status))
            .map(|s| s.as_u16())
    })
}

/// Whether a request failed because what it names is gone: 410 always; 404
/// only for a meeting whose options were read before (not `never_read`),
/// as a meeting just made may not be known to the options service yet.
fn is_gone(e: &anyhow::Error, never_read: bool) -> bool {
    match status_of(e) {
        Some(410) => true,
        Some(404) => !never_read,
        _ => false,
    }
}

/// How long a set on a meeting never read waits before reading its options
/// again after a 404 (the form is closed already: nobody waits for it).
const NEW_MEETING_READ_AGAIN: std::time::Duration = std::time::Duration::from_secs(2);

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

/// Whether option `o` has the value `want`: a people picker's by who is in
/// it, a slider's as a number, a list of flags ("DisableAudio, DisableVideo")
/// by the flags in it, whatever the order.
fn has_value(o: &Value, want: &Value) -> bool {
    let people = |v: &Value| -> std::collections::BTreeSet<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| p["mri"].as_str().map(str::to_lowercase))
            .collect()
    };
    let number = |v: &Value| {
        v.as_f64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
    };
    let flags = |v: &Value| -> Option<std::collections::BTreeSet<String>> {
        v.as_str()
            .map(|s| s.split(',').map(|f| f.trim().to_string()).collect())
    };
    let now = &o["currentValue"];
    match o["type"].as_str() {
        Some("PeopleSelection" | "PresenterSelection") => {
            people(&o["selectedPeople"]) == people(want)
        }
        Some("Range") => number(now).is_some() && number(now) == number(want),
        _ => now == want || (flags(now).is_some() && flags(now) == flags(want)),
    }
}

/// Option `name`'s value in `options`: whom a people picker names, else
/// its `currentValue`; null for one not listed.
fn value_in(options: &[Value], name: &str) -> Value {
    options
        .iter()
        .find(|o| o["name"] == name)
        .map(|o| o[value_key(o)].clone())
        .unwrap_or(Value::Null)
}

/// Where option `o` keeps its value.
fn value_key(o: &Value) -> &'static str {
    match o["type"].as_str() {
        Some("PeopleSelection" | "PresenterSelection") => "selectedPeople",
        _ => "currentValue",
    }
}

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
                    && has_value(o, want)
            })
        })
        .map(|(name, _)| name.to_string())
        .collect()
}

/// Which of `sent` a save's answer (`saved`, its options) doesn't confirm
/// ([`unconfirmed`]), options the answer doesn't list read back first
/// (`read`); with the read's error when that failed (they stay
/// unconfirmed then). The one judge of every save's answer: the service
/// may say success and still refuse single options.
async fn confirmed_by<F, Fut>(
    sent: &[(&str, Value)],
    saved: &[Value],
    read: F,
) -> (Vec<String>, Option<String>)
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<MeetingOptions>>,
{
    let not = unconfirmed(sent, saved);
    let unlisted = not
        .iter()
        .any(|n| !saved.iter().any(|o| o["name"].as_str() == Some(n)));
    if !unlisted {
        return (not, None);
    }
    match read().await {
        Ok(after) => {
            let listed: Vec<Value> = saved
                .iter()
                .cloned()
                .chain(
                    after
                        .options
                        .into_iter()
                        .filter(|o| !saved.iter().any(|s| s["name"] == o["name"])),
                )
                .collect();
            (unconfirmed(sent, &listed), None)
        }
        Err(e) => (not, Some(format!("{e:#}"))),
    }
}

/// [`set`] (an Apply in the event's dialog or the call) with the names of
/// `changes` its answer didn't confirm, judged as the background save of a
/// new meeting's picks judges its own ([`confirmed_by`]).
pub async fn set_confirmed(
    client: &TeamsClient,
    tenant: &str,
    organizer: &str,
    thread: &str,
    message: &str,
    changes: &[(&str, Value)],
) -> Result<(MeetingOptions, Vec<String>)> {
    let saved = set(client, tenant, organizer, thread, message, changes).await?;
    let (not, _) = confirmed_by(changes, &saved.options, || {
        get(client, tenant, organizer, thread, message)
    })
    .await;
    Ok((saved, not))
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
/// meeting that's gone says `gone` ([`NewMeetingOptions::gone`]: one never
/// read, `seen` None, reads once more after a 404, then says `failed`;
/// [`settle`] gives None for an empty `seen`). Whoever comes in with `seen` leaves with it, whatever the
/// answer, so that a later Try again still checks for changes.
pub async fn set_for_new_meeting_since(
    client: &TeamsClient,
    join_url: &str,
    changes: &[(&str, Value)],
    seen: Option<&serde_json::Map<String, Value>>,
) -> NewMeetingOptions {
    set_for_new_meeting_keeping(client, join_url, changes, seen, |_| {}).await
}

/// A new meeting's options read by its join link (a personal meeting's id,
/// else the work meeting's ids).
async fn read_new_meeting(client: &TeamsClient, join_url: &str) -> Result<MeetingOptions> {
    let work = crate::calling::outgoing::MeetingLink::parse(join_url)
        .filter(|l| l.tenant_id.is_some() && l.organizer_id.is_some() && !l.thread_id.is_empty());
    match (personal_meeting_id(join_url), work) {
        (Some(id), _) => personal_get(client, &id).await,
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
    }
}

/// [`set_for_new_meeting_since`], handing the values it read (and posts
/// over) to `keep` before it posts: [`settle`] keeps them with the picks,
/// so a start after a run that ended mid-post checks them as a Try again
/// does (`seen`), never posting over a change made in Teams meanwhile.
/// With `seen`, picks the meeting already has count as set, nothing posted
/// (that run's post went through).
pub async fn set_for_new_meeting_keeping(
    client: &TeamsClient,
    join_url: &str,
    changes: &[(&str, Value)],
    seen: Option<&serde_json::Map<String, Value>>,
    keep: impl FnOnce(&serde_json::Map<String, Value>),
) -> NewMeetingOptions {
    if changes.is_empty() {
        return NewMeetingOptions::default();
    }
    let personal = personal_meeting_id(join_url);
    let work = crate::calling::outgoing::MeetingLink::parse(join_url)
        .filter(|l| l.tenant_id.is_some() && l.organizer_id.is_some() && !l.thread_id.is_empty());
    let read = async || read_new_meeting(client, join_url).await;
    let never_read = seen.is_none();
    let mut before = read().await;
    if never_read && before.as_ref().err().and_then(status_of) == Some(404) {
        tokio::time::sleep(NEW_MEETING_READ_AGAIN).await;
        before = read().await;
    }
    let before = match before {
        Ok(b) => b,
        Err(e) => {
            let mut got = NewMeetingOptions::none_set(changes, format!("{e:#}"));
            got.gone = is_gone(&e, never_read);
            got.not_found_yet = never_read && status_of(&e) == Some(404);
            got.seen = seen.cloned().unwrap_or_default();
            return got;
        }
    };
    let value_of = |name: &str| value_in(&before.options, name);
    let has = |name: &str, want: &Value| {
        let mut named = before.options.iter().filter(|o| o["name"] == name);
        named.any(|o| has_value(o, want))
    };
    let seen_now: serde_json::Map<String, Value> = changes
        .iter()
        .map(|(n, _)| (n.to_string(), value_of(n)))
        .collect();
    if let Some(seen) = seen {
        // (A pick with no value seen counts as changed, never as
        // unchanged: nothing is posted over a value nobody checked.)
        let moved = changes.iter().any(|(n, want)| {
            let now = value_of(n);
            seen.get(*n).is_none_or(|was| *was != now) && !has(n, want)
        });
        if moved {
            let mut got =
                NewMeetingOptions::none_set(changes, "The meeting's options were changed since");
            got.changed = true;
            got.seen = seen_now;
            return got;
        }
    }
    keep(&seen_now);
    type Changes<'a> = Vec<(&'a str, Value)>;
    // Only the picks the meeting doesn't have yet are sent; those it has
    // count as set. Every pick there already (that run's post went through,
    // or the create carried them, as Teams' does): set, nothing posted.
    let missing: Changes = changes
        .iter()
        .filter(|(n, want)| !has(n, want))
        .cloned()
        .collect();
    let (sent, locked): (Changes, Changes) = missing.into_iter().partition(|(name, _)| {
        before
            .options
            .iter()
            .any(|o| o["name"].as_str() == Some(*name) && o["isDisabled"] != json!(true))
    });
    let (mut gone, mut not_found_yet) = (false, false);
    let mut failed: Vec<String> = locked.iter().map(|(n, _)| n.to_string()).collect();
    let mut error = if failed.is_empty() {
        String::new()
    } else {
        "Your organization doesn't let this option be changed for this meeting".to_string()
    };
    if !sent.is_empty() {
        // (Posted over the values just checked, never a later read's: a
        // change made after it isn't overwritten unseen.)
        let saved = match (&personal, &work) {
            (Some(id), _) => personal_set_on(client, id, before.clone(), &sent).await,
            (None, Some(l)) => {
                set_on(
                    client,
                    l.tenant_id.as_deref().unwrap_or_default(),
                    l.organizer_id.as_deref().unwrap_or_default(),
                    &l.thread_id,
                    &l.message_id,
                    before.clone(),
                    &sent,
                )
                .await
            }
            (None, None) => unreachable!("read above"),
        };
        match saved {
            Err(e) => {
                gone = is_gone(&e, never_read);
                not_found_yet = never_read && status_of(&e) == Some(404);
                failed.extend(sent.iter().map(|(n, _)| n.to_string()));
                error = [error, format!("{e:#}")]
                    .iter()
                    .filter(|x| !x.is_empty())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("; ");
            }
            Ok(saved) => {
                let (not, read_error) = confirmed_by(&sent, &saved.options, read).await;
                if let Some(e) = read_error {
                    error = e;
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
        not_found_yet,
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
    /// The values last read for the picks (before a post, or at an
    /// answer): what a later set compares the meeting with. Empty: never
    /// checked.
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub seen: serde_json::Map<String, Value>,
    /// When they stop being set at a later start (ms since the epoch): the
    /// meeting's end, at most [`KEEP_PICKS_MS`] after it was made. A start
    /// days later sets nothing; 0 (unknown) is past.
    #[serde(default)]
    pub expires: i64,
    /// Answered (the calendar's notice said what wasn't set, with Try
    /// again): no run is setting them now, so they're not laid over the
    /// dialog's values as being set, and a later start says them again
    /// without posting ([`settle_resumed`]). False: a run is setting them,
    /// or died doing so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub answered: bool,
}

/// How long a new meeting's picks are kept for a later start at most.
/// Closing the notice leaves them kept: a start within that time says
/// them again.
pub const KEEP_PICKS_MS: i64 = 24 * 3600 * 1000;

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

/// A run's hold on one meeting's picks (TASK-1091), from the moment
/// they're kept until an answer about them is given: a lock of the meeting's
/// own (`.m-<hash of its link_key>.lock` beside the file, never the link
/// itself), which the system frees when the run dies. Another run (a
/// second OST of the same account) leaves picks it can't lock alone, and
/// sets them if the holder goes without answering. None of the lock where
/// the file system can't lock (then sets go ahead unlocked).
pub struct MeetingClaim {
    _lock: Option<crate::private_fs::FileLock>,
}

impl MeetingClaim {
    /// No hold (the file couldn't be kept).
    pub fn none() -> Self {
        MeetingClaim { _lock: None }
    }
}

/// [`claim_meeting`]'s answer.
pub enum Claimed {
    Mine(MeetingClaim),
    /// A live run holds them.
    Busy,
}

/// The meeting lock's path for `join_url` (its `.m-<hash>.lock`).
fn meeting_lock(file: &std::path::Path, join_url: &str) -> std::path::PathBuf {
    meeting_lock_for(file, &link_key(join_url))
}

/// [`meeting_lock`] by the meeting's [`link_key`].
fn meeting_lock_for(file: &std::path::Path, key: &str) -> std::path::PathBuf {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(key.as_bytes());
    let hex: String = hash[..16].iter().map(|b| format!("{b:02x}")).collect();
    file.with_file_name(format!("m-{hex}"))
}

/// A work meeting's [`link_key`] from its parsed link (the call's own).
pub fn meeting_key(link: &crate::calling::outgoing::MeetingLink) -> String {
    format!("w:{}/{}", link.thread_id, link.message_id)
}

/// How long a save of a meeting's options waits for another one of the
/// same meeting to end (the background save of a new meeting's picks,
/// another Apply) before it gives up, posting nothing.
pub const SAVE_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

/// The meeting (`key`, its [`link_key`]) held for one save, once whoever
/// holds it lets go: blocks, polling, up to `limit`; None when that ran
/// out. Held without a lock where the file system can't lock.
fn hold_within(
    file: &std::path::Path,
    key: &str,
    limit: std::time::Duration,
) -> Option<MeetingClaim> {
    use crate::private_fs::{FileLock, TryLock};
    let path = meeting_lock_for(file, key);
    let until = std::time::Instant::now() + limit;
    loop {
        match FileLock::try_exclusive(&path) {
            TryLock::Locked(l) => return Some(MeetingClaim { _lock: Some(l) }),
            TryLock::Unavailable => return Some(MeetingClaim { _lock: None }),
            TryLock::Busy if std::time::Instant::now() >= until => return None,
            TryLock::Busy => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
}

/// One save of a meeting's options: `save`, its read and its post (Apply
/// in the event's dialog and in the call, the Facilitator switch), run
/// holding the meeting as the background save of a new meeting's picks
/// holds it from before its read until after its post (TASK-1091). So a
/// save never posts over values another one set meanwhile: it waits for
/// it, then reads what it set. When the wait runs out (`limit`) nothing is
/// posted and the answer is an error. `file`: the kept picks' file, the
/// locks beside it (None: none kept anywhere, nothing to wait for).
pub async fn saving<T>(
    file: Option<&std::path::Path>,
    key: &str,
    limit: std::time::Duration,
    save: impl std::future::Future<Output = Result<T>>,
) -> Result<T> {
    let _hold = match file {
        Some(f) => {
            let (f, key) = (f.to_path_buf(), key.to_string());
            tokio::task::spawn_blocking(move || hold_within(&f, &key, limit))
                .await
                .context("Meeting options")?
                .context("These meeting options are still being saved elsewhere: nothing was changed. Try again in a moment.")?
        }
        None => MeetingClaim::none(),
    };
    save.await
}

/// Hold the meeting at `join_url`'s picks, unless a live run does.
pub fn claim_meeting(file: &std::path::Path, join_url: &str) -> Claimed {
    use crate::private_fs::{FileLock, TryLock};
    match FileLock::try_exclusive(&meeting_lock(file, join_url)) {
        TryLock::Locked(l) => Claimed::Mine(MeetingClaim { _lock: Some(l) }),
        TryLock::Busy => Claimed::Busy,
        TryLock::Unavailable => Claimed::Mine(MeetingClaim { _lock: None }),
    }
}

/// Hold the meeting at `join_url`'s picks once the run holding them lets
/// go (answered, or died): blocks, so call it from a blocking thread.
pub fn wait_for_meeting(file: &std::path::Path, join_url: &str) -> MeetingClaim {
    MeetingClaim {
        _lock: crate::private_fs::FileLock::exclusive(&meeting_lock(file, join_url)),
    }
}

fn pending_read(file: &std::path::Path) -> Vec<PendingOptions> {
    std::fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Change the file, one change at a time across runs (its lock, freed by
/// the system when a run dies), and in this run.
fn pending_change(
    file: &std::path::Path,
    change: impl FnOnce(&mut Vec<PendingOptions>),
) -> Result<()> {
    let _all = crate::private_fs::FileLock::exclusive(file);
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

/// Keep `p` until [`pending_remove`] (one entry per meeting), held by this
/// run (it sets them now): `Busy` when another live run is setting the same
/// meeting's picks (nothing kept then).
pub fn pending_add(file: &std::path::Path, p: &PendingOptions) -> Result<Claimed> {
    let claim = match claim_meeting(file, &p.join_url) {
        Claimed::Busy => return Ok(Claimed::Busy),
        Claimed::Mine(c) => c,
    };
    let key = link_key(&p.join_url);
    pending_change(file, |all| {
        all.retain(|o| link_key(&o.join_url) != key);
        all.push(p.clone());
    })?;
    Ok(Claimed::Mine(claim))
}

/// The values `p`'s set read (and posts over), kept with its picks while
/// they're still the same picks (a Try again since keeps its own).
fn pending_keep_seen(
    file: &std::path::Path,
    p: &PendingOptions,
    read: &serde_json::Map<String, Value>,
) -> Result<()> {
    let key = link_key(&p.join_url);
    pending_change(file, |all| {
        if let Some(e) = all
            .iter_mut()
            .find(|o| link_key(&o.join_url) == key && o.picks == p.picks)
        {
            e.seen = read.clone();
        }
    })
}

/// A Try again takes `p`'s kept entry back as being set (not answered
/// while its set runs; [`pending_answered`] says what it came to). Call it
/// holding the meeting.
fn pending_retrying(file: &std::path::Path, p: &PendingOptions) -> Result<()> {
    let key = link_key(&p.join_url);
    pending_change(file, |all| {
        if let Some(e) = all
            .iter_mut()
            .find(|o| link_key(&o.join_url) == key && o.picks == p.picks)
        {
            e.answered = false;
        }
    })
}

/// What an Apply that went through (the event's dialog, the call's) means
/// for a new meeting's picks still kept for it (TASK-1091): an option the
/// Apply wrote and its answer confirms is the person's now, so its pick
/// ends; picks it didn't write, or that were refused (`refused`), stay,
/// and are compared from now on against the meeting's values after it
/// (`after`, the answer's options), so a later start never posts over the
/// Apply unseen. Call it holding the meeting ([`saving`]). `key`: the
/// meeting's [`link_key`].
pub fn pending_after_apply(
    file: &std::path::Path,
    key: &str,
    changes: &[(&str, Value)],
    refused: &[String],
    after: &[Value],
) -> Result<()> {
    pending_change(file, |all| {
        let Some(i) = all.iter().position(|o| link_key(&o.join_url) == key) else {
            return;
        };
        let e = &mut all[i];
        for (n, _) in changes {
            if !refused.iter().any(|r| r == n) {
                e.picks.remove(*n);
            }
        }
        if e.picks.is_empty() {
            all.remove(i);
            return;
        }
        // (An option the answer doesn't list: seen as nothing, so a later
        // start posts nothing over whatever it has then.)
        let seen = e.picks.keys().map(|n| (n.clone(), value_in(after, n)));
        e.seen = seen.collect();
    })
}

/// An Apply of a meeting's options (`save`: its post and the names its
/// answer didn't confirm), held as every save of the meeting is
/// ([`saving`]), and the kept picks of a new meeting brought in line with
/// it while still held ([`pending_after_apply`]).
pub async fn applying(
    file: Option<&std::path::Path>,
    key: &str,
    changes: &[(&str, Value)],
    save: impl std::future::Future<Output = Result<(MeetingOptions, Vec<String>)>>,
) -> Result<(MeetingOptions, Vec<String>)> {
    saving(file, key, SAVE_WAIT, async {
        let (saved, refused) = save.await?;
        if let Some(f) = file
            && let Err(e) = pending_after_apply(f, key, changes, &refused, &saved.options)
        {
            tracing::warn!("pending meeting options: {e:#}");
        }
        Ok((saved, refused))
    })
    .await
}

/// `p`'s entry after its set answered `got` (see [`settle`]), looked up
/// by its meeting's link under the meeting's hold (an Apply holds it too,
/// so none is under way). Answered in every case: no run sets it now.
fn pending_answered(
    file: &std::path::Path,
    p: &PendingOptions,
    got: &NewMeetingOptions,
) -> Result<()> {
    let key = link_key(&p.join_url);
    pending_change(file, |all| {
        let Some(i) = all.iter().position(|o| link_key(&o.join_url) == key) else {
            return;
        };
        if got.not_found_yet {
            all[i].answered = true;
            return;
        }
        if got.gone || got.changed || got.failed.is_empty() {
            all.remove(i);
            return;
        }
        let e = &mut all[i];
        e.picks.retain(|n, _| got.failed.contains(n));
        if e.picks.is_empty() {
            all.remove(i);
            return;
        }
        let e = &mut all[i];
        e.seen = got
            .seen
            .iter()
            .filter(|(n, _)| e.picks.contains_key(*n))
            .map(|(n, v)| (n.clone(), v.clone()))
            .collect();
        e.answered = true;
    })
}

/// The notice's Try again for the meeting at `join_url` (TASK-1091): the
/// picks still kept for it in `file` at this moment, for `account`, set
/// under the meeting's hold, as [`settle`] answers; nothing kept (an Apply
/// or another try set them since, they expired, they were never written
/// (the file couldn't be), or they're another account's): `{joinUrl,
/// nothingLeft}`, which says only that: OST can't tell which. Picks never
/// checked (no snapshot) are posted without a comparison: the click is
/// the person's confirmation.
/// The notice holds no picks of its own, so a start, a Try again and an
/// Apply all read the same ones. Refused while another save holds it.
pub async fn try_again(
    client: &TeamsClient,
    file: &std::path::Path,
    join_url: &str,
    account: &str,
    now: i64,
) -> Result<Value> {
    let _claim = match claim_meeting(file, join_url) {
        Claimed::Busy => bail!(
            "These options are being saved elsewhere (another OST window, or an Apply): nothing was sent. Try again in a moment."
        ),
        Claimed::Mine(c) => c,
    };
    let kept = pending_for(file, join_url, now).filter(|p| p.account == account);
    let mut v = match kept {
        Some(p) => {
            // Being set again from now, under the hold, before its first
            // read or post: a dialog opened meanwhile lays the picks over
            // as being set, and a start after OST ended mid-retry takes it
            // as a run that died setting it (settle_resumed: set from its
            // snapshot, never posted without one). settle's answer, on
            // every way out, says what it came to (Codex on #954).
            if let Err(e) = pending_retrying(file, &p) {
                tracing::warn!("pending meeting options: {e:#}");
            }
            settle(client, &p, Some(file)).await
        }
        None => json!({ "joinUrl": join_url, "nothingLeft": true, "failed": [] }),
    };
    v["retry"] = true.into();
    Ok(v)
}

/// The meeting's picks are answered for: not kept any more.
pub fn pending_remove(file: &std::path::Path, join_url: &str) -> Result<()> {
    let key = link_key(join_url);
    pending_change(file, |all| all.retain(|o| link_key(&o.join_url) != key))
}

/// [`pending_claim`]'s answer: the picks a start sets now, each with its
/// hold, and those a live run still holds (to look at again once it lets
/// go: [`wait_for_meeting`], then [`pending_for`]).
#[derive(Default)]
pub struct Leftovers {
    pub to_set: Vec<(PendingOptions, MeetingClaim)>,
    pub held_elsewhere: Vec<PendingOptions>,
}

/// The picks still waiting for `account`'s meetings at a start (see
/// [`Leftovers`]). Picks past their time at `now` are dropped from the
/// file, never set.
pub fn pending_claim(file: &std::path::Path, account: &str, now: i64) -> Leftovers {
    claim_listed(file, pending_listed(file, account, now), now)
}

/// `account`'s entries in the file, those past their time at `now` dropped.
fn pending_listed(file: &std::path::Path, account: &str, now: i64) -> Vec<PendingOptions> {
    let mut left = Vec::new();
    let done = pending_change(file, |all| {
        all.retain(|p| p.expires > now);
        left = all
            .iter()
            .filter(|p| due_at_start(p, account))
            .cloned()
            .collect();
    });
    if let Err(e) = done {
        tracing::warn!("pending meeting options: {e:#}");
        return Vec::new();
    }
    left
}

/// Each listed entry held for this run, unless a live run holds it. The
/// list was read before: an entry its run answered for (and let go of)
/// since is gone from the file and dropped here; one kept again since (a
/// Try again) is set as it is now.
fn claim_listed(file: &std::path::Path, listed: Vec<PendingOptions>, now: i64) -> Leftovers {
    let mut got = Leftovers::default();
    for p in listed {
        match claim_meeting(file, &p.join_url) {
            Claimed::Mine(c) => {
                if let Some(now_kept) =
                    pending_for(file, &p.join_url, now).filter(|k| due_at_start(k, &p.account))
                {
                    got.to_set.push((now_kept, c));
                }
            }
            Claimed::Busy => got.held_elsewhere.push(p),
        }
    }
    got
}

/// The picks a run is setting on the meeting at `join_url` now (not
/// answered yet), laid over its dialog's values as being set; answered
/// ones aren't, the meeting's own values are shown.
pub fn being_set(file: &std::path::Path, join_url: &str, now: i64) -> Option<PendingOptions> {
    pending_for(file, join_url, now).filter(|p| !p.answered)
}

/// The picks still waiting for the meeting at `join_url` (not past their
/// time at `now`), if any.
pub fn pending_for(file: &std::path::Path, join_url: &str, now: i64) -> Option<PendingOptions> {
    let key = link_key(join_url);
    let _all = crate::private_fs::FileLock::exclusive(file);
    pending_read(file)
        .into_iter()
        .find(|p| link_key(&p.join_url) == key && p.expires > now)
}

/// True the first time `account` asks in this run (picks left by a closed
/// run are looked at once per account and run, not at every sign-in).
pub fn first_ask(
    asked: &std::sync::Mutex<std::collections::HashSet<String>>,
    account: &str,
) -> bool {
    !account.is_empty()
        && asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(account.to_string())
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
                Some((n, v)) if !has_value(o, v) => {
                    shown.push(n.to_string());
                    let mut o = o.clone();
                    let key = value_key(&o);
                    o[key] = v.clone();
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
/// set, failed, error, seen, gone, changed}`. Once answered, only the
/// picks not set stay kept in `file`, answered (for Try again, and said
/// again at a later start); set, gone or changed, none. Never fails.
pub async fn settle(
    client: &TeamsClient,
    p: &PendingOptions,
    file: Option<&std::path::Path>,
) -> Value {
    let seen = (!p.seen.is_empty()).then_some(&p.seen);
    // (The values read are kept with the picks before the post: a run that
    // ends before its answer leaves them for the next start's check.)
    let keep = |read: &serde_json::Map<String, Value>| {
        if let Some(file) = file
            && let Err(e) = pending_keep_seen(file, p, read)
        {
            tracing::warn!("pending meeting options: {e:#}");
        }
    };
    let got = set_for_new_meeting_keeping(client, &p.join_url, &p.changes(), seen, keep).await;
    answered(p, file, got)
}

/// What `p`'s set came to (`got`): kept or not in `file`, and said as the
/// calendar's `newMeetingOptions` answer.
fn answered(p: &PendingOptions, file: Option<&std::path::Path>, got: NewMeetingOptions) -> Value {
    // (What's kept after the answer is the one truth a later start, a Try
    // again and an Apply read: a 404 for a meeting never read is kept for a
    // later start, until its time; options not set are kept for the
    // notice's Try again only, with what was read; all set, gone or changed
    // since: nothing is kept.)
    if let Some(file) = file
        && let Err(e) = pending_answered(file, p, &got)
    {
        tracing::warn!("pending meeting options: {e:#}");
    }
    let mut v = serde_json::to_value(got).unwrap_or_else(|_| json!({}));
    v["joinUrl"] = p.join_url.clone().into();
    v["subject"] = p.subject.clone().into();
    v["picks"] = Value::Object(p.picks.clone());
    v
}

/// Whether a start takes `p` (TASK-1091): every entry of `account` still
/// kept (past ones are dropped before), so that whatever wasn't set is
/// said again at each start until it's set, gone, changed or past.
pub fn due_at_start(p: &PendingOptions, account: &str) -> bool {
    p.account == account
}

/// The Options pane's options that go out with a new meeting's create, each
/// with its type as the options service names it. Both are List options,
/// sent as Teams 26334's form sends one in its create (`toUpdateOptions`:
/// `{name, type, currentValue}`). An option not here isn't sent with the
/// create: the set after it sets it, in its own type's shape.
const SENT_WITH_CREATE: [(&str, &str); 2] = [
    ("AutoAdmittedUsers", "List"),
    ("AutoRecordAndTranscribeMode", "List"),
];

/// A new meeting's picks as its create carries them (`meetingOptions`,
/// TASK-1091), in the order picked.
pub fn with_create(picks: &serde_json::Map<String, Value>) -> Vec<Value> {
    picks
        .iter()
        .filter_map(|(n, v)| {
            let (_, ty) = SENT_WITH_CREATE
                .iter()
                .find(|(name, _)| *name == n.as_str())?;
            match *ty {
                "List" if v.is_string() => {
                    Some(json!({ "name": n, "type": ty, "currentValue": v }))
                }
                _ => None,
            }
        })
        .collect()
}

/// What a start does with the picks still kept for a meeting (TASK-1091).
/// Only a run's own first set, or a Try again, posts. A run that died
/// setting them (not answered, a snapshot taken before its post): set as
/// [`settle`] sets them, never over a change made since. Every other entry
/// is said again, nothing posted: the meeting is read; picks it already
/// has count as set; a pick whose value differs from both the pick and
/// its snapshot was changed since (said as changed, as [`settle`] says
/// it, and let go: the person hears of it before any click could post
/// over it); the others are said as not set, with Try again, and kept
/// with the values read now. Never checked (no snapshot: 404, or OST
/// closed before its first read), the values read now are the baseline,
/// as nothing can tell a change made in Teams meanwhile from the meeting's
/// default; a read that fails keeps the entry as it was, to say again at
/// the next start.
pub async fn settle_resumed(
    client: &TeamsClient,
    p: &PendingOptions,
    file: Option<&std::path::Path>,
) -> Value {
    if !p.answered && !p.seen.is_empty() {
        return settle(client, p, file).await;
    }
    let got = match read_new_meeting(client, &p.join_url).await {
        // (Kept as it was: its snapshot too. Read before, a 404 now means
        // gone, as in settle.)
        Err(e) => {
            let never_read = p.seen.is_empty();
            let mut got = NewMeetingOptions::none_set(&p.changes(), format!("{e:#}"));
            got.gone = is_gone(&e, never_read);
            got.not_found_yet = never_read && status_of(&e) == Some(404);
            got.seen = p.seen.clone();
            got
        }
        Ok(now) => {
            let value_of = |name: &str| value_in(&now.options, name);
            let (mut set, mut failed, mut changed) = (Vec::new(), Vec::new(), false);
            for (n, want) in &p.picks {
                let mut named = now.options.iter().filter(|o| o["name"] == n.as_str());
                if named.any(|o| has_value(o, want)) {
                    set.push(n.clone());
                } else if p.seen.get(n).is_some_and(|s| *s != value_of(n)) {
                    changed = true;
                    failed.push(n.clone());
                } else {
                    failed.push(n.clone());
                }
            }
            NewMeetingOptions {
                error: if changed {
                    "These options were changed since: OST left them as they are".to_string()
                } else if failed.is_empty() {
                    String::new()
                } else {
                    "These options aren't set yet: Try again sets them now".to_string()
                },
                set,
                failed,
                changed,
                seen: p.picks.keys().map(|n| (n.clone(), value_of(n))).collect(),
                ..NewMeetingOptions::default()
            }
        }
    };
    answered(p, file, got)
}

/// (Tests: the list read and the claims made apart, to put another run's
/// answer in between.)
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn pending_claim_apart(
    file: &std::path::Path,
    account: &str,
    now: i64,
    between: impl FnOnce(),
) -> Leftovers {
    let listed = pending_listed(file, account, now);
    between();
    claim_listed(file, listed, now)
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
