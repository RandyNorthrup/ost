// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Scheduled messages, as Teams' "Schedule message" sends them (measured on
//! winpc 2026-11-10, "OST TEST 90"): the message goes to the chat service's
//! drafts (`POST v1/users/ME/drafts`, a `ScheduledDraft` with its send
//! time), waits in your `48:drafts` stream until then, and is cancelled
//! with `DELETE v1/users/ME/drafts/{id}`.

use anyhow::Result;

use super::client::{TeamsClient, user_action};
use super::messages::MessageView;
use super::outbox::{Counts, Outgoing, transport_retry};

/// A message waiting to be sent.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Scheduled {
    /// The draft's id (to cancel it).
    pub id: String,
    /// The chat or channel it goes to.
    pub conversation: String,
    /// When it goes (epoch ms).
    pub send_at_ms: i64,
    /// The message as it will show.
    pub message: MessageView,
}

/// Teams' POST body: the message as it would be sent, marked as a draft of
/// the `48:drafts` stream, inside the scheduling envelope.
pub fn schedule_body(o: &Outgoing, send_at_ms: i64) -> serde_json::Value {
    let iso = crate::clock::ms_iso(send_at_ms).unwrap_or_default();
    let mut message = super::outbox::post_body(o);
    message["properties"]["draftId"] = o.client_message_id.clone().into();
    message["draftDetails"] = serde_json::json!({ "sendAt": iso });
    message["threadtype"] = "streamofdrafts".into();
    message["innerThreadId"] = o.conversation_id.clone().into();
    if message.get("crossPostChannels").is_none() {
        message["crossPostChannels"] = serde_json::json!([]);
    }
    serde_json::json!({
        "draftDetails": { "sendAt": send_at_ms.to_string() },
        "draftType": "ScheduledDraft",
        "innerThreadId": o.conversation_id,
        "message": message,
    })
}

/// A post for other channels too is never scheduled: Teams 26334 offers no
/// schedule once other channels are picked (its schedule hook, module
/// 520280, wants `!crossPostChannels?.length`), and a scheduled draft
/// carries no cross-posting (`post_body` sends `crossPostChannels: []`;
/// only an immediate send posts to the others), so it would go to this
/// channel alone (TASK-1079). Refused before any request.
fn ensure_one_channel(o: &Outgoing) -> Result<()> {
    anyhow::ensure!(
        o.cross_post_channels.is_empty(),
        "A post for other channels too can't be scheduled"
    );
    Ok(())
}

/// Schedule `o` to go at `send_at_ms`; the draft's id. Under the chat
/// service's throttling it waits as a send does, each try with the client
/// `renew` gives (`past_throttle`).
pub async fn schedule<R, RF>(
    client: &TeamsClient,
    renew: R,
    o: &Outgoing,
    send_at_ms: i64,
) -> Result<String>
where
    R: Fn() -> RF,
    RF: std::future::Future<Output = Result<TeamsClient>>,
{
    ensure_one_channel(o)?;
    let url = format!("{}/v1/users/ME/drafts", client.chat_service_url());
    let body = schedule_body(o, send_at_ms);
    let (to, draft) = (&url, &body);
    let resp = past_throttle(client, renew, send_at_ms, |client| async move {
        client.chat_post(to, draft).await
    })
    .await?;
    let from_location = resp
        .headers()
        .get("location")
        .and_then(|l| l.to_str().ok())
        .and_then(|l| l.trim_end_matches('/').rsplit('/').next())
        .map(str::to_string);
    let body: serde_json::Value = resp.json().await.unwrap_or_default();
    Ok(from_location
        .or_else(|| {
            body.pointer("/message/id")
                .or_else(|| body.get("id"))
                .map(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .unwrap_or_else(|| v.to_string())
                })
        })
        .unwrap_or_default())
}

/// Run `call`, one try of scheduling a message for `send_at_ms` or of
/// changing a scheduled one, past the chat service's throttling as the
/// outbox sends (TASK-1002): a hold is waited out, and after a 429 it goes
/// again by the outbox's own rule ([`transport_retry`]: the longer of
/// Retry-After and its backoff, the same number of tries). Teams 26334
/// posts a draft with that policy too (`MessageDraftJob`), which also asks
/// again after a lost answer or a 5xx. OST doesn't: such a try may have
/// been taken, whether the service knows a draft sent twice isn't known,
/// and a second draft is a second message.
///
/// Each try goes with the client `renew` gives at that moment, as a
/// cancel's does ([`cancel_waiting`]): the tokens `client` began with may
/// run out during the wait. `client` only names the chat service.
///
/// The wait ends with nothing sent ([`user_action::Stopped`]) once this
/// account is signed out or another is signed in, and once the time chosen
/// has come, also while `renew` renews its tokens: the message goes back
/// to its box, never out at another time.
async fn past_throttle<T, R, RF, F, Fut>(
    client: &TeamsClient,
    renew: R,
    send_at_ms: i64,
    call: F,
) -> Result<T>
where
    R: Fn() -> RF,
    RF: std::future::Future<Output = Result<TeamsClient>>,
    F: Fn(TeamsClient) -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let in_time = || crate::clock::now_ms() < send_at_ms;
    // (A time already past when it's asked for isn't judged here.)
    let was_in_time = in_time();
    let sign_in = crate::auth::sign_in();
    let still = || sign_in == crate::auth::sign_in() && (in_time() || !was_in_time);
    let mut counts = Counts::default();
    let outbox_rule = |tries, asked: Option<std::time::Duration>| {
        let asked = asked.map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        transport_retry(tries, Some(429), &mut counts, asked)
    };
    let (renew, call, still) = (&renew, &call, &still);
    user_action::run_by(
        &client.chat_service_url(),
        still,
        outbox_rule,
        |_| async move {
            let client = renew().await?;
            if !still() {
                return Err(user_action::Stopped.into());
            }
            call(client).await
        },
    )
    .await
}

