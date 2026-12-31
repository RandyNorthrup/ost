// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Messages you pressed Send on that hadn't gone when OST closed
//! (TASK-1083): a New chat form's first messages waiting for their chat or
//! for the chat's box, and a first message waiting for its clip. Kept in
//! the account's own `held.json` (`state_file`), beside drafts.json and
//! not in it: drafts.json is read as chat id -> draft, and an entry of
//! another shape would fail an older version's whole read on a downgrade.
//! The file is written whole on every change (owner-only, atomic), not only
//! at quit, so a crash keeps what waited too.
//!
//! An item is the QML side's own JSON object (HeldMessages.qml): its `id`,
//! what was written, files, cloud lines, a clip, when it was written, the
//! account that held it and where it goes (a chat id, or the people and
//! topic of a chat not made yet). Rust checks only that each has an id.
//!
//! Nothing here sends: after a restart every item is held until you press
//! Send on it in its chat's box. A text or clip message then goes through
//! the outbox under the item's own id as its client message id
//! (`preset_client_message_id`), and at start an item whose id the outbox
//! holds is dropped, so it never comes back to go twice.
//!
//! A held file is known by its path, and only that is written. Somebody who
//! may write in its folder could put a link to another of your files there
//! before you press Send, so the item keeps where the path led when it was
//! held (`at`: [`Leads`]). At the restore, at Send and before its upload it
//! has to lead there still ([`stands`]); what's in the file may have changed.
//! One that wasn't there when it was held led nowhere, so whatever is at its
//! path later isn't taken for it: it counts as gone.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// The items in a held file's text, each an object with a non-empty `id`
/// (others are left out). None when the text isn't a list: such a file is
/// kept as it is, never written over (`HeldStore::load`).
pub(crate) fn parse(text: &str) -> Option<Vec<serde_json::Value>> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let list = v.as_array()?;
    Some(
        list.iter()
            .filter(|i| id_of(i).is_some())
            .cloned()
            .collect(),
    )
}

/// An item's id.
pub(crate) fn id_of(item: &serde_json::Value) -> Option<&str> {
    item.get("id")
        .and_then(|i| i.as_str())
        .filter(|i| !i.trim().is_empty())
}

/// The items whose id the outbox doesn't hold (`sent`: the outbox's client
/// message ids): one handed over to the outbox before a crash or a quit is
/// on its way there, and isn't held again.
pub(crate) fn not_handed_over(
    items: Vec<serde_json::Value>,
    sent: &[String],
) -> Vec<serde_json::Value> {
    items
        .into_iter()
        .filter(|i| id_of(i).is_none_or(|id| !sent.iter().any(|s| s == id)))
        .collect()
}

/// Where each held item's local files led when they were held, by the
/// item's id and the file's path as the item has it, every link on the way
/// followed. "" where that isn't known: the file wasn't there then, or the
/// item was written without it.
pub(crate) type Leads = BTreeMap<String, BTreeMap<String, String>>;

/// `item`'s local files, as it has them.
fn files_of(item: &serde_json::Value) -> impl Iterator<Item = &str> {
    item["message"]["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f.as_str())
        .filter(|f| !f.trim().is_empty())
}

/// Where `path` leads now ("" when there's nothing).
fn leads_to(path: &str) -> String {
    std::fs::canonicalize(crate::link_gate::file_url_to_path(path))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What `items`, just read, say of where their files led.
pub(crate) fn read_leads(items: &[serde_json::Value]) -> Leads {
    items
        .iter()
        .filter_map(|i| {
            let at = |f: &str| i["at"][f].as_str().unwrap_or_default().to_string();
            Some((
                id_of(i)?.to_string(),
                files_of(i).map(|f| (f.to_string(), at(f))).collect(),
            ))
        })
        .collect()
}

/// `json` (a JSON list of held messages, to be written) with where each
/// item's files led: as `known` says, and for a file new to its item as it
/// is now. `known` is that from here on. (An item's own `at` isn't asked:
/// one taken out and attached again is a new one.)
pub(crate) fn with_leads(json: &str, known: &mut Leads) -> String {
    let Some(mut items) = parse(json) else {
        return json.to_string();
    };
    let mut now = Leads::new();
    for i in &mut items {
        let id = id_of(i).unwrap_or_default().to_string();
        let old = known.get(&id);
        let at: BTreeMap<String, String> = files_of(i)
            .map(|f| {
                let led = old.and_then(|o| o.get(f)).cloned();
                (f.to_string(), led.unwrap_or_else(|| leads_to(f)))
            })
            .collect();
        if let Some(item) = i.as_object_mut() {
            item.remove("at");
            if !at.is_empty() {
                item.insert("at".into(), serde_json::json!(at));
            }
        }
        now.insert(id, at);
    }
    *known = now;
    serde_json::Value::Array(items).to_string()
}

/// Where the held item `id`'s file `path` led when it was held: "" where
/// that isn't known, and for a path that isn't one of its files to the
/// letter. None: no such item, so the message is this run's only, and its
/// files are taken as any message's.
fn led<'a>(known: &'a Leads, id: &str, path: &str) -> Option<&'a str> {
    let files = known.get(id)?;
    Some(files.get(path).map_or("", String::as_str))
}

