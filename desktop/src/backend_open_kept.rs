// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat's open from what OST kept (TASK-0935), around `load_messages`:
//! when it begins for the readers of its thread
//! (`teams_cli::api::thread_read`), and whether what is kept of that stands.

use super::*;
use teams_cli::api::thread_read;

/// Whether `chat` was selected and hasn't loaded since (select_chat forgets
/// where it was read to, its load says it again).
fn selected_anew(chat: &str) -> bool {
    !read_at_open().lock().unwrap().contains_key(chat)
}

/// `chat`'s load begins: an open of it, if it was selected anew. A reload
/// isn't one.
pub(super) fn begin(chat: &str, row: &RowNow) -> Option<thread_read::OpenBegun> {
    selected_anew(chat).then(|| {
        let stamp = row.thread.as_deref().unwrap_or_default();
        thread_read::begin_opening(chat, stamp, list_is_current())
    })
}

/// `chat` was selected, `loading`: its load is on its way. Its other
/// readers wait for that to have looked at what is kept.
pub(super) fn expect(chat: &str, loading: bool) {
    if loading && selected_anew(chat) {
        thread_read::expect_opening(chat);
    }
}

/// Whether pins, members and properties kept with the thread stamp `kept`
/// stand: the chat list, read in this run with no push lost since, gives
/// the chat the same, and no push named the chat since the start (a pin or
/// a member change may be on its way to the list; Codex on #824).
pub(super) fn thread_stands(chat: &str, kept: &str, row: &RowNow) -> bool {
    list_is_current()
        && !pushed_since_load(chat)
        && !kept.is_empty()
        && row.thread.as_deref() == Some(kept)
}

/// What the disk keeps for the next start's open of `chat` besides its
/// messages, from its last full read.
pub(super) fn open_to_keep(client: &TeamsClient, chat: &str) -> Option<serde_json::Value> {
    let x = open_extras().lock().unwrap().get(chat).cloned()?;
    let older = older_pages()
        .lock()
        .unwrap()
        .get(chat)
        .and_then(|(_, o)| o.clone());
    serde_json::to_value(KeptOpen {
        cleared: x.cleared,
        modality: x.modality,
        rc: x.rc,
        pinned: x.pinned,
        older,
        rc_pushes: x.rc_pushes,
        members: api::messages::kept_members(chat).unwrap_or_default(),
        sync: x.sync,
        view: thread_read::for_next_run(client, chat, &x.thread),
        thread: x.thread,
        from: x.from,
        newest: newest_seen().lock().unwrap().get(chat).copied(),
        at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default(),
    })
    .ok()
}

/// Whether a drafts list read at `read` is looked at for the first time: a
/// kept one taken again tells nothing new of the scheduled messages whose
/// edits wait (`return_gone_scheduled_edits`).
pub(super) fn first_look(read: api::drafts_kept::When) -> bool {
    static LOOKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    LOOKED.fetch_max(read.mark, std::sync::atomic::Ordering::SeqCst) < read.mark
}