/// The size of the drafts page asked for (`api::drafts::page`,
/// `pageSize=200`).
pub const DRAFTS_PAGE_SIZE: usize = 200;

/// Whether a draft of the stream has gone: deleted ones stay there with a
/// `deletetime`, sent or deleted ones without content. A message of files
/// alone has no content either, and is no such draft (TASK-1075).
fn emptied(draft: &serde_json::Value) -> bool {
    draft.pointer("/properties/deletetime").is_some()
        || (without_text(draft)
            && super::files::parse_files(&draft["properties"]["files"]).is_empty())
}

fn without_text(draft: &serde_json::Value) -> bool {
    draft["content"].as_str().unwrap_or_default().is_empty()
}

/// Whether `draft`, not [`emptied`], may have been sent all the same: its
/// time `at_ms` has come and it holds files alone. (Whether the service
/// takes the files off a draft it sent isn't known; the text it does.)
fn maybe_sent(draft: &serde_json::Value, at_ms: i64, now_ms: i64) -> bool {
    without_text(draft) && at_ms <= now_ms
}

/// What an edit of a scheduled message goes onto, from the drafts page as
/// read just before it (TASK-1165): only a draft that is still there and
/// waiting gets the PUT. An [`emptied`] one (sent or cancelled), or a row
/// missing from a page that is complete (under DRAFTS_PAGE_SIZE) once its
/// own time (`was_at_ms`) has passed, is Gone; any other missing row, one
/// that is [`maybe_sent`], or a list that couldn't be had (`missing`, the
/// service's 404), is Unknown. 0.6.0 to 0.6.7 sent the PUT all the same,
/// without what the draft held, possibly onto a message already sent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EditOnto<'a> {
    /// The draft, waiting: the edit goes onto it.
    Draft(&'a serde_json::Value),
    /// Sent or cancelled: no edit.
    Gone,
    /// Not in the list as read, or maybe sent: no edit.
    Unknown,
}

pub fn edit_onto<'a>(
    page: &'a serde_json::Value,
    id: &str,
    was_at_ms: i64,
    now_ms: i64,
) -> EditOnto<'a> {
    if page["missing"].as_bool() == Some(true) {
        return EditOnto::Unknown;
    }
    let Some(drafts) = page["drafts"].as_array() else {
        return EditOnto::Unknown;
    };
    if let Some(d) = drafts.iter().find(|m| m["id"].as_str() == Some(id)) {
        return if emptied(d) {
            EditOnto::Gone
        } else if maybe_sent(d, was_at_ms, now_ms) {
            EditOnto::Unknown
        } else {
            EditOnto::Draft(d)
        };
    }
    if drafts.len() < DRAFTS_PAGE_SIZE && was_at_ms > 0 && was_at_ms <= now_ms {
        EditOnto::Gone
    } else {
        EditOnto::Unknown
    }
}

/// What a scheduled message's edit carries over from its draft as it
/// holds it (TASK-1165): the edit's body is a whole new one, and 0.6.0 to
/// 0.6.7 took off whatever it didn't build itself, without a word (a file,
/// a link's preview, a card, a post's subject and announcement). Values in
/// the draft's own form (a JSON string, an array), never rebuilt.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept {
    /// `properties.files`, unchanged.
    pub files: Option<serde_json::Value>,
    /// `properties.links`: kept for the links still in the text
    /// (links_still_in, at the body).
    pub links: Option<serde_json::Value>,
    /// `properties.cards`: all of them, or (its Loop taken out in the
    /// edit) all but the Loop component, in their order.
    pub cards: Option<serde_json::Value>,
    /// A post's `properties.subject`, `title` and `replyPermission`, as
    /// the draft has them.
    pub post: serde_json::Map<String, serde_json::Value>,
    /// The message's `postType` (Standard, Announcement).
    pub post_type: Option<serde_json::Value>,
    /// The draft's media-store references (a banner's picture, pictures,
    /// clips), less those of clips the edit took out.
    pub refs: Vec<String>,
}

/// Fit `o`, an edit's message, onto its scheduled `draft`: its recorded
/// clips back before the text (after a quote) unless the edit took them
/// out (`keep_clips`), its Loop component unless taken out (`keep_loop`),
/// and the rest of what the draft holds (Kept) for edit_body.
pub fn onto_draft(
    o: &mut Outgoing,
    draft: &serde_json::Value,
    keep_clips: bool,
    keep_loop: bool,
) -> Kept {
    let (clips, _, kept_loop) = kept_parts(draft, keep_clips, keep_loop);
    if !clips.is_empty() {
        let quote = o
            .quote
            .as_ref()
            .map(super::messages::quote_html)
            .unwrap_or_default();
        let text = o
            .content
            .strip_prefix(quote.as_str())
            .unwrap_or(&o.content)
            .to_string();
        o.content = format!("{quote}{clips}{text}");
    }
    if o.loop_component.is_none() {
        o.loop_component = kept_loop;
    }
    // (A clip taken out: its references go with it.)
    let (all_clips, _, _) = kept_parts(draft, true, false);
    let refs = draft["amsreferences"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r.as_str())
        .filter(|r| !r.is_empty() && (keep_clips || !all_clips.contains(r)))
        .map(str::to_string)
        .collect();
    let props = &draft["properties"];
    let given = |k: &str| props.get(k).filter(|v| !v.is_null()).cloned();
    let mut post = serde_json::Map::new();
    for k in ["subject", "title", "replyPermission"] {
        if let Some(v) = given(k) {
            post.insert(k.into(), v);
        }
    }
    Kept {
        files: given("files"),
        links: given("links"),
        cards: given("cards").and_then(|c| {
            if keep_loop {
                Some(c)
            } else {
                in_form(&c, |items| {
                    items.retain(|c| c["appId"] != "FluidEmbedCard");
                })
            }
        }),
        post,
        post_type: draft.get("postType").filter(|v| !v.is_null()).cloned(),
        refs,
    }
}

