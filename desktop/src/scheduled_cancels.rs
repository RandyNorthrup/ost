// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Scheduled messages' cancels on their way (TASK-1178). A cancel made
//! while the chat service holds calls (a 429) waits the hold out, as
//! Teams' does; meanwhile its row says "Cancelling…". It's kept in the
//! profile's state folder with the account it was made in, so a quit
//! doesn't lose it: the next start sends it if the message still waits.
//! It's never sent with another account's sign-in (each account runs in
//! its own process, and the file goes at sign-out and when another
//! account signs in here). What a cancel came to shows on its row: still
//! waiting to be cancelled, couldn't be cancelled (the message still
//! goes), or sent before the cancel could reach Teams.
//!
//! An unsaved edit of the message (TASK-1001's) is held with its cancel,
//! out of the kept edits while it waits (a list read then can't give the
//! deleted words back): a cancel that fails for good puts it back under
//! its message, one that went (or the message sent first) forgets it. On
//! disk it's in the same owner-only file as the row, which already holds
//! the message's words, cleared with it at sign-out and another account's
//! sign-in, as the outbox and drafts files are.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// A cancel not yet answered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Pending {
    /// The scheduled message's draft id.
    pub(crate) id: String,
    /// The chat or channel it goes to.
    pub(crate) conversation: String,
    /// When it goes (epoch ms).
    pub(crate) send_at_ms: i64,
    /// The account it was made in (its MRI).
    pub(crate) account: String,
    /// Its row as the list showed it (scheduledJson's), to keep showing
    /// once the message isn't listed any more (sent first).
    #[serde(default)]
    pub(crate) row: Value,
    /// Its unsaved edit, held while the cancel waits: the conversation it
    /// was kept by, and the edit.
    #[serde(default)]
    pub(crate) edit: Option<(String, crate::edit_drafts::EditBack)>,
}

/// What a cancel came to, as its row says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// On its way (waiting out a hold).
    Cancelling,
    /// Refused for good: the message still goes at its time.
    Failed,
    /// Its time came first: it was sent, nothing was deleted.
    SentFirst,
    /// Deleted: its row doesn't show, whatever a list read started before
    /// the DELETE's answer (`mark`, its [`tick`]) still says, and a failed
    /// read can't bring it back from what was shown. It goes once a list
    /// read started after that answer doesn't have it waiting, or still
    /// has it more than [`LAG_MS`] after the answer (`at_ms`): then the
    /// service says it waits, and it shows again ([`forget_cancelled`]).
    Cancelled { mark: u64, at_ms: i64 },
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::Cancelling => "cancelling",
            State::Failed => "failed",
            State::SentFirst => "sent",
            State::Cancelled { .. } => "cancelled",
        }
    }
}

#[derive(Default)]
struct Store {
    path: Option<PathBuf>,
    loaded: bool,
    pending: Vec<Pending>,
    /// Rows whose cancel came to something to say (by draft id), with
    /// the row as it was shown.
    states: HashMap<String, (State, Pending)>,
    /// Cancels whose worker is on its way (by draft id): one each, so a
    /// renewed sign-in's restart or a resume never sends a second.
    running: HashSet<String>,
}

/// List reads and cancels' answers in order ([`tick`]).
static SEQ: AtomicU64 = AtomicU64::new(0);

/// The next mark in the order of list reads started and cancels
/// answered (Qt thread): a read's mark above a cancel's means the read
/// started after that cancel was answered.
pub(crate) fn tick() -> u64 {
    SEQ.fetch_add(1, Ordering::Relaxed) + 1
}

/// A cancel that went, as its row says it from now on: not shown.
pub(crate) fn cancelled_now() -> State {
    State::Cancelled {
        mark: tick(),
        at_ms: teams_cli::clock::now_ms(),
    }
}

/// How long after a DELETE's answer a list read may still have the
/// message waiting (the service's lag) and its row stays out: a read
/// started later than that which still has it shows it again, so a
/// message the DELETE didn't take never goes out unseen.
pub(crate) const LAG_MS: i64 = 60_000;

fn store() -> &'static Mutex<Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    STORE.get_or_init(Default::default)
}

