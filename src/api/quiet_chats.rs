// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Chats the chat service lists without a last message (TASK-0707).
//!
//! A group chat someone makes for you and nobody writes in yet holds only
//! its `ThreadActivity/AddMember`. The chat service's conversation list,
//! the conversation itself and CSA's sync all leave that message out
//! (`isemptyconversation` "True", no `lastMessage`), so Teams' unread
//! rule, which counts a chat with no last message as read, would call it
//! read. Teams desktop still shows it unread: it holds the AddMember, which
//! reached it as the chat was made, live or when it next synced (Teams
//! 26334 on testpc2, 2026-12-12). Only the chat's own messages list gives
//! it to a client that wasn't there.
//!
//! OST keeps the newest message of each such chat here, on disk with the
//! profile, learned the way Teams learns it: from pushed messages, and
//! from the CSA sync's delta after the kept token (chat_sync). It never
//! reads a chat's messages for it: a chat Teams never learned this way
//! stays without a last message, read, and Teams hides it (its
//! enableHidingUnknownEmptyChats); reading it would light up chats Teams
//! keeps hidden (OST Test 2, 2026-12-13). The unread rule then sees these
//! chats as Teams' does.

use std::collections::HashMap;
#[cfg(not(test))]
use std::sync::Mutex;

use super::client::TeamsClient;

/// What OST knows about such chats.
#[derive(Default)]
struct Quiet {
    /// The kept state was read from disk for this account.
    loaded_for: Option<String>,
    /// Chat id → its newest message as the chat service lists messages
    /// (`id`, `messagetype`, `content`, `from`, `originalarrivaltime`).
    newest: HashMap<String, serde_json::Value>,
}

#[cfg(not(test))]
static QUIET: Mutex<Option<Quiet>> = Mutex::new(None);

#[cfg(not(test))]
fn with<T>(f: impl FnOnce(&mut Quiet) -> T) -> T {
    f(QUIET
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default))
}