/// A list the service gives as an array or as its JSON string, changed by
/// `f` and given back in the same form; None for any other form.
fn in_form(
    v: &serde_json::Value,
    f: impl FnOnce(&mut Vec<serde_json::Value>),
) -> Option<serde_json::Value> {
    match v {
        serde_json::Value::String(s) => {
            let mut items: Vec<serde_json::Value> = serde_json::from_str(s).ok()?;
            f(&mut items);
            Some(serde_json::Value::Array(items).to_string().into())
        }
        serde_json::Value::Array(a) => {
            let mut items = a.clone();
            f(&mut items);
            Some(serde_json::Value::Array(items))
        }
        _ => None,
    }
}

/// A draft's link previews (`links`) for the links still in the edited
/// text (`content`), each unchanged: no preview for a link the edit took
/// out. URLs compared with HTML's entities decoded. None for a form OST
/// doesn't know (the body's own then, as before).
pub fn links_still_in(links: &serde_json::Value, content: &str) -> Option<serde_json::Value> {
    let text = super::messages::attr_unescaped(content);
    in_form(links, |items| {
        items.retain(|l| {
            l["url"].as_str().is_some_and(|u| {
                let u = super::messages::attr_unescaped(u);
                !u.is_empty() && text.contains(&u)
            })
        });
    })
}

/// Teams' PUT body for an edited scheduled message (measured, "OST TEST
/// 93"): the same envelope, the message carrying the draft's id (as its id
/// and draftId), the edit time and a new version; and what the draft held
/// that the edit keeps (`kept`, onto_draft).
pub fn edit_body(
    id: &str,
    o: &Outgoing,
    send_at_ms: i64,
    now_ms: i64,
    kept: &Kept,
) -> serde_json::Value {
    let mut b = schedule_body(o, send_at_ms);
    let m = &mut b["message"];
    if let Some(f) = &kept.files {
        m["properties"]["files"] = f.clone();
    }
    let content = m["content"].as_str().unwrap_or_default().to_string();
    if let Some(l) = kept
        .links
        .as_ref()
        .and_then(|l| links_still_in(l, &content))
    {
        m["properties"]["links"] = l;
    }
    if let Some(c) = &kept.cards {
        m["properties"]["cards"] = c.clone();
    }
    for (k, v) in &kept.post {
        m["properties"][k.as_str()] = v.clone();
    }
    if let Some(t) = &kept.post_type {
        m["postType"] = t.clone();
    }
    if !kept.refs.is_empty() {
        let mut refs: Vec<serde_json::Value> =
            m["amsreferences"].as_array().cloned().unwrap_or_default();
        for r in &kept.refs {
            if !refs.iter().any(|x| x.as_str() == Some(r.as_str())) {
                refs.push(r.as_str().into());
            }
        }
        m["amsreferences"] = refs.into();
    }
    m["id"] = id.into();
    m["properties"]["draftId"] = id.into();
    m["properties"]["edittime"] = now_ms.into();
    m["version"] = crate::clock::ms_iso(now_ms).unwrap_or_default().into();
    b
}

/// Change a scheduled message (its text or its time), keeping what its
/// draft held (`kept`, onto_draft): one try, which [`edit_draft`] makes.
pub async fn edit(
    client: &TeamsClient,
    id: &str,
    o: &Outgoing,
    send_at_ms: i64,
    kept: &Kept,
) -> Result<()> {
    anyhow::ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
        "Not a draft: {id}"
    );
    ensure_one_channel(o)?;
    let url = format!("{}/v1/users/ME/drafts/{id}", client.chat_service_url());
    let body = edit_body(id, o, send_at_ms, crate::clock::now_ms(), kept);
    client
        .chat_request(reqwest::Method::PUT, &url, &body)
        .await?;
    Ok(())
}

/// An edit of a scheduled message not made because its draft isn't
/// waiting (edit_onto): `gone` when it was sent or cancelled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotWaiting {
    pub gone: bool,
}

impl std::fmt::Display for NotWaiting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.gone {
            "the scheduled message was sent or deleted"
        } else {
            "the scheduled message isn't in your drafts"
        })
    }
}

impl std::error::Error for NotWaiting {}

/// Edit scheduled message `id` (TASK-1165): the drafts list read first,
/// and only a draft still waiting changed (edit_onto), with what it holds
/// kept (onto_draft); else no PUT, and the error is NotWaiting.
/// `was_at_ms`: its own time as listed. Under the chat service's
/// throttling it waits as a send does, each try with the client `renew`
/// gives (`past_throttle`), and each try reads the list again: while it
/// waited the message may have been sent, cancelled, or changed on another
/// device.
pub async fn edit_draft<R, RF>(
    client: &TeamsClient,
    renew: R,
    id: &str,
    o: &mut Outgoing,
    send_at_ms: i64,
    was_at_ms: i64,
    keep_clips: bool,
    keep_loop: bool,
) -> Result<()>
where
    R: Fn() -> RF,
    RF: std::future::Future<Output = Result<TeamsClient>>,
{
    let typed = &*o;
    let made = past_throttle(client, renew, send_at_ms, |client| async move {
        let page = super::drafts::page(&client).await?;
        let d = match edit_onto(&page, id, was_at_ms, crate::clock::now_ms()) {
            EditOnto::Draft(d) => d,
            EditOnto::Gone => return Err(NotWaiting { gone: true }.into()),
            EditOnto::Unknown => return Err(NotWaiting { gone: false }.into()),
        };
        // (Onto the edit as typed, each time: a clip is put back once.)
        let mut o = typed.clone();
        let kept = onto_draft(&mut o, d, keep_clips, keep_loop);
        edit(&client, id, &o, send_at_ms, &kept).await?;
        Ok(o)
    })
    .await?;
    *o = made;
    Ok(())
}

