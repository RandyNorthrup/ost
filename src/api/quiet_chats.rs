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
//! profile: from pushed messages, and otherwise read once (one request per
//! chat, through the chat service's shared gate) after the list is shown.
//! A warm start reads none again. The unread rule then sees it as Teams'
//! does.

use std::collections::HashMap;
#[cfg(not(test))]
use std::sync::Mutex;

use super::client::TeamsClient;

/// At most this many chats are read per list load (Teams reads none: it
/// was there when they were made; OST asks only for those it hasn't seen).
pub const READS_PER_LOAD: usize = 25;

/// What OST knows about such chats.
#[derive(Default)]
struct Quiet {
    /// The kept state was read from disk for this account.
    loaded_for: Option<String>,
    /// Chat id → its newest message as the chat service lists messages
    /// (`id`, `messagetype`, `content`, `from`, `originalarrivaltime`), or
    /// `null` when its messages list was empty.
    newest: HashMap<String, serde_json::Value>,
    /// Listed without a last message and none known: the conversation row
    /// as listed (its read horizon), to read after the list is shown.
    missing: Vec<(String, serde_json::Value)>,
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
fn with<T>(f: impl FnOnce(&mut Quiet) -> T) -> T {
    QUIET.with(|q| f(q.borrow_mut().get_or_insert_with(Default::default)))
}

#[cfg(test)]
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
    q.missing.clear();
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

fn save(q: &Quiet) {
    let (Some(p), Some(me)) = (path(), q.loaded_for.clone()) else {
        return;
    };
    let kept = Kept {
        me,
        newest: q.newest.clone(),
    };
    match serde_json::to_vec(&kept) {
        Ok(bytes) => {
            if let Err(e) = crate::private_fs::write_private(&p, &bytes) {
                tracing::debug!("quiet chats not kept: {e}");
            }
        }
        Err(e) => tracing::debug!("quiet chats not kept: {e}"),
    }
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

/// Read in the background: a chat, not a meeting's (whose AddMember is
/// the organizer's own, and which come by the hundred), nor a channel.
fn readable(id: &str) -> bool {
    id.starts_with("19:")
        && !id.starts_with("19:meeting_")
        && (id.ends_with("@thread.v2") || id.ends_with("@unq.gbl.spaces"))
}

/// The conversation rows of a list read, as the unread rule should see
/// them: a row listed without a last message gets the newest one OST
/// knows. Rows still without one that are worth reading are kept for
/// [`read_missing`]; kept messages of chats that now list one are
/// dropped.
pub fn fill(convs: &mut [serde_json::Value], me: &str) {
    with(|q| {
        load(q, me);
        let mut changed = false;
        let mut missing = Vec::new();
        let mut listed = std::collections::HashSet::new();
        for c in convs.iter_mut() {
            let Some(id) = c.get("id").and_then(|i| i.as_str()).map(str::to_string) else {
                continue;
            };
            listed.insert(id.clone());
            if !listed_quiet(c) {
                changed |= q.newest.remove(&id).is_some();
                continue;
            }
            match q.newest.get(&id) {
                Some(m) if m.is_object() => c["lastMessage"] = m.clone(),
                Some(_) => {}
                None if readable(&id) => missing.push((id, c.clone())),
                None => {}
            }
        }
        // (A read of the latest conversations only leaves the older ones
        // still waiting.)
        q.missing.retain(|(id, _)| !listed.contains(id));
        q.missing.extend(missing);
        if changed {
            save(q);
        }
    })
}

/// The newest message of a chat pushed to OST (a `NewMessage` event's
/// resource): kept for a chat OST knows as quiet or hasn't listed yet, so
/// the AddMember of a chat made for you counts as Teams counts it.
pub fn note_pushed(chat_id: &str, resource: &serde_json::Value, me: &str) {
    if !readable(chat_id) {
        return;
    }
    let Some(m) = message(resource) else {
        return;
    };
    with(|q| {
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
        if newer {
            q.newest.insert(chat_id.to_string(), m);
            q.missing.retain(|(id, _)| id != chat_id);
            save(q);
        }
    })
}

/// A chat as CSA's sync gives it: kept when it says the chat is empty yet
/// names a last message (a delta after the chat was made can).
pub fn note_synced(chat: &serde_json::Value, me: &str) {
    let empty = chat.get("isEmptyConversation").is_some_and(|e| {
        e.as_bool() == Some(true) || e.as_str().is_some_and(|s| s.eq_ignore_ascii_case("true"))
    });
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
    note_pushed(id, &m, me);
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

/// The chats [`fill`] found without a last message that
/// [`read_missing`] will read next.
pub fn missing_ids() -> Vec<String> {
    with(|q| {
        q.missing
            .iter()
            .take(READS_PER_LOAD)
            .map(|(id, _)| id.clone())
            .collect()
    })
}

/// The newest message of a chat listed without one (its id and client
/// message id), for a read horizon written up to it (Mark as read, Mark
/// all as read, Mark as unread): the kept one, else read now and kept.
pub async fn newest_of(client: &TeamsClient, chat_id: &str) -> Option<(String, String)> {
    let me = client.self_mri().unwrap_or_default();
    let kept = with(|q| {
        load(q, &me);
        q.newest.get(chat_id).cloned()
    });
    let m = match kept {
        Some(m) => m,
        None => {
            let m = read_newest(client, chat_id).await.ok()?;
            with(|q| {
                q.newest.insert(chat_id.to_string(), m.clone());
                save(q);
            });
            m
        }
    };
    let id = m.get("id").and_then(|i| i.as_str())?.to_string();
    let client_id = m
        .get("clientmessageid")
        .and_then(|i| i.as_str())
        .filter(|c| !c.is_empty())
        .unwrap_or(&id)
        .to_string();
    Some((id, client_id))
}

/// A chat's newest message from its messages list (`null` when empty).
async fn read_newest(client: &TeamsClient, chat_id: &str) -> anyhow::Result<serde_json::Value> {
    let url = format!(
        "{}/v1/users/ME/conversations/{}/messages?view=msnp24Equivalent|supportsMessageProperties&pageSize=1&startTime=1",
        client.chat_service_url(),
        super::path_segment(chat_id)
    );
    let v: serde_json::Value = client.chat_get(&url).await?.json().await?;
    Ok(v.get("messages")
        .and_then(|m| m.as_array())
        .and_then(|m| m.first())
        .and_then(message)
        .unwrap_or(serde_json::Value::Null))
}

/// Read the newest message of the chats [`fill`] found without one (at
/// most [`READS_PER_LOAD`], one request each through the chat service's
/// gate), keep them, and return the ids that are unread by Teams' rule
/// with it.
pub async fn read_missing(client: &TeamsClient, me: &str) -> Vec<String> {
    let wanted: Vec<(String, serde_json::Value)> = with(|q| {
        let mut w = std::mem::take(&mut q.missing);
        w.truncate(READS_PER_LOAD);
        w
    });
    let mut unread = Vec::new();
    if wanted.is_empty() {
        return unread;
    }
    let mut got = Vec::new();
    for (id, conv) in wanted {
        let newest = match read_newest(client, &id).await {
            Ok(m) => m,
            // (Asked again on a later load.)
            Err(e) => {
                tracing::debug!("quiet chat {id}: {e:#}");
                // (The gate is shut: the rest wait for a later load.)
                if super::client::throttle_wait(&e, std::time::Duration::ZERO).is_some() {
                    break;
                }
                continue;
            }
        };
        if newest.is_object() {
            let mut c = conv.clone();
            c["lastMessage"] = newest.clone();
            if super::messages::is_unread(&c, me) {
                unread.push(id.clone());
            }
        }
        got.push((id, newest));
    }
    tracing::info!(read = got.len(), unread = unread.len(), "quiet chats read");
    with(|q| {
        for (id, m) in got {
            q.newest.entry(id).or_insert(m);
        }
        save(q);
    });
    unread
}

#[cfg(test)]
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
        fill(&mut rows, me);
        assert!(crate::api::messages::is_unread(&rows[0], me));
        assert!(!crate::api::messages::is_unread(&rows[1], me));
        // Not known yet: read after the list, a meeting's never.
        let missing: Vec<String> = with(|q| q.missing.iter().map(|(i, _)| i.clone()).collect());
        assert_eq!(missing, vec!["19:c@thread.v2".to_string()]);
        // Kept on disk for the next start, for this account only.
        reset();
        let mut again = vec![conv("19:a@thread.v2", json!({}), "")];
        fill(&mut again, me);
        assert!(crate::api::messages::is_unread(&again[0], me));
        reset();
        let mut other = vec![conv("19:a@thread.v2", json!({}), "")];
        fill(&mut other, "8:orgid:someone-else");
        assert!(!crate::api::messages::is_unread(
            &other[0],
            "8:orgid:someone-else"
        ));
        // Read up to it: read.
        reset();
        let mut read = vec![conv("19:a@thread.v2", json!({}), "100;1;0")];
        fill(&mut read, me);
        assert!(!crate::api::messages::is_unread(&read[0], me));
        // Once the service lists a message, the kept one goes.
        let mut listed = vec![conv(
            "19:a@thread.v2",
            add_member("300", "8:orgid:other"),
            "",
        )];
        fill(&mut listed, me);
        assert!(with(|q| !q.newest.contains_key("19:a@thread.v2")));
        forget();
        DIR.with(|d| *d.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