fn lock() -> std::sync::MutexGuard<'static, Store> {
    store().lock().unwrap_or_else(|e| e.into_inner())
}

/// Where this profile's cancels are kept (`None`: memory only). Read once,
/// before any row is shown: each kept cancel's row says "Cancelling…"
/// (and offers no Edit) from the first list on, also while its resumed
/// DELETE waits or the list can't be read.
pub(crate) fn open(path: Option<PathBuf>) {
    let mut s = lock();
    if s.loaded {
        return;
    }
    s.loaded = true;
    let pending: Vec<Pending> = path
        .as_deref()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    for p in &pending {
        s.states
            .entry(p.id.clone())
            .or_insert_with(|| (State::Cancelling, p.clone()));
    }
    s.pending = pending;
    s.path = path;
}

fn save(s: &Store) {
    let Some(path) = &s.path else { return };
    let saved = if s.pending.is_empty() {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        serde_json::to_vec(&s.pending)
            .map_err(std::io::Error::other)
            .and_then(|b| teams_cli::private_fs::write_private(path, &b))
    };
    if let Err(e) = saved {
        tracing::warn!("scheduled cancels not saved: {e}");
    }
}

/// A cancel starts: kept (memory and disk) until it's answered, its row
/// saying "Cancelling…". One per message: a second replaces the first.
pub(crate) fn add(p: Pending) {
    let mut s = lock();
    s.pending.retain(|q| q.id != p.id);
    s.states
        .insert(p.id.clone(), (State::Cancelling, p.clone()));
    s.pending.push(p);
    save(&s);
}

/// A cancel was answered: out of the kept ones; `state` what its row says
/// from now on (`None`: nothing, it's gone).
pub(crate) fn settle(id: &str, state: Option<State>) {
    let mut s = lock();
    let p = s
        .pending
        .iter()
        .position(|q| q.id == id)
        .map(|i| s.pending.remove(i));
    match (
        state,
        p.or_else(|| s.states.get(id).map(|(_, p)| p.clone())),
    ) {
        (Some(st), Some(p)) => {
            s.states.insert(id.to_string(), (st, p));
        }
        _ => {
            s.states.remove(id);
        }
    }
    save(&s);
}

/// A cancel's answer (`state` as for settle): a cancel that failed for
/// good puts its message's unsaved edit back under that message, kept for
/// `session` (the sign-in the cancel was made in); any other answer
/// forgets it. Whether an edit went back.
pub(crate) fn answer(id: &str, state: Option<State>, session: u64) -> bool {
    let edit = {
        let mut s = lock();
        let at = s.pending.iter().position(|q| q.id == id);
        let held = at.and_then(|i| s.pending[i].edit.take());
        if let Some((_, p)) = s.states.get_mut(id) {
            p.edit = None;
        }
        held.map(|e| (e, at.map(|i| s.pending[i].send_at_ms).unwrap_or_default()))
    };
    settle(id, state);
    match (state, edit) {
        (Some(State::Failed), Some(((chat, mut back), send_at_ms))) => {
            back.session = session;
            if back.was_at_ms == 0 {
                back.was_at_ms = send_at_ms;
            }
            let message = format!("{}{id}", crate::edit_drafts::SCHEDULED);
            crate::edit_drafts::keep(&chat, &message, back);
            true
        }
        _ => false,
    }
}

/// What a cancel kept from an earlier run comes to at a start, by the
/// drafts list as read (`page`), judged as an edit judges it (TASK-1165's
/// edit_onto): only a list that proves the message gone settles it, sent
/// if its time has passed, cancelled elsewhere if not. Waiting, or not
/// known (no list, a full page): the cancel goes now (a DELETE on a gone
/// draft does no harm; a cancel never sent does).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AtStart {
    Send,
    SentFirst,
    Cancelled,
}

pub(crate) fn at_start(p: &Pending, page: &Value, now_ms: i64) -> AtStart {
    use teams_cli::api::scheduled::{EditOnto, edit_onto};
    match edit_onto(page, &p.id, p.send_at_ms, now_ms) {
        EditOnto::Gone if now_ms >= p.send_at_ms => AtStart::SentFirst,
        EditOnto::Gone => AtStart::Cancelled,
        EditOnto::Draft(_) | EditOnto::Unknown => AtStart::Send,
    }
}

