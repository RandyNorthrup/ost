// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Pushes delivered again (TASK-1135). Trouter confirms and publishes each
//! push once per delivery, and a push can come twice (a socket dropped
//! after the push was sent but before Trouter's confirmation was taken).
//! What has been announced is remembered here, by account and by what it
//! was (a call's invitation, a chat message), so the same delivery isn't
//! announced twice: no second ring for a call that has ended, no second
//! notification, card, sound or in-call bubble for a message.
//!
//! Asked, and marked, only where the announcement happens (the ring, call
//! waiting's ring, a message going to its bubble and notification): a
//! delivery that returns before that lets its redelivery through. In
//! memory only (nothing is kept across a restart), at most [`MAX_KEYS`]
//! keys and none older than [`MAX_AGE`]; one that has gone lets the event
//! through. Only an exact redelivery is dropped: a new call id, a changed
//! invitation of the same call, a new version of a message all go through.

use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use teams_cli::event_hub::PushedMessage;

/// How many announcements are remembered (the oldest goes first).
pub(crate) const MAX_KEYS: usize = 1000;
/// How long one is remembered: a redelivery comes after a reconnect, well
/// within this.
pub(crate) const MAX_AGE: Duration = Duration::from_secs(30 * 60);

/// What makes the banner of an @mention of you: its message, or its
/// Activity item (a channel's).
#[derive(Debug, Clone, Copy)]
pub(crate) enum MentionBy {
    Message,
    Item,
}

/// The announcements remembered, oldest first.
#[derive(Default)]
pub(crate) struct Delivered {
    order: VecDeque<(Instant, String)>,
    keys: HashMap<String, Instant>,
}

impl Delivered {
    /// Whether `key` is announced for the first time (within [`MAX_AGE`],
    /// among the newest [`MAX_KEYS`]); if so it's remembered from `now`.
    pub(crate) fn first(&mut self, key: &str, now: Instant) -> bool {
        self.prune(now);
        if self.keys.contains_key(key) {
            return false;
        }
        while self.order.len() >= MAX_KEYS {
            if let Some((_, k)) = self.order.pop_front() {
                self.keys.remove(&k);
            }
        }
        self.keys.insert(key.to_string(), now);
        self.order.push_back((now, key.to_string()));
        true
    }

    /// Forgets every invitation of the call `call_id` (whatever account
    /// or body): the slot let it go on an error without the call having
    /// ended at the service (an answer that failed), so its invitation
    /// delivered again rings again. (Not a ring that ran out: that call was
    /// announced in full and missed.)
    pub(crate) fn forget_call(&mut self, call_id: &str) {
        if call_id.is_empty() {
            return;
        }
        let of_call = |k: &str| {
            let mut parts = k.split('\n');
            parts.next() == Some("call") && parts.nth(1) == Some(call_id)
        };
        self.keys.retain(|k, _| !of_call(k));
        self.order.retain(|(_, k)| !of_call(k));
    }

    /// Drops what is older than [`MAX_AGE`].
    fn prune(&mut self, now: Instant) {
        while let Some((at, _)) = self.order.front() {
            if now.saturating_duration_since(*at) < MAX_AGE {
                break;
            }
            if let Some((_, k)) = self.order.pop_front() {
                self.keys.remove(&k);
            }
        }
    }

    /// Whether `key` was announced (within [`MAX_AGE`]), without marking
    /// it. None (no account, no id) never was.
    pub(crate) fn announced(&mut self, key: Option<&str>, now: Instant) -> bool {
        self.prune(now);
        key.is_some_and(|k| self.keys.contains_key(k))
    }

    /// Whether an @mention of you (`message` in `conversation`) gets its
    /// banner from `by`: not when the other one made it already (TASK-1465).
    /// The same one may again (an urgent chat message's repeats); a channel's
    /// item comes here once, as the feed's reads bring it once.
    pub(crate) fn mention_from(
        &mut self,
        by: MentionBy,
        conversation: &str,
        message: &str,
        now: Instant,
    ) -> bool {
        let key = |by: MentionBy| {
            let conversation = conversation.to_ascii_lowercase();
            format!("mention\n{by:?}\n{conversation}\n{message}")
        };
        let other = match by {
            MentionBy::Message => MentionBy::Item,
            MentionBy::Item => MentionBy::Message,
        };
        if self.announced(Some(&key(other)), now) {
            return false;
        }
        self.first(&key(by), now);
        true
    }