#[cfg(not(test))]
fn reset() {
    *QUIET.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

// (Each test thread keeps its own, so tests reading other accounts' lists
// in parallel don't swap this one's account under it.)
#[cfg(test)]
thread_local! {
    static QUIET: std::cell::RefCell<Option<Quiet>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn with<T>(f: impl FnOnce(&mut Quiet) -> T) -> T {
    QUIET.with(|q| f(q.borrow_mut().get_or_insert_with(Default::default)))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn reset() {
    QUIET.with(|q| *q.borrow_mut() = None);
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Kept {
    me: String,
    newest: HashMap<String, serde_json::Value>,
}

#[cfg(test)]
thread_local! {
    /// Tests keep the state in a folder of their own, never the profile's.
    pub(crate) static DIR: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

fn path() -> Option<std::path::PathBuf> {
    #[cfg(test)]
    let dir = DIR.with(|d| d.borrow().clone());
    #[cfg(not(test))]
    let dir = crate::config::Config::config_dir().ok();
    dir.map(|d| d.join("quiet-chats.json"))
}

/// Read the kept state once per account.
fn load(q: &mut Quiet, me: &str) {
    let me = me.to_ascii_lowercase();
    if q.loaded_for.as_deref() == Some(me.as_str()) {
        return;
    }
    q.loaded_for = Some(me.clone());
    q.newest.clear();
    let Some(kept) = path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Kept>(&b).ok())
    else {
        return;
    };
    if !kept.me.is_empty() && kept.me == me {
        q.newest = kept.newest;
    }
}

/// The kept state's file, bytes and place in order, taken under the lock;
/// written by [`write`] after it is let go.
type Snapshot = Option<(std::path::PathBuf, Vec<u8>, u64)>;

fn snapshot(q: &Quiet) -> Snapshot {
    let (p, me) = (path()?, q.loaded_for.clone()?);
    let kept = Kept {
        me,
        newest: q.newest.clone(),
    };
    let bytes = serde_json::to_vec(&kept).ok()?;
    Some((p, bytes, crate::private_fs::next_snapshot()))
}

/// Write a [`snapshot`], only while the sign-in `session` that learned it
/// still holds (a sign-out in between clears the file; nothing writes it
/// back), and only if no newer snapshot of the file was written meanwhile.
/// Never called with the state's lock held: a sign-out holds the session
/// while it clears the state, so the locks go session, then state.
fn write(snap: Snapshot, session: u64) {
    let Some((p, bytes, order)) = snap else {
        return;
    };
    crate::auth::save_in_session(session, || {
        crate::private_fs::write_private_in_order(&p, &bytes, order, "quiet chats")
    });
}

/// Remove the kept state (signing out).
pub fn forget() {
    reset();
    if let Some(p) = path() {
        let _ = std::fs::remove_file(p);
    }
}

/// Whether a conversation row is listed without a last message.
fn listed_quiet(conv: &serde_json::Value) -> bool {
    !conv
        .get("lastMessage")
        .and_then(|l| l.as_object())
        .is_some_and(|o| {
            o.get("id")
                .and_then(|i| i.as_str())
                .is_some_and(|i| !i.is_empty())
        })
}

/// A chat whose pushed control messages are kept: not a meeting's (they
/// come by the hundred), nor a channel.
fn readable(id: &str) -> bool {
    id.starts_with("19:")
        && !id.starts_with("19:meeting_")
        && (id.ends_with("@thread.v2") || id.ends_with("@unq.gbl.spaces"))
}

/// The conversation rows of a list read, as the unread rule should see
/// them: a row listed without a last message gets the newest one OST
/// keeps; kept messages of chats that now list one are dropped.
pub fn fill(convs: &mut [serde_json::Value], me: &str, session: u64) {
    // (Not for a sign-in that has ended: its read's rows are dropped.)
    let Some(snap) = with_in_session(session, |q| {
        load(q, me);
        let mut changed = false;
        for c in convs.iter_mut() {
            let Some(id) = c.get("id").and_then(|i| i.as_str()).map(str::to_string) else {
                continue;
            };
            if !listed_quiet(c) {
                changed |= q.newest.remove(&id).is_some();
                continue;
            }
            if let Some(m) = q.newest.get(&id).filter(|m| m.is_object()) {
                c["lastMessage"] = m.clone();
            }
        }
        changed.then(|| snapshot(q)).flatten()
    }) else {
        return;
    };
    write(snap, session);
}

/// [`with`] for what the work of sign-in `session` brought: only while
/// that sign-in holds, holding it (a sign-out clears the state under it).
/// None once it has ended: nothing of it is kept, not even in memory,
/// where the unread rule would read it.
fn with_in_session<T>(session: u64, f: impl FnOnce(&mut Quiet) -> T) -> Option<T> {
    let mut out = None;
    crate::auth::save_in_session(session, || out = Some(with(f)));
    out
}

/// The newest message of a chat pushed to OST (a `NewMessage` event's
/// resource): kept for a chat OST knows as quiet or hasn't listed yet, so
/// the AddMember of a chat made for you counts as Teams counts it.
pub fn note_pushed(chat_id: &str, resource: &serde_json::Value, me: &str) {
    note(chat_id, resource, me, crate::auth::session())
}

/// [`note_pushed`] for a push of sign-in `session` (the session it was
/// published in, or the one a message loss's read-back began in): kept
/// only while that sign-in holds.
pub fn note_pushed_in(chat_id: &str, resource: &serde_json::Value, me: &str, session: u64) {
    note(chat_id, resource, me, session)
}

/// [`note_pushed`] for what a request begun in sign-in `session` brought.
fn note(chat_id: &str, resource: &serde_json::Value, me: &str, session: u64) {
    if !readable(chat_id) {
        return;
    }
    let Some(m) = message(resource) else {
        return;
    };
    let Some(snap) = with_in_session(session, |q| {
        load(q, me);
        let newer = match q
            .newest
            .get(chat_id)
            .and_then(|o| o.get("id"))
            .and_then(|i| i.as_str())
        {
            Some(old) => old.parse::<u64>().unwrap_or(0) < id_of(&m),
            None => true,
        };
        if !newer {
            return None;
        }
        q.newest.insert(chat_id.to_string(), m);
        snapshot(q)
    }) else {
        return;
    };
    write(snap, session);
}

/// A chat as CSA's sync gives it: kept when it says the chat is empty yet
/// names a last message (a delta after the chat was made can).
/// (`session`: the sign-in the sync was asked in.)
pub fn note_synced(chat: &serde_json::Value, me: &str, session: u64) {
    let empty = chat.get("isEmptyConversation").is_some_and(|e| {
        e.as_bool() == Some(true) || e.as_str().is_some_and(|s| s.eq_ignore_ascii_case("true"))
    });
    // (The fields this rule reads, never the message itself, for checking
    // a sync's chats against Teams': RUST_LOG=teams_cli::api::quiet_chats=debug.)
    tracing::debug!(
        chat = chat.get("id").and_then(|i| i.as_str()).unwrap_or_default(),
        empty_field = ?chat.get("isEmptyConversation"),
        last_keys = ?chat
            .get("lastMessage")
            .and_then(|l| l.as_object())
            .map(|o| o.keys().cloned().collect::<Vec<_>>()),
        last_type = ?chat.pointer("/lastMessage/messageType"),
        last_id = ?chat.pointer("/lastMessage/id"),
        "synced chat"
    );
    let (Some(id), Some(last)) = (
        chat.get("id").and_then(|i| i.as_str()),
        chat.get("lastMessage"),
    ) else {
        return;
    };
    if !empty {
        return;
    }
    let pick = |k: &str| last.get(k).cloned().unwrap_or_default();
    let m = serde_json::json!({
        "id": pick("id"),
        "messagetype": pick("messageType"),
        "content": pick("content"),
        "from": pick("from"),
        "originalarrivaltime": pick("originalArrivalTime"),
    });
    note(id, &m, me, session);
}

fn id_of(m: &serde_json::Value) -> u64 {
    m.get("id")
        .and_then(|i| i.as_str())
        .and_then(|i| i.parse().ok())
        .unwrap_or(0)
}

/// The fields the unread rule reads, from a listed or pushed message.
fn message(m: &serde_json::Value) -> Option<serde_json::Value> {
    let id = m
        .get("id")
        .and_then(|i| i.as_str())
        .filter(|i| !i.is_empty())?;
    let pick = |k: &str| m.get(k).cloned().unwrap_or_default();
    Some(serde_json::json!({
        "id": id,
        "clientmessageid": pick("clientmessageid"),
        "messagetype": pick("messagetype"),
        "content": pick("content"),
        "from": pick("from"),
        "originalarrivaltime": pick("originalarrivaltime"),
    }))
}

/// The newest message of a chat listed without one that OST keeps (its id
/// and client message id), for a read horizon written up to it (Mark as
/// read, Mark all as read, Mark as unread).
pub fn newest_of(client: &TeamsClient, chat_id: &str) -> Option<(String, String)> {
    let me = client.self_mri().unwrap_or_default();
    let m = with(|q| {
        load(q, &me);
        q.newest.get(chat_id).cloned()
    })?;
    let id = m.get("id").and_then(|i| i.as_str())?.to_string();
    let client_id = m
        .get("clientmessageid")
        .and_then(|i| i.as_str())
        .filter(|c| !c.is_empty())
        .unwrap_or(&id)
        .to_string();
    Some((id, client_id))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    fn conv(id: &str, last: serde_json::Value, horizon: &str) -> serde_json::Value {
        json!({ "id": id, "lastMessage": last,
            "properties": { "consumptionhorizon": horizon, "isemptyconversation": "True" } })
    }

    fn add_member(id: &str, initiator: &str) -> serde_json::Value {
        json!({ "id": id, "messagetype": "ThreadActivity/AddMember",
            "content": format!("<addmember><initiator>{initiator}</initiator></addmember>"),
            "from": "19:x@thread.v2", "originalarrivaltime": "2026-12-12T07:35:58.665Z" })
    }

    fn fresh_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ost-quiet-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
        forget();
        dir
    }

    // TASK-0707: a chat made for you and listed without its AddMember is
    // unread once OST knows the AddMember, as Teams desktop shows it; one
    // you made yourself stays read; a chat that lists a message keeps it.
    #[test]
    fn a_quiet_chat_reads_as_its_kept_newest_message() {
        let dir = fresh_dir();
        let me = "8:orgid:me";
        note_pushed("19:a@thread.v2", &add_member("100", "8:orgid:other"), me);
        note_pushed("19:b@thread.v2", &add_member("200", me), me);
        let mut rows = vec![
            conv("19:a@thread.v2", json!({}), ""),
            conv("19:b@thread.v2", json!({}), ""),
            conv("19:c@thread.v2", json!({}), ""),
            conv("19:meeting_x@thread.v2", json!({}), ""),
        ];
        fill(&mut rows, me, crate::auth::session());
        assert!(crate::api::messages::is_unread(&rows[0], me));
        assert!(!crate::api::messages::is_unread(&rows[1], me));
        // One OST was never told about stays read (Teams hides it).
        assert!(!crate::api::messages::is_unread(&rows[2], me));
        // Kept on disk for the next start, for this account only.
        reset();
        let mut again = vec![conv("19:a@thread.v2", json!({}), "")];
        fill(&mut again, me, crate::auth::session());
        assert!(crate::api::messages::is_unread(&again[0], me));
        reset();
        let mut other = vec![conv("19:a@thread.v2", json!({}), "")];
        fill(&mut other, "8:orgid:someone-else", crate::auth::session());
        assert!(!crate::api::messages::is_unread(
            &other[0],
            "8:orgid:someone-else"
        ));
        // Read up to it: read.
        reset();
        let mut read = vec![conv("19:a@thread.v2", json!({}), "100;1;0")];
        fill(&mut read, me, crate::auth::session());
        assert!(!crate::api::messages::is_unread(&read[0], me));
        // Once the service lists a message, the kept one goes.
        let mut listed = vec![conv(
            "19:a@thread.v2",
            add_member("300", "8:orgid:other"),
            "",
        )];
        fill(&mut listed, me, crate::auth::session());
        assert!(with(|q| !q.newest.contains_key("19:a@thread.v2")));
        forget();
        DIR.with(|d| *d.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(dir);
    }

    // TASK-0707 (Codex on #486): what a request begun before a sign-out
    // brings is not written back after it cleared the file.
    #[test]
    fn nothing_is_kept_for_a_sign_in_that_ended() {
        let dir = fresh_dir();
        let me = "8:orgid:me";
        let gone = crate::auth::session().wrapping_sub(1);
        note(
            "19:late@thread.v2",
            &add_member("100", "8:orgid:other"),
            me,
            gone,
        );
        assert!(!dir.join("quiet-chats.json").exists());
        // Nor what a message loss's resync read back for it (Codex on
        // #486).
        note_pushed_in(
            "19:late@thread.v2",
            &add_member("100", "8:orgid:other"),
            me,
            gone,
        );
        assert!(!dir.join("quiet-chats.json").exists());
        note(
            "19:late@thread.v2",
            &add_member("101", "8:orgid:other"),
            me,
            crate::auth::session(),
        );
        assert!(dir.join("quiet-chats.json").exists());
        forget();
        DIR.with(|d| *d.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