/// A row's note is read and done with (its row's Dismiss): a cancel that
/// failed, or a message sent first.
pub(crate) fn dismiss(id: &str) -> bool {
    let mut s = lock();
    match s.states.get(id) {
        Some((State::Cancelling | State::Cancelled { .. }, _)) | None => false,
        Some(_) => {
            s.states.remove(id);
            true
        }
    }
}

/// The kept cancels `account` made (to send at a start).
pub(crate) fn pending_of(account: &str) -> Vec<Pending> {
    lock()
        .pending
        .iter()
        .filter(|p| !account.is_empty() && p.account == account)
        .cloned()
        .collect()
}

/// Whether a cancel of `id` is on its way.
pub(crate) fn cancelling(id: &str) -> bool {
    lock().pending.iter().any(|p| p.id == id)
}

/// A worker for `id`'s cancel starts: false (and none should start) if
/// one is already on its way.
pub(crate) fn start_running(id: &str) -> bool {
    lock().running.insert(id.to_string())
}

/// `id`'s worker has ended (answered, or its wait stopped).
pub(crate) fn stop_running(id: &str) {
    lock().running.remove(id);
}

/// Whether a worker for `id`'s cancel is on its way.
pub(crate) fn running(id: &str) -> bool {
    lock().running.contains(id)
}

/// What a cancel whose wait stopped before it went (a new sign-in
/// session) comes to, back on the Qt thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stopped {
    /// No longer kept (a sign-out or another account cleared it).
    Nothing,
    /// The same account signed in again (a renewal): sent again, with
    /// the new sign-in.
    Again,
    /// Another account is signed in: never sent with its sign-in; the
    /// kept cancel goes.
    Forget,
    /// The sign-in's account isn't known yet: left kept, for the new
    /// session's own resume.
    Later,
}

/// [`Stopped`] for a cancel made in `account`: `kept` whether it's still
/// kept, `signed_in` the sign-in's own account (its token's, not a copy
/// that may lag behind an account change).
pub(crate) fn when_stopped(kept: bool, signed_in: Option<&str>, account: &str) -> Stopped {
    match signed_in {
        _ if !kept => Stopped::Nothing,
        None => Stopped::Later,
        Some(me) if same_account(me, account) => Stopped::Again,
        Some(_) => Stopped::Forget,
    }
}

/// Whether the sign-in's account `me` is `account`, a cancel's.
pub(crate) fn same_account(me: &str, account: &str) -> bool {
    !account.is_empty() && me.eq_ignore_ascii_case(account)
}

/// A list read that started at `started` ([`tick`]), at `started_ms`, was
/// answered with `page`: a deleted message's hidden row goes once a read
/// started after its DELETE's answer doesn't have it waiting any more
/// (judged as an edit judges a list). One that still has its draft
/// waiting keeps it out only within [`LAG_MS`] of the answer; later, the
/// service says it still waits, so its row shows again as scheduled (said
/// in the log). In memory only, never on disk; a sign-out or another
/// account clears it too.
pub(crate) fn forget_cancelled(page: &Value, started: u64, started_ms: i64) {
    use teams_cli::api::scheduled::{EditOnto, edit_onto};
    let mut s = lock();
    s.states.retain(|id, (st, p)| match st {
        State::Cancelled { mark, at_ms } if *mark < started => {
            match edit_onto(page, id, p.send_at_ms, started_ms) {
                EditOnto::Draft(_) if started_ms - *at_ms <= LAG_MS => true,
                EditOnto::Draft(_) => {
                    tracing::warn!(
                        draft = %id,
                        after_ms = started_ms - *at_ms,
                        "a cancelled scheduled message is still listed as waiting: shown again"
                    );
                    false
                }
                EditOnto::Gone | EditOnto::Unknown => false,
            }
        }
        _ => true,
    });
}

/// Sign-out, or another account here: every kept cancel goes, in memory
/// and on disk, never sent with another sign-in.
pub(crate) fn clear() {
    let mut s = lock();
    s.pending.clear();
    s.states.clear();
    save(&s);
}

