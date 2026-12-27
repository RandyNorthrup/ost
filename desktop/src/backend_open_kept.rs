// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat's open from what OST kept (TASK-0935, TASK-1099), around
//! `load_messages`: when it begins and ends for the readers of its thread
//! (`teams_cli::api::thread_read`), and what comes after its messages are
//! on screen. A first open after a start shows its kept copy with what
//! changed since; whether its history was removed on another device and its
//! saved, followed and reminder marks are read then ([`after_load`]), the
//! kept ones standing meanwhile. The suggested replies come from that same
//! read of the conversation, or from the last one while nothing changed.

use super::*;
use teams_cli::api::thread_read;

/// An open's beginning ([`begin`]).
pub(super) struct Begun {
    pub(super) thread: thread_read::OpenBegun,
    /// Its load is followed by [`after_load`].
    pub(super) followed: bool,
}

#[derive(Default)]
struct Opens {
    /// First opens after a start whose late reads wait or run (true).
    late: HashMap<String, bool>,
    /// Chats whose load failed, its [`loaded`] with it: the load that
    /// tries again is followed by none.
    failed: HashSet<String>,
    /// The chat that asked for its suggested replies while it loads.
    replies: Option<String>,
}

fn opens() -> std::sync::MutexGuard<'static, Opens> {
    static O: OnceLock<std::sync::Mutex<Opens>> = OnceLock::new();
    O.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Whether `chat` was selected and hasn't loaded since (select_chat forgets
/// where it was read to, its load says it again).
fn selected_anew(chat: &str) -> bool {
    !read_at_open().lock().unwrap().contains_key(chat)
}

/// `chat`'s load begins: an open of it, if it was selected anew. A reload
/// isn't one.
pub(super) fn begin(chat: &str, row: &RowNow) -> Option<Begun> {
    selected_anew(chat).then(|| Begun {
        thread: open_as(chat, row),
        followed: !opens().failed.remove(chat),
    })
}

/// `chat`'s load is on its way, `full` or its newest page alone: if it was
/// selected anew, its other readers, all asked for after this
/// (`thread_read::reader`), wait for that to have looked at what is kept.
pub(super) fn expect(chat: &str, full: bool) {
    if full && selected_anew(chat) {
        thread_read::expect_opening(chat);
    }
}

/// `chat` is opened again while a load of its last visit runs, and none
/// starts for it (`Loads::open`, TASK-1029): its open, over since the chat
/// was left, goes on for whoever is asked for now, until that load ends.
/// They wait for nothing: that load has looked at what is kept, or does so
/// for itself.
pub(super) fn resume(chat: &str, row: &RowNow) {
    thread_read::expect_opening(chat);
    drop(open_as(chat, row));
}

fn open_as(chat: &str, row: &RowNow) -> thread_read::OpenBegun {
    thread_read::begin_opening(
        chat,
        row.thread.as_deref().unwrap_or_default(),
        list_is_current(),
    )
}

/// `chat`'s load has answered (Qt thread, once for each time it's
/// selected). Whether something is left to do ([`after_load`]).
pub(super) fn loaded(chat: &str) -> bool {
    let mut o = opens();
    if selected_anew(chat) {
        o.failed.insert(chat.to_string());
    }
    o.late.contains_key(chat) || o.replies.as_deref() == Some(chat)
}

/// `chat`'s load has ended: its messages are on screen ([`loaded`]), the
/// chat was left, or the load tried again what failed. Its open is over, so
/// its thread's next read is a new one; unless `running`, the chat loading
/// now, is this one again.
pub(super) fn over(chat: &str, running: Option<&str>) {
    if running != Some(chat) {
        thread_read::opened(chat);
    }
}

/// Nothing noted of the account's opens stays: its views go.
pub(super) fn forget() {
    *opens() = Opens::default();
}

/// The suggested replies of `chat`, loading now, are wanted with it.
pub(super) fn want_replies(chat: &str) {
    opens().replies = Some(chat.to_string());
}

