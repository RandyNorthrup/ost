// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Edits that weren't saved (TASK-1012): what the edit box held, kept as
//! that message's edit draft until Edit on it is chosen again and saved or
//! cancelled. In memory only, by chat and message, and emptied at sign-out
//! (each account runs in its own process), so one account's text never
//! shows for another, nor in another chat or for another message.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

/// What an edit box held: its own HTML, its quote and pictures as the box
/// sent them (JSON), its delivery option, and the rest of what Done sent
/// (`extras`: ComposeBox's editExtras, with a clip recorded in the edit,
/// files added or removed, a post's subject), as JSON.
#[derive(Default, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct EditBack {
    pub(crate) html: String,
    pub(crate) quote: String,
    pub(crate) media: String,
    pub(crate) importance: String,
    pub(crate) extras: String,
    /// The sign-in session the edit began in
    /// ([`teams_cli::auth::session`]): an edit that fails after a
    /// sign-out is the last account's, kept for no one.
    #[serde(skip)]
    pub(crate) session: u64,
    /// A scheduled message's own time when its edit was made (epoch ms; 0
    /// for any other message): gone from a whole list only once that time
    /// has passed (TASK-1001).
    #[serde(skip)]
    pub(crate) was_at_ms: i64,
}

fn kept() -> &'static Mutex<HashMap<(String, String), EditBack>> {
    static KEPT: OnceLock<Mutex<HashMap<(String, String), EditBack>>> = OnceLock::new();
    KEPT.get_or_init(Default::default)
}

/// The messages (chat, message) an edit of this run was saved or refused
/// on: what an earlier run left of one is older ([`restore`]).
fn settled() -> &'static Mutex<HashSet<(String, String)>> {
    static SETTLED: OnceLock<Mutex<HashSet<(String, String)>>> = OnceLock::new();
    SETTLED.get_or_init(Default::default)
}

/// `message` in `chat` was edited in this run. Before its draft changes,
/// so a [`restore`] that comes between the two is replaced or dropped by
/// what follows, never the other way round.
fn mark_settled(chat: &str, message: &str) {
    if let Ok(mut s) = settled().lock() {
        s.insert((chat.into(), message.into()));
    }
}

/// Put back the text an earlier run's edit of `message` in `chat` left
/// (read at this start, which can take a while), unless this run edited
/// the message meanwhile: false then, and its draft, if any, stays
/// (TASK-1179; Codex on #1155).
pub(crate) fn restore(chat: &str, message: &str, back: EditBack) -> bool {
    let Ok(s) = settled().lock() else {
        return false;
    };
    if s.contains(&(chat.to_string(), message.to_string())) {
        return false;
    }
    keep(chat, message, back);
    true
}

/// Keep `back` as the edit draft of `message` in `chat`, in place of any
/// before it.
pub(crate) fn keep(chat: &str, message: &str, back: EditBack) {
    if chat.is_empty() || message.is_empty() {
        return;
    }
    if let Ok(mut k) = kept().lock() {
        k.insert((chat.into(), message.into()), back);
    }
}

/// The edit draft of `message` in `chat`, if one is kept.
pub(crate) fn draft(chat: &str, message: &str) -> Option<EditBack> {
    kept()
        .lock()
        .ok()?
        .get(&(chat.to_string(), message.to_string()))
        .cloned()
}

/// An edit's quote as its draft keeps it (JSON; empty for none): the quote
/// rebuilt from the stored message by its id (quote_from_view), so what a
/// restored edit shows and sends never depends on a masked view.
pub(crate) fn kept_quote(quote: &Option<teams_cli::api::messages::Quote>) -> String {
    quote
        .as_ref()
        .and_then(|q| serde_json::to_string(q).ok())
        .unwrap_or_default()
}

/// The edit draft of `message` in `chat` for its edit box (JSON), its
/// quote's author as the chat's meeting allows now: a draft kept while the
/// meeting showed more must not show a name it hides since. (What Done then
/// sends is rebuilt from the stored message by the quote's id,
/// quote_from_view, as for any quote a box hands back.)
pub(crate) fn shown_json(chat: &str, message: &str) -> Option<String> {
    let mut d = draft(chat, message)?;
    if let Ok(q) = serde_json::from_str::<serde_json::Value>(&d.quote) {
        let shown = crate::backend::identity_mask::shown_quote(chat, &q);
        d.quote = serde_json::to_string(&shown).ok()?;
    }
    serde_json::to_string(&d).ok()
}

/// Forget the edit draft of `message` in `chat` (its edit saved, or
/// cancelled).
pub(crate) fn drop_draft(chat: &str, message: &str) {
    if let Ok(mut k) = kept().lock() {
        k.remove(&(chat.to_string(), message.to_string()));
    }
}

/// After an edit of `message` in `chat` that held `back`: saved, its
/// draft goes; not saved (refused, throttled, no network), `back` is kept
/// as its draft and the answer is true, for the person to be told. Only
/// in the sign-in session the edit began in: after a sign-out (and any
/// sign-in since) nothing is kept and no one is told.
pub(crate) fn settle(
    chat: &str,
    message: &str,
    back: EditBack,
    result: &anyhow::Result<()>,
) -> bool {
    match result {
        Ok(()) => {
            mark_settled(chat, message);
            drop_draft(chat, message);
            false
        }
        Err(_) => {
            let session = back.session;
            teams_cli::auth::save_in_session(session, || {
                mark_settled(chat, message);
                keep(chat, message, back);
            })
        }
    }
}

/// A scheduled message's row id (`scheduled:{draft id}`, the message
/// list's): its edit draft is kept by that alone, with the conversation it
/// goes to (TASK-1001). Its row is in no chat's timeline, so the chat it
/// is edited from (the one shown, a thread window's) can't find it again.
pub(crate) const SCHEDULED: &str = "scheduled:";