/// Rows as scheduledJson shows them, given what their cancels came to:
/// each listed row gets its `cancel` state ("cancelling", "failed",
/// "sent"); a message sent before its cancel could go, no longer listed,
/// keeps its row (`shown` picks those of the list's chat or channels).
/// `stale`: the last read failed, so the list may be out of date.
pub(crate) fn decorate(rows: &mut Vec<Value>, stale: bool, shown: impl Fn(&str) -> bool) {
    let s = lock();
    // (A deleted message's row never shows again, TASK-1178.)
    rows.retain(|r| {
        !matches!(
            s.states.get(r["id"].as_str().unwrap_or_default()),
            Some((State::Cancelled { .. }, _))
        )
    });
    for r in rows.iter_mut() {
        let id = r["id"].as_str().unwrap_or_default().to_string();
        if let Some(o) = r.as_object_mut() {
            o.remove("cancel");
            o.remove("stale");
            if let Some((st, _)) = s.states.get(&id) {
                o.insert("cancel".into(), st.word().into());
            }
            if stale {
                o.insert("stale".into(), true.into());
            }
        }
    }
    let listed: Vec<String> = rows
        .iter()
        .filter_map(|r| r["id"].as_str().map(str::to_string))
        .collect();
    let mut gone: Vec<_> = s
        .states
        .iter()
        .filter(|(id, (st, p))| {
            *st == State::SentFirst
                && !listed.contains(id)
                && p.row.is_object()
                && shown(&p.conversation)
        })
        .map(|(_, (_, p))| p.row.clone())
        .collect();
    gone.sort_by_key(|r| r["send_at_ms"].as_i64().unwrap_or_default());
    for mut r in gone {
        if let Some(o) = r.as_object_mut() {
            o.insert("cancel".into(), State::SentFirst.word().into());
            o.remove("stale");
        }
        rows.push(r);
    }
}