    /// Asked with an optional key: none (no account, no id) always goes
    /// through and isn't remembered.
    pub(crate) fn first_of(&mut self, key: Option<&str>, now: Instant) -> bool {
        key.is_none_or(|k| self.first(k, now))
    }
}

/// The process's announcements.
pub(crate) fn seen() -> MutexGuard<'static, Delivered> {
    static SEEN: LazyLock<Mutex<Delivered>> = LazyLock::new(Mutex::default);
    SEEN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The log line for a delivery not announced again (no names, no content).
pub(crate) fn note_again(what: &str) {
    tracing::info!("push delivered again: {what}, not announced twice");
}

/// An invitation's key: the account, the call id and the invitation as
/// delivered (`json`, already decoded), parsed and with its keys sorted, so
/// another wrapping of the same body is the same key, and without
/// debugContent's `ecsEtag` and `potentialCallNotificationSent` (neither
/// names the call; either might differ on a resend). None without an
/// account or a call id.
pub(crate) fn call_key(account: &str, call_id: Option<&str>, json: &str) -> Option<String> {
    let id = call_id.filter(|i| !i.is_empty())?;
    if account.is_empty() {
        return None;
    }
    let mut v: serde_json::Value = serde_json::from_str(json).ok()?;
    strip_resend_fields(&mut v);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    canonical(&v).hash(&mut h);
    Some(format!(
        "call\n{}\n{id}\n{:016x}",
        account.to_ascii_lowercase(),
        h.finish()
    ))
}

/// A pushed message's key: the account, the chat, the message and its
/// version. None without an account or a message id.
pub(crate) fn message_key(account: &str, m: &PushedMessage) -> Option<String> {
    if account.is_empty() || m.message_id.is_empty() {
        return None;
    }
    Some(format!(
        "message\n{}\n{}\n{}\n{}",
        account.to_ascii_lowercase(),
        m.conversation_id,
        m.message_id,
        m.version
    ))
}

/// The pushed messages of one chat push, each with whether it's announced
/// (its bubble and notification): one read back after a message loss
/// (`recovered`, TASK-0707) is history and announces nothing, as before,
/// and isn't remembered; one delivered again isn't announced twice.
pub(crate) fn announce(
    msgs: Vec<PushedMessage>,
    recovered: bool,
    account: &str,
    seen: &mut Delivered,
    now: Instant,
) -> Vec<(PushedMessage, bool)> {
    if recovered {
        return Vec::new();
    }
    msgs.into_iter()
        .map(|m| {
            let fresh = seen.first_of(message_key(account, &m).as_deref(), now);
            if !fresh {
                note_again("message");
            }
            (m, fresh)
        })
        .collect()
}

fn strip_resend_fields(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(map) => {
            if let Some(serde_json::Value::Object(debug)) = map.get_mut("debugContent") {
                debug.remove("ecsEtag");
                debug.remove("potentialCallNotificationSent");
            }
            for x in map.values_mut() {
                strip_resend_fields(x);
            }
        }
        serde_json::Value::Array(list) => list.iter_mut().for_each(strip_resend_fields),
        _ => {}
    }
}

/// `v` as text with every object's keys sorted (whatever order the
/// delivery had them in).
fn canonical(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let inner: Vec<String> = keys
                .into_iter()
                .map(|k| {
                    format!(
                        "{}:{}",
                        serde_json::Value::from(k.as_str()),
                        canonical(&map[k])
                    )
                })
                .collect();
            format!("{{{}}}", inner.join(","))
        }
        serde_json::Value::Array(list) => {
            format!(
                "[{}]",
                list.iter().map(canonical).collect::<Vec<_>>().join(",")
            )
        }
        x => x.to_string(),
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "delivered_tests.rs"]
mod tests;