/// Whether `message` is a scheduled message's row id.
pub(crate) fn is_scheduled(message: &str) -> bool {
    message.starts_with(SCHEDULED)
}

/// Where the kept edit of the scheduled message `message` goes (its
/// conversation, the key shown_json masks its quote by).
pub(crate) fn scheduled_chat(message: &str) -> Option<String> {
    let k = kept().lock().ok()?;
    k.keys().find(|(_, m)| m == message).map(|(c, _)| c.clone())
}

/// Take the kept edit of the scheduled message `message` out, with the
/// conversation it goes to (a Delete holds it while its cancel waits,
/// TASK-1178).
pub(crate) fn take_scheduled(message: &str) -> Option<(String, EditBack)> {
    let mut k = kept().lock().ok()?;
    let key = k.keys().find(|(_, m)| m == message).cloned()?;
    k.remove(&key).map(|b| (key.0, b))
}

/// Tests that clear the kept edits, or need theirs kept meanwhile, take
/// this first.
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

/// Forget the kept edit of the scheduled message `message`.
pub(crate) fn drop_scheduled(message: &str) {
    if let Ok(mut k) = kept().lock() {
        k.retain(|(_, m), _| m != message);
    }
}

/// The kept edits of scheduled messages that have gone (`page`, the
/// drafts list as read; `now_ms`; scheduled_gone): sent at their time as
/// they were, or deleted elsewhere, so Edit is gone with them. Taken out,
/// with the conversation each went to, for its words to go back to that
/// chat's box (never lost, never sent by themselves).
pub(crate) fn take_gone_scheduled(
    page: &serde_json::Value,
    now_ms: i64,
) -> Vec<(String, EditBack)> {
    kept()
        .lock()
        .map(|mut k| gone_scheduled(&mut k, page, now_ms))
        .unwrap_or_default()
}

pub(crate) fn gone_scheduled(
    kept: &mut HashMap<(String, String), EditBack>,
    page: &serde_json::Value,
    now_ms: i64,
) -> Vec<(String, EditBack)> {
    let gone: Vec<(String, String)> = kept
        .iter()
        .filter(|((_, m), b)| {
            m.strip_prefix(SCHEDULED)
                .is_some_and(|id| scheduled_gone(page, id, b.was_at_ms, now_ms))
        })
        .map(|(key, _)| key.clone())
        .collect();
    gone.into_iter()
        .filter_map(|key| kept.remove(&key).map(|b| (key.0, b)))
        .collect()
}

/// Whether the scheduled message whose draft id is `id` has gone, by the
/// drafts list (`page`): it stands there emptied (sent or deleted drafts
/// stay in the stream so, with a delete time or no content); or the list
/// is whole (under its page size: the stream also holds every roamed draft
/// and those emptied ones, so a long history fills it) and it isn't in it
/// and its own time (`was_at_ms`) has passed. A list that couldn't be had
/// (`missing`, the service's 404) says nothing: it stays kept.
pub(crate) fn scheduled_gone(
    page: &serde_json::Value,
    id: &str,
    was_at_ms: i64,
    now_ms: i64,
) -> bool {
    // (The same rule as the edit's own: api::scheduled::edit_onto.)
    matches!(
        teams_cli::api::scheduled::edit_onto(page, id, was_at_ms, now_ms),
        teams_cli::api::scheduled::EditOnto::Gone
    )
}

/// What a refused edit of a scheduled message held (TASK-1001), to come
/// back in its edit box: its time too, in `extras` (`scheduleAt`, ms), as
/// the box had it at Done; the message's own time then (`was_at_ms`) and
/// its delivery option (`importance`, as it was scheduled).
pub(crate) fn scheduled_back(
    html: String,
    quote: String,
    media: String,
    extras: &str,
    at_ms: i64,
    was_at_ms: i64,
    importance: String,
) -> EditBack {
    let mut x: serde_json::Value = serde_json::from_str(extras).unwrap_or_default();
    if !x.is_object() {
        x = serde_json::json!({});
    }
    x["scheduleAt"] = serde_json::json!(at_ms);
    EditBack {
        html,
        quote,
        media,
        importance,
        extras: x.to_string(),
        session: teams_cli::auth::session(),
        was_at_ms,
    }
}

/// A scheduled message's kept edit whose message went (or was deleted)
/// as the draft of its chat's box (`draft_json`'s form): its words,
/// pictures, quote and delivery option, with no time (that time has passed, or it was
/// cancelled), so nothing goes until the person sends it. Its html is the
/// edit box's RichText export (ComposeBox.formattedText), so it says
/// `richExport`: read back as Qt's HTML, code blocks, quote blocks and
/// inline code lost their form (returned_draft, Conversation's loadDraft).
pub(crate) fn as_box_draft(back: &EditBack) -> serde_json::Value {
    let parse = |s: &str| serde_json::from_str::<serde_json::Value>(s).ok();
    serde_json::json!({
        "text": teams_cli::api::strip_html(&back.html).trim(),
        "html": back.html,
        "media": parse(&back.media).filter(|m| m.is_array()).unwrap_or_else(|| serde_json::json!([])),
        "quote": parse(&back.quote).filter(|q| q.is_object()).unwrap_or(serde_json::Value::Null),
        "importance": if back.importance == "high" || back.importance == "urgent" { back.importance.as_str() } else { "" },
        "scheduleAt": 0,
        "richExport": true,
    })
}

/// Sign-out: every edit draft goes.
pub(crate) fn clear() {
    if let Ok(mut k) = kept().lock() {
        k.clear();
    }
    if let Ok(mut s) = settled().lock() {
        s.clear();
    }
}

#[cfg(test)]
#[path = "edit_drafts_tests.rs"]
mod tests;