/// Whether `path`, a file of the held item `id`, still leads where it did
/// when it was held (the same link to the same place counts). Never where
/// that isn't known: a file put there since, or a folder on the way to it
/// that's a link now, can't be told from yours. Nor a path the item doesn't
/// have ([`led`]).
pub(crate) fn stands(known: &Leads, id: &str, path: &str) -> bool {
    led(known, id, path).is_none_or(|at| !at.is_empty() && leads_to(path) == at)
}

/// The held item `id`'s file `path`, open for its upload: only if the file
/// that is open is the one it was held with ([`stands`], asked of the open
/// file, not of its path once more). So nothing put in the path's place
/// between that check and the upload's read is ever read.
pub(crate) fn opened(known: &Leads, id: &str, path: &str) -> anyhow::Result<std::fs::File> {
    use anyhow::Context;
    use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
    let led = led(known, id, path);
    // (A pipe put in its place isn't waited for.)
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(crate::link_gate::file_url_to_path(path))
        .with_context(|| format!("Cannot read {path}"))?;
    anyhow::ensure!(file.metadata()?.is_file(), "Not a file: {path}");
    if let Some(at) = led {
        let is = std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd()))?;
        anyhow::ensure!(
            !at.is_empty() && is.to_string_lossy() == at,
            "a held message's file is gone"
        );
    }
    Ok(file)
}

/// Of `paths` (the held item `id`'s local files and recording), those no
/// longer there or leading elsewhere now ([`stands`]); empty ones are left
/// out. One that isn't among its files is its recording, only asked for
/// being there: the recorder and the renderer alone name it, in OST's own
/// owner-only folder and never through a link (`recorder_file`,
/// `render_own_clip`; TASK-0995).
pub(crate) fn missing(known: &Leads, id: &str, paths: &[String]) -> Vec<String> {
    let files = known.get(id);
    let recording = |p: &str| files.and_then(|f| f.get(p)).is_none();
    let there = |p: &str| {
        std::fs::symlink_metadata(crate::link_gate::file_url_to_path(p)).is_ok()
            && (recording(p) || stands(known, id, p))
    };
    paths
        .iter()
        .filter(|p| !p.trim().is_empty())
        .filter(|p| !there(p))
        .cloned()
        .collect()
}

/// What the account's held file says, read once per sign-in.
#[derive(Debug, PartialEq)]
pub(crate) enum Loaded {
    /// No file, or an empty list.
    Nothing,
    Items(Vec<serde_json::Value>),
    /// There and not readable as a list: kept as it is, and nothing is
    /// written over it this run (an older or newer version's file, or a
    /// damaged one, isn't lost to the next save).
    Unreadable,
}