/// Cancel a scheduled message: one `DELETE v1/users/ME/drafts/{id}` with
/// no body, as Teams sends it (TASK-1178). Its outcome (the status, never
/// the message) is logged.
pub async fn cancel(client: &TeamsClient, id: &str) -> Result<()> {
    anyhow::ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
        "Not a draft: {id}"
    );
    let url = format!("{}/v1/users/ME/drafts/{id}", client.chat_service_url());
    match client.chat_delete(&url).await {
        Ok(resp) => {
            tracing::info!(
                draft = id,
                status = resp.status().as_u16(),
                "scheduled message cancelled"
            );
            Ok(())
        }
        Err(e) => {
            let status = e
                .chain()
                .find_map(|c| c.downcast_ref::<super::client::HttpError>())
                .map_or(0, |h| h.status);
            tracing::info!(draft = id, status, "scheduled message not cancelled");
            Err(e)
        }
    }
}

/// What a cancel came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cancelled {
    /// Deleted (or already gone before its time: cancelled elsewhere).
    Done,
    /// Its time came while the cancel waited, and it's no longer
    /// waiting: it was sent, and nothing was deleted.
    SentFirst,
}

/// Cancel a scheduled message as the person's own action (TASK-1178): a
/// hold is waited out and a 429 asked again, as Teams' transport does
/// ([`user_action`]). Each try goes with the client
/// `renew` gives at that moment, after any wait: the sign-in as it is then
/// (its tokens renewed if they lapsed), which `renew` checks is still the
/// cancel's account (from the same read as the token: an error there, such
/// as [`user_action::Stopped`], ends it with nothing sent);
/// `client` only names the chat service. Any try once its send time has
/// come (a hold can last past it) reads the drafts list first and judges
/// it as an edit does ([`edit_onto`]): only a list that proves it gone
/// (its draft emptied, or a whole list without it) means it was sent
/// before it could be cancelled ([`Cancelled::SentFirst`]), with no
/// DELETE. Waiting or not known (a list the service didn't have, a full
/// page): the DELETE goes, since on a gone draft it does no harm and a
/// cancel never sent does. The DELETE's own 404 or 410 is gone too:
/// cancelled before its time, sent after it. `still` ends the wait (a
/// quit, a sign-out, another sign-in).
pub async fn cancel_waiting<R, RF>(
    client: &TeamsClient,
    renew: R,
    id: &str,
    send_at_ms: i64,
    still: impl Fn() -> bool,
) -> Result<Cancelled>
where
    R: Fn() -> RF,
    RF: std::future::Future<Output = Result<TeamsClient>>,
{
    let url = format!("{}/v1/users/ME/drafts/{id}", client.chat_service_url());
    let renew = &renew;
    user_action::run(&url, still, |_| async move {
        let client = renew().await?;
        let client = &client;
        if crate::clock::now_ms() >= send_at_ms {
            let page = super::drafts::page(client).await?;
            if let EditOnto::Gone = edit_onto(&page, id, send_at_ms, crate::clock::now_ms()) {
                tracing::info!(
                    draft = id,
                    "its time came during the wait: sent, not cancelled"
                );
                return Ok(Cancelled::SentFirst);
            }
        }
        match cancel(client, id).await {
            Err(e) if gone_status(&e) => Ok(gone_by(send_at_ms, crate::clock::now_ms())),
            r => r.map(|()| Cancelled::Done),
        }
    })
    .await
}

/// A DELETE's answer that the draft is gone (404, 410), as drafts::delete
/// takes a box draft's 404.
fn gone_status(e: &anyhow::Error) -> bool {
    e.chain()
        .find_map(|c| c.downcast_ref::<super::client::HttpError>())
        .is_some_and(|h| matches!(h.status, 404 | 410))
}

/// A gone scheduled message: cancelled (elsewhere) before its time, sent
/// once its time `send_at_ms` has come.
pub fn gone_by(send_at_ms: i64, now_ms: i64) -> Cancelled {
    if now_ms >= send_at_ms {
        Cancelled::SentFirst
    } else {
        Cancelled::Done
    }
}