/// Tests that use the process's one store take this first.
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn reset_for_test(path: Option<PathBuf>) {
    let mut s = lock();
    *s = Store::default();
    drop(s);
    open(path);
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    /// The kept edit of the scheduled message `row`, read as the app finds
    /// it: its conversation by `scheduled_chat`, then `draft`.
    fn kept_edit(row: &str) -> Option<crate::edit_drafts::EditBack> {
        crate::edit_drafts::draft(&crate::edit_drafts::scheduled_chat(row)?, row)
    }

    fn row(id: &str, conversation: &str) -> Value {
        json!({"id": id, "conversation": conversation, "send_at_ms": 5, "message": {"content": "x"}})
    }

    fn pending(id: &str, account: &str) -> Pending {
        Pending {
            id: id.into(),
            conversation: "19:a@thread.v2".into(),
            send_at_ms: 5,
            account: account.into(),
            row: row(id, "19:a@thread.v2"),
            edit: None,
        }
    }

    /// A Delete under a hold of a scheduled message with an unsaved edit
    /// (TASK-1001's): the edit waits with its cancel, out of the kept
    /// edits (a list read meanwhile can't give the deleted words back),
    /// kept over a quit; a cancel that fails for good puts it back word
    /// for word under its message, still listed; one that went forgets it.
    #[test]
    fn an_unsaved_edit_waits_with_its_cancel_and_comes_back_if_it_fails() {
        use crate::edit_drafts::{self, EditBack};
        let _one = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _edits = edit_drafts::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!(
            "ost-cancels-edit-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        let path = dir.join("scheduled-cancels.json");
        reset_for_test(Some(path.clone()));
        let (conv, at) = ("19:edit1178@thread.v2", 4_102_444_800_000_i64);
        let edit = || EditBack {
            html: "<p>at three, not two</p>".into(),
            quote: String::new(),
            media: "[]".into(),
            importance: "urgent".into(),
            extras: r#"{"scheduleAt":4102444800000}"#.into(),
            session: 7,
            was_at_ms: at,
        };
        for (state, id) in [
            (Some(State::Failed), "1798000011781"),
            (None, "1798000011782"),
            // (Sent first, also by the DELETE's 404 after its time.)
            (Some(State::SentFirst), "1798000011783"),
        ] {
            let failed = state == Some(State::Failed);
            let message = format!("{}{id}", edit_drafts::SCHEDULED);
            edit_drafts::keep(conv, &message, edit());
            // Delete: the edit goes with the cancel.
            let mut p = pending(id, "8:orgid:me");
            p.conversation = conv.into();
            p.send_at_ms = at;
            p.edit = edit_drafts::take_scheduled(&message);
            assert!(p.edit.is_some());
            add(p);
            assert_eq!(kept_edit(&message), None, "out while it waits");
            // (The list says it's gone, an emptied draft: the time 0, so
            // no other test's kept edit is taken.)
            let gone = serde_json::json!({"drafts": [{"id": id, "content": ""}]});
            assert!(
                edit_drafts::take_gone_scheduled(&gone, 0)
                    .iter()
                    .all(|(c, _)| c != conv),
                "a list read meanwhile gives nothing back"
            );
            // A quit while it waits: read back with its edit.
            reset_for_test(Some(path.clone()));
            let kept = pending_of("8:orgid:me");
            let held = kept
                .iter()
                .find(|q| q.id == id)
                .and_then(|q| q.edit.clone());
            assert_eq!(
                held.map(|(c, b)| (c, b.html)),
                Some((conv.to_string(), edit().html))
            );
            assert_eq!(answer(id, state, 9), failed);
            if failed {
                let back = kept_edit(&message).expect("its edit is back");
                assert_eq!(edit_drafts::scheduled_chat(&message).as_deref(), Some(conv));
                assert_eq!(
                    EditBack {
                        session: 0,
                        ..back.clone()
                    },
                    EditBack {
                        session: 0,
                        ..edit()
                    },
                    "word for word"
                );
                assert_eq!(
                    back.session, 9,
                    "kept for the sign-in the cancel was made in"
                );
                let mut rows = vec![row(id, conv)];
                decorate(&mut rows, false, |_| true);
                assert_eq!(rows.len(), 1, "the message still listed");
                assert_eq!(rows[0]["cancel"], "failed");
                edit_drafts::drop_scheduled(&message);
            } else {
                assert_eq!(kept_edit(&message), None, "nowhere");
            }
            assert!(!cancelling(id));
        }
        let _ = std::fs::remove_dir_all(&dir);
        reset_for_test(None);
    }

    /// A cancel kept from an earlier run, at a start: only a drafts list
    /// that proves the message gone settles it; no list (a kept 404) or a
    /// full page of other drafts proves nothing, and the cancel goes.
    #[test]
    fn a_kept_cancel_goes_at_a_start_unless_the_list_proves_it_gone() {
        let p = Pending {
            send_at_ms: 1_000_000,
            ..pending("1798000011784", "8:orgid:me")
        };
        let d = |id: &str, content: &str| json!({"id": id, "content": content});
        let full: Vec<_> = (0..200)
            .map(|n| d(&format!("17{n:05}"), "<p>x</p>"))
            .collect();
        let (before, after) = (999_999, 1_000_001);
        for (name, page, now, then) in [
            (
                "no list",
                json!({"drafts": [], "missing": true}),
                after,
                AtStart::Send,
            ),
            (
                "a full page of others",
                json!({"drafts": full}),
                after,
                AtStart::Send,
            ),
            (
                "still listed",
                json!({"drafts": [d(&p.id, "<p>x</p>")]}),
                after,
                AtStart::Send,
            ),
            (
                "a whole list without it, before its time",
                json!({"drafts": []}),
                before,
                AtStart::Send,
            ),
            (
                "a whole list without it, after its time",
                json!({"drafts": []}),
                after,
                AtStart::SentFirst,
            ),
            (
                "emptied after its time",
                json!({"drafts": [d(&p.id, "")]}),
                after,
                AtStart::SentFirst,
            ),
            (
                "emptied before its time",
                json!({"drafts": [d(&p.id, "")]}),
                before,
                AtStart::Cancelled,
            ),
        ] {
            assert_eq!(at_start(&p, &page, now), then, "{name}");
        }
    }

    // One test: the store is the process's own (TASK-1178).
    #[test]
    fn kept_cancels_rows_and_accounts() {
        let _one = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!(
            "ost-cancels-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        let path = dir.join("scheduled-cancels.json");
        reset_for_test(Some(path.clone()));

        // A cancel on its way: kept on disk with its account, its row
        // says so; a second of the same message replaces the first.
        add(pending("1", "8:orgid:me"));
        add(pending("1", "8:orgid:me"));
        add(pending("2", "8:orgid:other"));
        assert!(cancelling("1"));
        assert_eq!(pending_of("8:orgid:me"), vec![pending("1", "8:orgid:me")]);
        assert!(pending_of("").is_empty());
        let saved: Vec<Pending> = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved.len(), 2);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        // A start reads them back (a quit lost nothing).
        reset_for_test(Some(path.clone()));
        assert_eq!(pending_of("8:orgid:me").len(), 1);
        add(pending("1", "8:orgid:me"));

        let mut rows = vec![row("1", "19:a@thread.v2"), row("3", "19:a@thread.v2")];
        decorate(&mut rows, false, |_| true);
        assert_eq!(rows[0]["cancel"], "cancelling");
        assert!(rows[1].get("cancel").is_none());
        assert!(rows[1].get("stale").is_none());
        // A failed read: every row may be out of date.
        decorate(&mut rows, true, |_| true);
        assert_eq!(rows[1]["stale"], true);

        // Couldn't cancel: the row says so, the message still listed; a
        // note is dismissed; a cancel on its way isn't.
        settle("1", Some(State::Failed));
        assert!(!cancelling("1"));
        let mut rows = vec![row("1", "19:a@thread.v2")];
        decorate(&mut rows, false, |_| true);
        assert_eq!(rows[0]["cancel"], "failed");
        assert!(dismiss("1"));
        add(pending("1", "8:orgid:me"));
        assert!(!dismiss("1"));

        // Sent before the cancel could go: no longer listed, its row stays
        // in its own chat, never in another.
        settle("1", Some(State::SentFirst));
        let mut rows = vec![row("3", "19:a@thread.v2")];
        decorate(&mut rows, false, |c| c == "19:a@thread.v2");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["id"], "1");
        assert_eq!(rows[1]["cancel"], "sent");
        let mut other = vec![];
        decorate(&mut other, false, |c| c == "19:b@thread.v2");
        assert!(other.is_empty());

        // Cancelled: nothing more to say.
        add(pending("4", "8:orgid:me"));
        settle("4", None);
        let mut rows = vec![row("4", "19:a@thread.v2")];
        decorate(&mut rows, false, |c| c == "19:b@thread.v2");
        assert!(rows[0].get("cancel").is_none());

        // Sign-out, or another account here: all of it goes, the file too.
        clear();
        assert!(pending_of("8:orgid:other").is_empty());
        assert!(!path.exists());
        let mut rows = vec![];
        decorate(&mut rows, false, |_| true);
        assert!(rows.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
        reset_for_test(None);
    }
    /// A cancel kept over a quit says "Cancelling…" on its row from the
    /// first list after the start, also a list whose read failed, before
    /// its resumed DELETE has gone (TASK-1178).
    #[test]
    fn a_kept_cancel_says_cancelling_from_the_first_list_after_a_start() {
        let _one = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!(
            "ost-cancels-start-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        let path = dir.join("scheduled-cancels.json");
        reset_for_test(Some(path.clone()));
        let id = "1798000011785";
        add(pending(id, "8:orgid:me"));
        // A quit; a start reads the file before any row shows.
        reset_for_test(Some(path.clone()));
        for stale in [false, true] {
            let mut rows = vec![row(id, "19:a@thread.v2")];
            decorate(&mut rows, stale, |_| true);
            assert_eq!(rows.len(), 1, "{rows:?}");
            assert_eq!(rows[0]["cancel"], "cancelling", "stale {stale}: {rows:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
        reset_for_test(None);
    }

    /// A message its cancel deleted doesn't show, also when the list read
    /// after it fails (what was shown is kept then) or a read started
    /// before the DELETE's answer still lists it; it's forgotten once a
    /// read started after that answer doesn't have it waiting, and at a
    /// sign-out. A read started after the answer that still has it waiting
    /// keeps it out within 60 s (the service's lag), and shows it again
    /// after that: a message the DELETE didn't take never goes unseen
    /// (TASK-1178).
    #[test]
    fn a_deleted_message_stays_out_until_a_later_list_has_it_gone() {
        let _one = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test(None);
        let (id, conv) = ("1798000011786", "19:a@thread.v2");
        let shown = |stale: bool| {
            let mut rows = vec![row(id, conv), row("3", conv)];
            decorate(&mut rows, stale, |_| true);
            rows.iter()
                .map(|r| r["id"].as_str().unwrap_or_default().to_string())
                .collect::<Vec<_>>()
        };
        let waiting = json!({"drafts": [{"id": id, "content": "<p>x</p>"}]});
        let gone = json!({"drafts": [{"id": id, "content": ""}]});
        let answered = 1_000_000_i64;
        let deleted = || {
            add(pending(id, "8:orgid:me"));
            settle(
                id,
                Some(State::Cancelled {
                    mark: tick(),
                    at_ms: answered,
                }),
            );
        };
        // (A read started before the answer.)
        let before = tick();
        deleted();
        assert!(!cancelling(id));
        assert_eq!(shown(false), ["3"]);
        assert_eq!(shown(true), ["3"], "a failed read brings it back");
        assert!(!dismiss(id));
        // A read started before the answer: whatever it says, still out.
        forget_cancelled(&waiting, before, answered + 120_000);
        forget_cancelled(&gone, before, answered + 120_000);
        assert_eq!(shown(false), ["3"], "an earlier read forgot it");
        // One started after it that still has it waiting, within 60 s of
        // the answer (the service's lag): still out.
        let after = tick();
        forget_cancelled(&waiting, after, answered + 59_000);
        assert_eq!(shown(false), ["3"], "a read 59 s after the answer");
        // One started after it without it: forgotten.
        forget_cancelled(&json!({"drafts": []}), after, answered + 1_000);
        assert_eq!(shown(false), [id, "3"]);
        // Still waiting more than 60 s after the answer: shown again.
        deleted();
        let after = tick();
        forget_cancelled(&waiting, after, answered + 61_000);
        assert_eq!(shown(false), [id, "3"], "a read 61 s after the answer");
        // A sign-out (or another account) forgets it too.
        deleted();
        assert_eq!(shown(false), ["3"]);
        clear();
        assert_eq!(shown(false), [id, "3"]);
        reset_for_test(None);
    }

    /// A cancel whose wait a new sign-in session stopped (TASK-1178): sent
    /// again only if the sign-in's own account is the cancel's (a renewal),
    /// with one worker at a time; another account's sign-in never sends it
    /// and the kept cancel goes; an account not known yet leaves it kept;
    /// one a sign-out cleared is nothing more.
    #[test]
    fn a_stopped_cancel_goes_again_once_and_only_for_its_own_account() {
        let _one = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test(None);
        let id = "1798000011787";
        add(pending(id, "8:orgid:me"));
        assert!(start_running(id));
        assert!(!start_running(id), "a second worker for the same cancel");
        assert!(running(id));
        stop_running(id);
        assert!(!running(id));
        for (me, then) in [
            (Some("8:orgid:ME"), Stopped::Again),
            (Some("8:orgid:other"), Stopped::Forget),
            (Some(""), Stopped::Forget),
            (None, Stopped::Later),
        ] {
            assert_eq!(
                when_stopped(cancelling(id), me, "8:orgid:me"),
                then,
                "{me:?}"
            );
        }
        assert_eq!(
            when_stopped(true, Some(""), ""),
            Stopped::Forget,
            "no account"
        );
        assert!(start_running(id), "sent again, once");
        stop_running(id);
        clear();
        assert_eq!(
            when_stopped(cancelling(id), Some("8:orgid:me"), "8:orgid:me"),
            Stopped::Nothing
        );
        reset_for_test(None);
    }
}