/// Read `path`.
pub(crate) fn load(path: &std::path::Path) -> Loaded {
    match std::fs::read_to_string(path) {
        Ok(t) => match parse(&t) {
            Some(items) if items.is_empty() => Loaded::Nothing,
            Some(items) => Loaded::Items(items),
            None => Loaded::Unreadable,
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Loaded::Nothing,
        Err(_) => Loaded::Unreadable,
    }
}

/// Write `items` to `path` whole (owner-only, atomic); an empty list
/// removes the file.
pub(crate) fn save(path: &std::path::Path, items: &[serde_json::Value]) -> std::io::Result<()> {
    if items.is_empty() {
        return match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        teams_cli::private_fs::create_private_dir(dir)?;
    }
    let text = serde_json::to_string(items).map_err(std::io::Error::other)?;
    teams_cli::private_fs::write_private(path, text.as_bytes())
}

/// The client message id the next message sent into a conversation takes
/// (a held item's id: `preset_client_message_id`), with that conversation.
static NEXT_ID: Mutex<Option<(String, String)>> = Mutex::new(None);

/// A held item goes from `conversation`'s box now: the message it sends
/// takes `id` as its client message id. Empty `id`: none (set right after
/// the send, so it never reaches a later one).
pub(crate) fn preset_client_message_id(conversation: &str, id: &str) {
    let mut n = NEXT_ID.lock().unwrap_or_else(|e| e.into_inner());
    *n = (!id.trim().is_empty() && !conversation.is_empty())
        .then(|| (conversation.to_string(), id.trim().to_string()));
}

/// The id preset for a message into `conversation`, taken once: only the
/// first message of that send gets it. Another conversation's stays.
pub(crate) fn take_client_message_id(conversation: &str) -> Option<String> {
    let mut n = NEXT_ID.lock().unwrap_or_else(|e| e.into_inner());
    match n.as_ref() {
        Some((c, _)) if c == conversation => n.take().map(|(_, id)| id),
        _ => None,
    }
}

/// The id preset for a message into `conversation`, left for it to take.
pub(crate) fn preset_for(conversation: &str) -> Option<String> {
    let n = NEXT_ID.lock().unwrap_or_else(|e| e.into_inner());
    n.as_ref()
        .filter(|(c, _)| c == conversation)
        .map(|(_, id)| id.clone())
}

/// The held item (`id`, None for a message that isn't one) that a message
/// sent in the sign-in `sent_in` lets go of, now that it's `now`'s. None
/// once somebody signed in since: that message went nowhere, and the item,
/// read again at the sign-in, is all there is of it.
pub(crate) fn done_with(id: Option<String>, sent_in: u64, now: u64) -> Option<String> {
    id.filter(|_| sent_in == now)
}

/// An account's held file read at sign-in (`path`), without what the outbox
/// already has (`sent`: handed over before a quit or a crash; written back
/// without them). `writable` says whether this sign-in may write it: false
/// while its file can't be read (kept as it is, never written over), true
/// otherwise, also after another account's unreadable one.
pub(crate) fn read_for_sign_in(
    path: &std::path::Path,
    sent: &[String],
    writable: &std::sync::atomic::AtomicBool,
) -> Vec<serde_json::Value> {
    use std::sync::atomic::Ordering::SeqCst;
    match load(path) {
        Loaded::Nothing => {
            writable.store(true, SeqCst);
            Vec::new()
        }
        Loaded::Unreadable => {
            tracing::warn!("held messages file can't be read: kept as it is, not written this run");
            writable.store(false, SeqCst);
            Vec::new()
        }
        Loaded::Items(items) => {
            writable.store(true, SeqCst);
            let n = items.len();
            let kept = not_handed_over(items, sent);
            if kept.len() != n
                && let Err(e) = save(path, &kept)
            {
                tracing::warn!("couldn't save the held messages: {e}");
            }
            kept
        }
    }
}

/// `json` (a JSON list of held messages) as the held file at `path`, whole,
/// when this sign-in may write it (`writable`, [`read_for_sign_in`]).
/// Whether it was kept.
pub(crate) fn write_for_sign_in(
    path: &std::path::Path,
    json: &str,
    writable: &std::sync::atomic::AtomicBool,
) -> bool {
    if !writable.load(std::sync::atomic::Ordering::SeqCst) {
        return false;
    }
    let Some(items) = parse(json) else {
        return false;
    };
    match save(path, &items) {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!("couldn't save the held messages: {e}");
            false
        }
    }
}

/// `send` under the held id `held` (its conversation and id, taken before
/// an upload): set for its message, and cleared after, so that one never
/// carries over to the next message whether `send` took it or not.
pub(crate) fn send_as<R>(held: Option<&(String, String)>, send: impl FnOnce() -> R) -> R {
    let Some((conversation, id)) = held else {
        return send();
    };
    preset_client_message_id(conversation, id);
    let r = send();
    preset_client_message_id("", "");
    r
}

#[cfg(test)]
#[path = "held_tests.rs"]
mod tests;