/// `chat` opened from its copy on disk, `late`: with its late reads to come.
pub(super) fn opened_from_disk(chat: &str, late: bool) {
    let mut o = opens();
    if late {
        o.late.insert(chat.to_string(), false);
    } else {
        o.late.remove(chat);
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

/// Whether what only the conversation says can wait until the messages are
/// on screen: the chat list, current, has the chat and said where you have
/// read it to, and no push named it (a history removed while OST runs is
/// pushed).
pub(super) fn conversation_waits(chat: &str, row: &RowNow) -> bool {
    row.last.is_some()
        && list_is_current()
        && !pushed_since_load(chat)
        && api::messages::known_read_position(chat).is_some()
}

/// Saved, followed, read-to and reminder marks as `rc` has them.
pub(super) fn apply_marks(
    timeline: &mut [api::messages::MessageView],
    (saved, follow, horizons, reminders): &api::msgactions::RcMetadata,
) {
    api::messages::apply_following(timeline, follow);
    api::messages::apply_thread_horizons(timeline, horizons);
    for m in timeline.iter_mut() {
        m.saved = saved.contains(&m.id);
        m.reminder_due = reminders.get(&m.id).copied().unwrap_or(0);
    }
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

/// What [`after_load`] came to.
#[derive(Debug, Default, PartialEq)]
pub(super) struct After {
    /// The kept timeline changed.
    pub(super) changed: bool,
    /// The suggested replies are wanted: as kept now.
    pub(super) replies: bool,
}

/// What `chat`'s open leaves for when its messages are on screen: a first
/// open after a start's late reads, and the suggested replies, which take a
/// read of their own only when neither the open nor a push brought them and
/// their row could show.
pub(super) async fn after_load(chat: &str) -> After {
    let (late, replies) = {
        let mut o = opens();
        let late = match o.late.get_mut(chat) {
            Some(running) if !*running => {
                *running = true;
                true
            }
            _ => false,
        };
        let replies = o.replies.as_deref() == Some(chat);
        if replies {
            o.replies = None;
        }
        (late, replies)
    };
    let mut after = After {
        changed: false,
        replies,
    };
    let generation = crate::timeline_cache::generation();
    let client = match TeamsClient::new().await {
        Ok(c) => c,
        Err(e) => {
            tracing::debug!("after a chat's open: {}", short_error(&e));
            if late {
                opens().late.insert(chat.to_string(), false);
            }
            return after;
        }
    };
    if late {
        let (changed, done) = read_late(&client, generation, chat).await;
        after.changed = changed;
        opened_from_disk(chat, !done);
    }
    let owner = client.self_mri().unwrap_or_default();
    if replies
        && api::smart_replies::kept(&owner, chat).is_none()
        && replies_could_show(chat)
        && let Err(e) = api::smart_replies::for_chat(&client, chat).await
    {
        tracing::debug!("suggested replies unavailable: {}", short_error(&e));
    }
    after
}

/// Whether the suggested replies' row could show: one of the newest three
/// messages is someone else's (Conversation.qml's smartReplyItems).
fn replies_could_show(chat: &str) -> bool {
    server_timelines()
        .lock()
        .unwrap()
        .get(chat)
        .is_none_or(|t| {
            t.iter()
                .rev()
                .filter(|m| m.kind == "message")
                .take(3)
                .any(|m| !m.mine && !m.deleted)
        })
}

/// A first open after a start's late reads, made together: whether
/// `chat`'s history was removed meanwhile, and its marks. Whether they
/// changed its timeline, and whether both were read and stand (else its
/// next open asks again).
async fn read_late(client: &TeamsClient, generation: u64, chat: &str) -> (bool, bool) {
    let writes = api::messages::writes_to(chat);
    let rc_pushes = rc_pushes_now();
    let (state, rc) = tokio::join!(
        retry_throttled(|| api::messages::conversation_state(client, chat)),
        retry_throttled(|| api::msgactions::rc_metadata(client, chat)),
    );
    // (Changed here or named by a push meanwhile: the reload that follows
    // reads it all, and this may be from before.)
    if api::messages::writes_to(chat) != writes || pushed_since_load(chat) {
        return (false, false);
    }
    for e in [state.as_ref().err(), rc.as_ref().err()]
        .into_iter()
        .flatten()
    {
        tracing::debug!("after a chat's open: {}", short_error(e));
    }
    let rc = rc.ok().filter(|_| rc_pushes_now() == rc_pushes);
    let done = state.is_ok() && rc.is_some();
    {
        let mut extras = open_extras().lock().unwrap();
        // (Forgotten meanwhile: its next read is a full one.)
        let Some(x) = extras.get_mut(chat) else {
            return (false, true);
        };
        if let Ok((facts, _)) = &state {
            x.cleared = facts.cleared_ms;
            x.modality = facts.modality.clone();
        }
        if let Some(rc) = &rc {
            x.rc = rc.clone();
            x.rc_pushes = rc_pushes;
        }
    }
    let (changed, snapshot, timeline) = {
        let mut timelines = server_timelines().lock().unwrap();
        let Some(t) = timelines.get_mut(chat) else {
            return (false, done);
        };
        let before = serde_json::to_string(&*t).ok();
        if let Ok((facts, _)) = &state {
            let mut cleared = cleared_history().lock().unwrap();
            match facts.cleared_ms {
                Some(at) => cleared.insert(chat.to_string(), at),
                None => cleared.remove(chat),
            };
            t.retain(|m| after_cleared(&m.id, facts.cleared_ms));
        }
        if let Some(rc) = &rc {
            apply_marks(t, rc);
        }
        (
            before != serde_json::to_string(&*t).ok(),
            crate::timeline_cache::snapshot(),
            t.clone(),
        )
    };
    let open = open_to_keep(client, chat);
    keep_on_disk(client, generation, snapshot, chat, &timeline, open);
    (changed, done)
}

/// A new start, for tests: nothing noted of `chat`'s opens.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(super) fn forget_for_tests(chat: &str) {
    let mut o = opens();
    o.late.remove(chat);
    o.failed.remove(chat);
}

#[cfg(test)]
#[path = "backend_open_kept_tests.rs"]
mod tests;
