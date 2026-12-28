// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Roamed drafts sent or cleared here whose delete isn't answered yet
//! (TASK-1381). A sent text's draft is deleted on the chat service after a
//! short wait; where OST is closed before, or the delete fails, the draft is
//! still there at the next start, and the text came back into its chat's box
//! to be sent twice. So its id is kept in the profile's state folder from the
//! moment it is sent until the delete is answered: no drafts list brings it
//! back meanwhile, and one that shows it as it went from here has it deleted
//! once more. What another device wrote in it since is that device's: it is
//! never deleted for this one, nor hidden ([`by_list`]). Kept with the
//! account it was made in, never sent with another's sign-in; the file goes
//! at sign-out and when another account signs in here, as the drafts' does.
//! The text itself isn't kept, only its digest ([`text_mark`]).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use teams_cli::api::drafts::{Roamed, text_mark};

/// A draft to delete.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Kept {
    /// Its id on the chat service.
    pub(crate) id: String,
    /// Its chat, as the drafts are kept by.
    pub(crate) chat: String,
    /// The account it was made in (its MRI).
    pub(crate) account: String,
    /// When it was sent or cleared here (epoch ms).
    pub(crate) at_ms: i64,
    /// What it last roamed as from here ([`text_mark`]), "" where not known.
    #[serde(default)]
    pub(crate) text: String,
}

#[derive(Default)]
struct Store {
    path: Option<PathBuf>,
    kept: Vec<Kept>,
}

fn lock() -> std::sync::MutexGuard<'static, Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    let store = STORE.get_or_init(Default::default);
    store.lock().unwrap_or_else(|e| e.into_inner())
}

/// How long one is kept at most: a draft whose delete never went in that
/// time is no text somebody is about to send again.
const KEEP_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// Reads what an earlier run kept at `path` (`None`: memory only), as of
/// `now_ms`.
pub(crate) fn open(path: Option<PathBuf>, now_ms: i64) -> Vec<Kept> {
    let mut s = lock();
    s.kept = path
        .as_deref()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Vec<Kept>>(&b).ok())
        .unwrap_or_default();
    s.kept.retain(|k| now_ms - k.at_ms < KEEP_MS);
    s.path = path;
    s.kept.clone()
}

/// Those kept now.
pub(crate) fn kept() -> Vec<Kept> {
    lock().kept.clone()
}

fn save(s: &Store) {
    let Some(path) = &s.path else { return };
    let saved = if s.kept.is_empty() {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        serde_json::to_vec(&s.kept)
            .map_err(std::io::Error::other)
            .and_then(|b| teams_cli::private_fs::write_private(path, &b))
    };
    if let Err(e) = saved {
        tracing::warn!("drafts to delete not saved: {e}");
    }
}

/// `k` was sent or cleared here: kept until [`forget`]. Again for the same
/// id it is the later one, but with the same text there it keeps the earlier
/// time: what is there since that one is another device's.
pub(crate) fn add(mut k: Kept) {
    let mut s = lock();
    if let Some(i) = s.kept.iter().position(|q| q.id == k.id) {
        let was = s.kept.remove(i);
        if was.text == k.text {
            k.at_ms = k.at_ms.min(was.at_ms);
        }
    }
    s.kept.push(k);
    save(&s);
}

/// The draft `id` is deleted, or the chat's next text is there under it.
pub(crate) fn forget(id: &str) {
    let mut s = lock();
    let before = s.kept.len();
    s.kept.retain(|q| q.id != id);
    if s.kept.len() != before {
        save(&s);
    }
}

/// None is kept any more, here and on disk (a sign-out, another account).
pub(crate) fn clear() {
    let mut s = lock();
    s.kept.clear();
    save(&s);
}

/// What a drafts list says about a kept draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ByList {
    /// It is there as it went from here: to be deleted.
    Delete,
    /// It is deleted there already.
    Gone,
    /// Another device wrote another text in it since: that one's now.
    Theirs,
    /// Nothing: the list doesn't show it. A list isn't whole, and what is in
    /// it by now may be another device's, so it waits for one that does.
    Wait,
}

/// The decision for `k`, by the drafts read. A text that is there still as
/// it went from here is deleted whatever the times say, as this device's
/// clock isn't the service's; another text only where it isn't newer than
/// the send.
pub(crate) fn by_list(k: &Kept, list: &[Roamed]) -> ByList {
    match list.iter().find(|r| r.id == k.id) {
        None => ByList::Wait,
        Some(r) if r.deleted => ByList::Gone,
        Some(r) if r.time_ms > k.at_ms && text_mark(&r.content) != k.text => ByList::Theirs,
        Some(_) => ByList::Delete,
    }
}

#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
#[path = "draft_deletes_tests.rs"]
mod tests;