/// What a scheduled draft holds besides its text, for its edit to keep
/// (TASK-0420): its recorded clips' HTML (`<p>&nbsp;</p><video …
/// AMSVideo …>…</video>`, as a send puts them), the media-store objects
/// they refer to, and its Loop component.
pub fn kept_parts(
    draft: &serde_json::Value,
    keep_clips: bool,
    keep_loop: bool,
) -> (String, Vec<String>, Option<super::outbox::LoopEmbed>) {
    let content = draft["content"].as_str().unwrap_or_default();
    let mut clips = String::new();
    if keep_clips {
        let mut rest = content;
        while let Some(start) = rest.find("<video") {
            let Some(len) = rest[start..].find("</video>") else {
                break;
            };
            let end = start + len + "</video>".len();
            let video = &rest[start..end];
            if video.contains("http://schema.skype.com/AMSVideo") {
                clips.push_str("<p>&nbsp;</p>");
                clips.push_str(video);
            }
            rest = &rest[end..];
        }
    }
    let refs = draft["amsreferences"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r.as_str())
        .filter(|r| !r.is_empty() && clips.contains(r))
        .map(str::to_string)
        .collect();
    let loop_component = keep_loop
        .then(|| object(draft["properties"].get("cards")))
        .and_then(|cards| {
            cards.as_array()?.iter().find_map(|c| {
                (c["appId"] == "FluidEmbedCard").then(|| super::outbox::LoopEmbed {
                    component_url: c["content"]["componentUrl"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    card_client_id: c["cardClientId"].as_str().unwrap_or_default().to_string(),
                })
            })
        })
        .filter(|l| !l.component_url.is_empty() && !l.card_client_id.is_empty());
    (clips, refs, loop_component)
}

/// A field that the service may give as an object or as a JSON string.
fn object(v: Option<&serde_json::Value>) -> serde_json::Value {
    match v {
        Some(serde_json::Value::String(s)) => serde_json::from_str(s).unwrap_or_default(),
        Some(v) => v.clone(),
        None => serde_json::Value::Null,
    }
}

/// When a draft goes: `sendAt` as epoch ms (a number or its string) or an
/// ISO time.
fn send_at(details: &serde_json::Value) -> Option<i64> {
    let v = details.get("sendAt")?;
    v.as_i64().or_else(|| {
        let s = v.as_str()?;
        s.parse()
            .ok()
            .or_else(|| crate::clock::parse_instant(s).map(crate::clock::millis))
    })
}

/// The scheduled messages in a drafts list (`{"drafts": [...]}`; each
/// draft carries draftType, innerThreadId and draftDetails itself).
pub fn scheduled_from(page: &serde_json::Value, me: &str, own_name: &str) -> Vec<Scheduled> {
    let mut out = Vec::new();
    for m in page["drafts"].as_array().into_iter().flatten() {
        let props = &m["properties"];
        // Deleted (cancelled or sent) drafts stay in the stream, emptied.
        if emptied(m) {
            continue;
        }
        let kind = props
            .get("draftType")
            .or_else(|| m.get("draftType"))
            .and_then(|k| k.as_str())
            .unwrap_or("ScheduledDraft");
        if kind != "ScheduledDraft" {
            continue;
        }
        let conversation = props
            .get("innerThreadId")
            .or_else(|| m.get("innerThreadId"))
            .and_then(|c| c.as_str())
            .unwrap_or_default()
            .to_string();
        let details = {
            let d = object(props.get("draftDetails"));
            if d.is_null() {
                object(m.get("draftDetails"))
            } else {
                d
            }
        };
        let (Some(send_at_ms), false) = (send_at(&details), conversation.is_empty()) else {
            continue;
        };
        if maybe_sent(m, send_at_ms, crate::clock::now_ms()) {
            continue;
        }
        let Some(message) = super::messages::message_view(m, me, own_name) else {
            continue;
        };
        out.push(Scheduled {
            id: m["id"].as_str().unwrap_or_default().to_string(),
            conversation,
            send_at_ms,
            message,
        });
    }
    out.sort_by_key(|s| s.send_at_ms);
    out
}

/// Your scheduled messages (all chats): `GET v1/users/ME/drafts`.
pub async fn list(client: &TeamsClient, me: &str, own_name: &str) -> Result<Vec<Scheduled>> {
    // (The 48:drafts stream can't be read as a conversation; the drafts
    // list is its own resource, read as the open chat reads it: a 404 kept,
    // TASK-0916.)
    let page = super::drafts::page(client).await?;
    Ok(scheduled_from(&page, me, own_name))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    pub(super) fn outgoing() -> Outgoing {
        Outgoing {
            conversation_id: "19:ef213c7c46cf4036b11608300e96fee4@thread.v2".into(),
            client_message_id: "1604876585425334945".into(),
            content: "<p>OST TEST 90 scheduled</p>".into(),
            display_name: "OST Test 1".into(),
            sender_mri: "8:orgid:4287e791-1b98-4963-8b94-281c50472683".into(),
            compose_time: "2026-11-10T14:35:03.399Z".into(),
            arrival_ms: 1_794_321_303_399,
            created_ms: 0,
            state: super::super::outbox::SendState::Sending,
            pipeline_status: None,
            failures: 0,
            queued: false,
            server_id: None,
            quote: None,
            importance: String::new(),
            mentions: String::new(),
            subject: String::new(),
            title: String::new(),
            banner_theme: None,
            banner_image: None,
            shared_in_main: false,
            threads_layout: false,
            ams_references: Vec::new(),
            blur_hash: Vec::new(),
            url_preview: None,
            url_preview_on_send: false,
            app_card: None,
            bot_message_back: false,
            loop_component: None,
            reply_permission: String::new(),
            cross_post_channels: Vec::new(),
            in_channel: false,
            files: Vec::new(),
            local_files: Vec::new(),
        }
    }

    #[test]
    fn the_body_is_teams_scheduled_draft() {
        // As Teams sent "OST TEST 90" for 8:00 AM Pacific (16:00 UTC).
        let b = schedule_body(&outgoing(), 1_794_326_400_000);
        assert_eq!(b["draftType"], "ScheduledDraft");
        assert_eq!(b["draftDetails"]["sendAt"], "1794326400000");
        assert_eq!(
            b["innerThreadId"],
            "19:ef213c7c46cf4036b11608300e96fee4@thread.v2"
        );
        let m = &b["message"];
        assert_eq!(m["threadtype"], "streamofdrafts");
        assert_eq!(m["innerThreadId"], b["innerThreadId"]);
        assert_eq!(m["draftDetails"]["sendAt"], "2026-11-10T16:00:00.000Z");
        assert_eq!(m["properties"]["draftId"], "1604876585425334945");
        assert_eq!(m["clientmessageid"], "1604876585425334945");
        assert_eq!(m["content"], "<p>OST TEST 90 scheduled</p>");
        assert_eq!(m["crossPostChannels"], serde_json::json!([]));
    }

    #[test]
    fn a_reply_is_scheduled_in_its_thread() {
        // As Teams scheduled "OST TEST 420 scheduled reply from Teams" (winpc
        // 2026-12-01): the thread as the draft's innerThreadId, the message
        // the reply Teams would send (the channel as its conversation, its
        // replyChainId).
        let o = Outgoing {
            conversation_id: "19:7826@thread.tacv2;messageid=1796141107275".into(),
            ..outgoing()
        };
        let b = schedule_body(&o, 1_796_227_200_000);
        assert_eq!(
            b["innerThreadId"],
            "19:7826@thread.tacv2;messageid=1796141107275"
        );
        assert_eq!(b["draftDetails"]["sendAt"], "1796227200000");
        let m = &b["message"];
        assert_eq!(m["innerThreadId"], b["innerThreadId"]);
        assert_eq!(m["conversationid"], "19:7826@thread.tacv2");
        assert_eq!(
            m["conversationLink"],
            "blah/19:7826@thread.tacv2;messageid=1796141107275"
        );
        assert_eq!(m["replyChainId"], "1796141107275");
        assert_eq!(m["crossPostChannels"], serde_json::json!([]));
        assert_eq!(m["draftDetails"]["sendAt"], "2026-12-02T16:00:00.000Z");
    }

    #[test]
    fn an_edit_keeps_the_drafts_clip_and_loop() {
        let draft = serde_json::json!({
            "content": "<p>&nbsp;</p><video src=\"https://us-api.asm.skype.com/v1/objects/0-wus-d9-abc/views/video\" cardId=\"c1\" itemscope itemtype=\"http://schema.skype.com/AMSVideo\" data-duration=\"PT7.9S\" width=\"1280\" height=\"720\">Video-Clip</video><p>OST TEST 420 text</p>",
            "amsreferences": ["0-wus-d9-abc", "0-other"],
            "properties": {"cards": "[{\"appId\":\"FluidEmbedCard\",\"cardClientId\":\"card-1\",\"content\":{\"componentUrl\":\"https://x/loop\"}}]"}
        });
        let (clips, refs, lp) = kept_parts(&draft, true, true);
        assert!(clips.starts_with("<p>&nbsp;</p><video "));
        assert!(clips.ends_with("</video>"));
        assert!(!clips.contains("OST TEST 420 text"));
        assert_eq!(refs, vec!["0-wus-d9-abc".to_string()]);
        let lp = lp.expect("loop kept");
        assert_eq!(lp.card_client_id, "card-1");
        assert_eq!(lp.component_url, "https://x/loop");
        let (clips, refs, lp) = kept_parts(&draft, false, false);
        assert!(clips.is_empty() && refs.is_empty() && lp.is_none());
    }

    /// A scheduled announcement as Teams' drafts stream holds it, with
    /// everything an edit has to keep at once (TASK-1165): a recorded clip,
    /// two links (one the edit takes out), a file, a banner card, an
    /// adaptive card and a Loop component, a subject, title and reply
    /// permission, its post type and three media references.
    const CLIP: &str = r#"<video controls="" itemtype="http://schema.skype.com/AMSVideo" itemid="0-wus-d1-clip" src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-clip/views/video"></video>"#;
    fn announcement() -> serde_json::Value {
        let cards = json!([
            {"appId": "Announcement", "cardClientId": "", "content": {"type": "AdaptiveCard", "body": [{"type": "Image", "url": "https://us-api.asm.skype.com/v1/objects/0-wus-d2-banner/views/imgo"}]}},
            {"appId": "28:poll", "cardClientId": "c-2", "content": {"type": "AdaptiveCard", "body": [{"type": "TextBlock", "text": "Lunch?"}]}},
            {"appId": "FluidEmbedCard", "cardClientId": "card-1", "content": {"componentUrl": "https://x/loop"}}
        ]);
        let links = json!([
            {"@type": "http://schema.skype.com/HyperLink", "itemid": 0, "url": "https://x.example/a?b=1&c=2", "previewenabled": true, "preview": {"title": "A"}},
            {"@type": "http://schema.skype.com/HyperLink", "itemid": 1, "url": "https://y.example/gone", "previewenabled": true, "preview": {"title": "Y"}}
        ]);
        json!({
            "sequenceId": 7, "conversationid": "48:drafts", "draftType": "ScheduledDraft",
            "innerThreadId": "19:general@thread.tacv2", "draftDetails": {"sendAt": "1794326400000"},
            "id": "1794321304558", "clientmessageid": "1604876585425334945", "type": "Message",
            "messagetype": "RichText/Html", "contenttype": "Text",
            "content": format!("<p>&nbsp;</p>{CLIP}<p>Plans: https://x.example/a?b=1&amp;c=2 and https://y.example/gone</p>"),
            "from": "8:orgid:4287e791-1b98-4963-8b94-281c50472683", "imdisplayname": "OST Test 1",
            "composetime": "2026-11-10T14:00:00.000Z", "originalarrivaltime": "2026-11-10T14:00:00.000Z",
            "version": "1794321300000",
            "amsreferences": ["0-wus-d1-clip", "0-wus-d2-banner", "0-wus-d3-pic"],
            "postType": "Announcement",
            "properties": {
                "importance": "", "subject": "Plans", "title": "Big news", "replyPermission": "Moderators",
                "policyViolation": null, "cards": cards.to_string(), "links": links.to_string(),
                "files": r#"[{"@type":"http://schema.skype.com/File","version":2,"id":"7a1c","title":"plan.txt","objectUrl":"https://contoso-my.sharepoint.com/personal/a/Documents/plan.txt"}]"#,
                "mentions": "[]", "onbehalfof": null, "formatVariant": "TEAMS",
                "draftId": "1794321304558", "edittime": 1_794_321_300_000_i64,
                "blurHash": r#"[{"blurhash":"LEHV6nWB2yk8","imageId":"0-wus-d3-pic"}]"#
            }
        })
    }
    /// The edit of announcement(): its new text, as the edit box sends it.
    fn its_edit() -> Outgoing {
        let mut o = outgoing();
        o.conversation_id = "19:general@thread.tacv2".into();
        o.client_message_id = "1604876585425334945".into();
        o.content = "<p>Plans moved: https://x.example/a?b=1&amp;c=2</p>".into();
        o
    }
    fn list(v: &serde_json::Value) -> serde_json::Value {
        object(Some(v))
    }

    /// Every key the draft holds is in the PUT as it was, but those named
    /// here (a key OST forgets turns this red).
    #[test]
    fn an_edit_takes_nothing_off_that_it_doesnt_show() {
        let draft = announcement();
        let mut o = its_edit();
        let kept = onto_draft(&mut o, &draft, true, true);
        let b = edit_body(
            "1794321304558",
            &o,
            1_794_326_400_000,
            1_794_323_778_362,
            &kept,
        );
        let m = &b["message"];
        let allowed = [
            // The drafts stream's own, not the message's.
            "sequenceId",
            "conversationid",
            "draftType",
            "draftDetails",
            // The edit: its text, times and version.
            "content",
            "composetime",
            "originalarrivaltime",
            "version",
            "edittime",
            // Link previews for the links still in the text (below).
            "links",
            // Placeholders for pictures while they load: none in an edit.
            "blurHash",
        ];
        let mut changed = Vec::new();
        for (k, v) in draft.as_object().unwrap() {
            if k == "properties" {
                for (pk, pv) in v.as_object().unwrap() {
                    if m["properties"][pk.as_str()] != *pv && !allowed.contains(&pk.as_str()) {
                        changed.push(format!(
                            "properties.{pk}: {pv} -> {}",
                            m["properties"][pk.as_str()]
                        ));
                    }
                }
            } else if m[k.as_str()] != *v && !allowed.contains(&k.as_str()) {
                changed.push(format!("{k}: {v} -> {}", m[k.as_str()]));
            }
        }
        assert!(changed.is_empty(), "{changed:#?}");
        // The edited text with its clip before it (and its Loop's span
        // after it).
        let content = m["content"].as_str().unwrap();
        assert!(
            content.starts_with(&format!(
                "<p>&nbsp;</p>{CLIP}<p>Plans moved: https://x.example/a?b=1&amp;c=2</p>"
            )),
            "{content}"
        );
        // Only the preview of the link still there, unchanged.
        let links = list(&m["properties"]["links"]);
        assert_eq!(links, json!([list(&draft["properties"]["links"])[0]]));
    }

    /// Taken out in the edit: a Loop goes alone (the other cards stay in
    /// their order), a clip goes with its reference (the others stay), a
    /// link's preview goes with the link.
    #[test]
    fn what_the_edit_takes_out_goes_alone() {
        let draft = announcement();
        let mut o = its_edit();
        o.content = "<p>No links now</p>".into();
        let kept = onto_draft(&mut o, &draft, false, false);
        let b = edit_body("1794321304558", &o, 1_794_326_400_000, 1, &kept);
        let m = &b["message"];
        let cards = list(&draft["properties"]["cards"]);
        assert_eq!(list(&m["properties"]["cards"]), json!([cards[0], cards[1]]));
        assert!(m["properties"]["cards"].is_string(), "in the draft's form");
        assert_eq!(
            m["amsreferences"],
            json!(["0-wus-d2-banner", "0-wus-d3-pic"])
        );
        assert_eq!(m["content"], "<p>No links now</p>");
        assert_eq!(m["properties"]["links"], "[]");
        assert_eq!(m["properties"]["subject"], "Plans");
        assert_eq!(m["postType"], "Announcement");
        // New references join the kept ones once each.
        o.ams_references = vec!["0-wus-d3-pic".into(), "0-wus-d9-new".into()];
        let b = edit_body("1794321304558", &o, 1_794_326_400_000, 1, &kept);
        assert_eq!(
            b["message"]["amsreferences"],
            json!(["0-wus-d3-pic", "0-wus-d9-new", "0-wus-d2-banner"])
        );
    }

    /// Files, links and cards in the forms a draft can hold them: a JSON
    /// string or an array goes in its form; a form OST doesn't know:
    /// files unchanged, links and (a Loop taken out) cards as before
    /// ("[]"). None given: the body's own.
    #[test]
    fn a_drafts_lists_keep_their_form() {
        let o = outgoing();
        for f in [
            json!(r#"[{"title":"plan.txt","objectUrl":"https://x/plan.txt"}]"#),
            json!([{"title": "plan.txt", "objectUrl": "https://x/plan.txt", "extra": {"k": 1}}]),
            json!({"unknown": ["form", 1, null]}),
        ] {
            let draft = json!({"id": "1", "content": "<p>x</p>", "properties": {"files": f, "links": f, "cards": f}});
            let mut e = o.clone();
            let kept = onto_draft(&mut e, &draft, true, false);
            assert_eq!(kept.files.as_ref(), Some(&f));
            let b = edit_body("1", &e, 1_794_326_400_000, 1, &kept);
            assert_eq!(b["message"]["properties"]["files"], f);
            if f.is_object() {
                assert_eq!(b["message"]["properties"]["links"], "[]");
                assert_eq!(b["message"]["properties"]["cards"], "[]");
            } else {
                assert_eq!(
                    b["message"]["properties"]["links"].is_string(),
                    f.is_string()
                );
                assert_eq!(list(&b["message"]["properties"]["cards"]), list(&f));
            }
        }
        for draft in [
            json!({"id": "1", "properties": {}}),
            json!({"id": "1"}),
            json!({"id": "1", "properties": {"files": null, "links": null, "cards": null, "subject": null}, "postType": null}),
        ] {
            let mut e = o.clone();
            let kept = onto_draft(&mut e, &draft, true, true);
            assert_eq!(kept, Kept::default());
            let b = edit_body("1", &e, 1_794_326_400_000, 1, &kept);
            assert_eq!(b["message"]["properties"]["files"], "[]");
            assert_eq!(b["message"]["properties"]["cards"], "[]");
        }
    }

    /// The edit goes onto a draft still waiting, never onto a sent or
    /// cancelled one, nor without the draft read.
    #[test]
    fn an_edit_goes_only_onto_its_waiting_draft() {
        let past = 1_000;
        let now = 2_000;
        let future = 3_000;
        let d = |extra: serde_json::Value| {
            let mut m = json!({"id": "5", "content": "<p>x</p>", "properties": {}});
            for (k, v) in extra.as_object().unwrap() {
                if k == "deletetime" {
                    m["properties"]["deletetime"] = v.clone();
                } else {
                    m[k.as_str()] = v.clone();
                }
            }
            m
        };
        let page = json!({"drafts": [d(json!({}))]});
        assert!(matches!(edit_onto(&page, "5", future, now), EditOnto::Draft(m) if m["id"] == "5"));
        // (Still there and not emptied: waiting, even past its time.)
        assert!(matches!(
            edit_onto(&page, "5", past, now),
            EditOnto::Draft(_)
        ));
        for tomb in [
            d(json!({"content": ""})),
            d(json!({"deletetime": 1_900})),
            json!({"id": "5"}),
        ] {
            assert_eq!(
                edit_onto(&json!({"drafts": [tomb]}), "5", future, now),
                EditOnto::Gone
            );
        }
        let others = json!({"drafts": [{"id": "6", "content": "<p>y</p>"}]});
        assert_eq!(edit_onto(&others, "5", past, now), EditOnto::Gone);
        assert_eq!(edit_onto(&others, "5", future, now), EditOnto::Unknown);
        assert_eq!(edit_onto(&others, "5", 0, now), EditOnto::Unknown);
        let full: Vec<_> = (0..DRAFTS_PAGE_SIZE)
            .map(|i| json!({"id": (1000 + i).to_string(), "content": "<p>y</p>"}))
            .collect();
        assert_eq!(
            edit_onto(&json!({"drafts": full}), "5", past, now),
            EditOnto::Unknown
        );
        assert_eq!(
            edit_onto(&json!({"drafts": [], "missing": true}), "5", past, now),
            EditOnto::Unknown
        );
        assert_eq!(edit_onto(&json!({}), "5", past, now), EditOnto::Unknown);
    }

    #[test]
    fn an_edit_is_teams_put() {
        let b = edit_body(
            "1794323757462",
            &outgoing(),
            1_794_326_400_000,
            1_794_323_778_362,
            &Kept::default(),
        );
        assert_eq!(b["draftType"], "ScheduledDraft");
        assert_eq!(b["message"]["id"], "1794323757462");
        assert_eq!(b["message"]["properties"]["draftId"], "1794323757462");
        assert_eq!(
            b["message"]["properties"]["edittime"],
            1_794_323_778_362_i64
        );
        assert_eq!(b["message"]["version"], "2026-11-10T15:16:18.362Z");
        assert_eq!(
            b["message"]["draftDetails"]["sendAt"],
            "2026-11-10T16:00:00.000Z"
        );
    }

    #[test]
    fn scheduled_messages_come_from_the_drafts_stream() {
        // As the service listed "OST TEST 91" (scheduled from OST).
        let page = serde_json::json!({"drafts": [
            {"sequenceId": 2, "conversationid": "48:drafts", "draftType": "ScheduledDraft",
             "innerThreadId": "19:c@thread.v2", "draftDetails": {"sendAt": "1794326400000", "shouldCloneAmsReferences": true},
             "id": "1794321304556", "clientmessageid": "1327593053201991005", "messagetype": "RichText/Html",
             "content": "<p>OST TEST 90 scheduled</p>", "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1",
             "composetime": "2026-11-10T14:50:52.3010000Z", "originalarrivaltime": "2026-11-10T14:50:52.3010000Z",
             "properties": {"mentions": "[]", "cards": "[]", "draftId": "1327593053201991005"}},
            {"id": "1794321300000", "messagetype": "RichText/Html", "content": "",
             "from": "https://x/contacts/8:orgid:me", "properties": {"deletetime": "1794321399999"}},
        ]});
        let s = scheduled_from(&page, "8:orgid:me", "OST Test 1");
        assert_eq!(s.len(), 1, "cancelled drafts are left out");
        assert_eq!(s[0].id, "1794321304556");
        assert_eq!(s[0].conversation, "19:c@thread.v2");
        assert_eq!(s[0].send_at_ms, 1_794_326_400_000);
        assert_eq!(s[0].message.text, "OST TEST 90 scheduled");
    }
}

#[cfg(test)]
#[path = "scheduled_net_tests.rs"]
mod net_tests;

#[cfg(test)]
#[path = "scheduled_files_tests.rs"]
mod files_tests;
