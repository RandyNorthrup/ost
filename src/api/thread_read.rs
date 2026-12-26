// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat thread's read (`GET /v1/threads/{id}?view=msnp24Equivalent`)
//! shared by everyone who asks for it while it's on its way (TASK-0881).
//!
//! A chat's open asked for the same thread three times within 30 ms (its
//! pins, its members, and another reader of the thread). Each reader
//! (members, pins, layout, meeting, live call, Activity's thread facts)
//! now asks through [`thread_view`]. A read asked for while another read
//! of the thread is on its way gets that read's answer, or its error with
//! its HTTP status. A read asked for after the last one finished sends a
//! new request: nothing is kept.

use super::client::{HttpError, TeamsClient};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// A read's answer as the readers waiting on it get it.
#[derive(Clone)]
enum Answer {
    Thread(Arc<serde_json::Value>),
    /// The error's text, and the service's answer when it gave one
    /// (status, URL, body, the wait it asked for).
    Failed {
        text: String,
        http: Option<(u16, String, String, Option<std::time::Duration>)>,
    },
}

impl Answer {
    fn of(read: &Result<Arc<serde_json::Value>>) -> Self {
        match read {
            Ok(v) => Answer::Thread(v.clone()),
            Err(e) => Answer::Failed {
                text: format!("{e:#}"),
                http: e
                    .chain()
                    .find_map(|c| c.downcast_ref::<HttpError>())
                    .map(|h| (h.status, h.url.clone(), h.body.clone(), h.retry_after)),
            },
        }
    }

    /// The answer as a result: an error the service gave stays an
    /// [`HttpError`] (`is_throttled`, `throttle_wait` and the status checks
    /// read it), anything else keeps its text.
    fn into_result(self) -> Result<Arc<serde_json::Value>> {
        match self {
            Answer::Thread(v) => Ok(v),
            Answer::Failed {
                http: Some((status, url, body, retry_after)),
                ..
            } => Err(anyhow::Error::new(HttpError {
                status,
                url,
                body,
                retry_after,
            })),
            Answer::Failed { text, http: None } => Err(anyhow::anyhow!(text)),
        }
    }
}

/// One thread's reads: how many have finished, and the last one's answer
/// (its lock held while a read is on its way, so the readers asking
/// meanwhile wait for it).
#[derive(Default)]
struct Slot {
    finished: AtomicU64,
    last: tokio::sync::Mutex<Option<Answer>>,
}

static SLOTS: Mutex<Option<HashMap<String, Arc<Slot>>>> = Mutex::new(None);

/// A reader's hold on its thread's slot. Let go (also when the read is
/// cancelled), under SLOTS' lock, it takes the slot away when no other
/// reader holds it: nothing is kept (Codex on #741: two readers finishing
/// at once on different threads each saw the other's hold and left it).
struct Hold {
    key: String,
    slot: Option<Arc<Slot>>,
}

impl Hold {
    fn take(key: String) -> Self {
        let slot = SLOTS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_or_insert_with(Default::default)
            .entry(key.clone())
            .or_default()
            .clone();
        Hold {
            key,
            slot: Some(slot),
        }
    }

    fn slot(&self) -> &Slot {
        self.slot.as_deref().expect("held until dropped")
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let mut slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
        let Some(ours) = self.slot.take() else {
            return;
        };
        let ptr = Arc::as_ptr(&ours);
        drop(ours);
        // (Ours, not a later one read_afresh made, and nobody else's.)
        if let Some(map) = slots.as_mut()
            && map
                .get(&self.key)
                .is_some_and(|s| std::ptr::eq(Arc::as_ptr(s), ptr) && Arc::strong_count(s) == 1)
        {
            map.remove(&self.key);
        }
    }
}

fn thread_url(client: &TeamsClient, thread: &str) -> String {
    format!(
        "{}/v1/threads/{}?view=msnp24Equivalent",
        client.chat_service_url(),
        super::path_segment(thread)
    )
}

/// Whose read of which thread: the account and the URL (and, in tests,
/// the test server, so tests reading the same thread id at once don't
/// share an answer).
fn key(client: &TeamsClient, url: &str) -> String {
    let k = format!("{} {url}", client.self_mri().unwrap_or_default());
    #[cfg(any(test, feature = "test-support"))]
    if let Some((addr, id)) = crate::auth::token_hosts::test_route::id() {
        return format!("{k}@{addr}#{id}");
    }
    k
}

/// The thread `thread` as the chat service has it, read once for everyone
/// asking while a read is on its way.
pub async fn thread_view(client: &TeamsClient, thread: &str) -> Result<Arc<serde_json::Value>> {
    shared(client, &thread_url(client, thread), Kind::Thread, thread).await
}

fn conversation_url(client: &TeamsClient, conversation: &str) -> String {
    format!(
        "{}/v1/users/ME/conversations/{}?view=msnp24Equivalent",
        client.chat_service_url(),
        super::path_segment(conversation)
    )
}

/// Your conversation `conversation` as the chat service has it (its
/// properties: your read position, its suggested replies), read once for
/// everyone asking while a read is on its way, as a thread is (TASK-0916:
/// a chat's open asked for it twice at once, for its facts and read
/// position and for its suggested replies).
pub async fn conversation_view(
    client: &TeamsClient,
    conversation: &str,
) -> Result<Arc<serde_json::Value>> {
    shared(
        client,
        &conversation_url(client, conversation),
        Kind::Conversation,
        conversation,
    )
    .await
}

/// What a shared read reads.
#[derive(Clone, Copy)]
enum Kind {
    Thread,
    Conversation,
}

/// `url`'s answer, read once for everyone asking while a read of it is on
/// its way.
async fn shared(
    client: &TeamsClient,
    url: &str,
    kind: Kind,
    id: &str,
) -> Result<Arc<serde_json::Value>> {
    let hold = Hold::take(key(client, url));
    let slot = hold.slot();
    let asked = slot.finished.load(Ordering::SeqCst);
    // (The last reader out takes the slot away as its hold goes: nothing
    // is kept.)
    let mut last = slot.last.lock().await;
    match last.as_ref() {
        // (A read that finished after this one was asked for: it was
        // on its way.)
        Some(answer) if slot.finished.load(Ordering::SeqCst) > asked => {
            match kind {
                Kind::Thread => tracing::debug!(thread = id, "thread read shared"),
                Kind::Conversation => {
                    tracing::debug!(conversation = id, "conversation read shared")
                }
            }
            answer.clone().into_result()
        }
        _ => {
            // (With "… read shared", what a run's log needs to tell a
            // reader that shared a read from one that sent its own.)
            match kind {
                Kind::Thread => tracing::debug!(thread = id, asked, "thread read sent"),
                Kind::Conversation => {
                    tracing::debug!(conversation = id, asked, "conversation read sent")
                }
            }
            let read = async {
                let v: serde_json::Value =
                    client
                        .chat_get(url)
                        .await?
                        .json()
                        .await
                        .context(match kind {
                            Kind::Thread => "Thread reply",
                            Kind::Conversation => "Conversation reply",
                        })?;
                Ok(Arc::new(v))
            }
            .await;
            *last = Some(Answer::of(&read));
            slot.finished.fetch_add(1, Ordering::SeqCst);
            read
        }
    }
}

/// `client` is sending a request other than a read of `url`, or its answer
/// came: if it changes a thread (`…/v1/threads/{id}…`: its properties, its
/// tabs, its members, its pins), the next read of that thread sends a
/// request of its own, not one on its way since before the change (Codex
/// on #741: a tab removed, then the tabs read again, took a pre-removal
/// read). Both times, so a read begun while the write is on its way isn't
/// shared after it either.
pub fn wrote(client: &TeamsClient, method: &reqwest::Method, url: &str) {
    if method == reqwest::Method::GET {
        return;
    }
    // (A conversation changed too: its properties, your read position, a
    // message in it; TASK-0916.)
    if let Some(rest) = url.split("/v1/users/ME/conversations/").nth(1) {
        let seg = rest.split(['/', '?']).next().unwrap_or_default();
        if !seg.is_empty() {
            let conversation = crate::text::percent_decode(seg);
            let key = key(client, &conversation_url(client, &conversation));
            if let Some(map) = SLOTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                map.remove(&key);
            }
        }
    }
    let Some(rest) = url.split("/v1/threads/").nth(1) else {
        return;
    };
    let seg = rest.split(['/', '?']).next().unwrap_or_default();
    if !seg.is_empty() {
        read_afresh(client, &crate::text::percent_decode(seg));
    }
}

/// Every account's next read of `thread` sends a request of its own, even
/// while one is on its way: its roster changed (a pushed AddMember or
/// DeleteMember, a thread update), and a read asked before that isn't
/// shared after it (Codex on #980).
pub fn read_afresh_everywhere(thread: &str) {
    let part = format!("/v1/threads/{}?", super::path_segment(thread));
    if let Some(map) = SLOTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        map.retain(|k, _| !k.contains(&part));
    }
}

/// The next read of `thread` sends a request of its own, even while one is
/// on its way (a read before a write: a pin's list).
pub fn read_afresh(client: &TeamsClient, thread: &str) {
    let key = key(client, &thread_url(client, thread));
    if let Some(map) = SLOTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        map.remove(&key);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use crate::test_support::{MockServer, Reply};
    use serde_json::json;

    const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";

    fn url_of(thread: &str) -> String {
        format!(
            "{CHAT_SVC}/v1/threads/{}?",
            crate::api::path_segment(thread)
        )
    }

    /// A thread answered after `ms`, with members, a pin and a layout.
    fn slow_thread(server: &MockServer, thread: &str, ms: u64) {
        server.on("GET", &url_of(thread), move |_| {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            Reply::json(
                200,
                json!({
                    "members": [{"id": "8:orgid:aaaa"}, {"id": "8:orgid:bbbb"}],
                    "properties": {
                        "pinnedItems": "[{\"itemId\":\"501\",\"itemType\":\"Message\"}]",
                        "chatModalityType": "threads"
                    }
                }),
            )
        });
    }

    #[tokio::test]
    async fn readers_asking_at_once_share_one_read() {
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:shared-read-net0881@thread.v2";
        slow_thread(&server, thread, 300);
        let (members, pins, layout) = tokio::join!(
            crate::api::thread_member_ids(&client, thread),
            crate::api::msgactions::pinned_ids(&client, thread),
            crate::api::messages::thread_modality(&client, thread),
        );
        assert_eq!(members.unwrap(), ["8:orgid:aaaa", "8:orgid:bbbb"]);
        assert_eq!(pins.unwrap(), ["501"]);
        assert_eq!(layout.unwrap().as_deref(), Some("threads"));
        assert_eq!(server.requests_to(&url_of(thread)).len(), 1);
        // Asked after it finished: a read of its own (nothing kept).
        crate::api::msgactions::pinned_ids(&client, thread)
            .await
            .unwrap();
        assert_eq!(server.requests_to(&url_of(thread)).len(), 2);
        // (Nothing left behind for the thread.)
        assert!(
            SLOTS
                .lock()
                .unwrap()
                .as_ref()
                .is_none_or(|m| !m.keys().any(|k| k.contains("shared-read-net0881")))
        );
    }

    #[tokio::test]
    async fn readers_asking_at_once_share_its_error_and_status() {
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:shared-error-net0881@thread.v2";
        server.on("GET", &url_of(thread), |_| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            Reply::json(429, json!({})).header("Retry-After", "0.05")
        });
        let (a, b) = tokio::join!(thread_view(&client, thread), thread_view(&client, thread));
        for e in [a.unwrap_err(), b.unwrap_err()] {
            assert!(crate::api::client::is_throttled(&e), "{e:#}");
            let h = e
                .chain()
                .find_map(|c| c.downcast_ref::<HttpError>())
                .unwrap();
            assert_eq!(h.retry_after, Some(std::time::Duration::from_millis(50)));
        }
        assert_eq!(server.requests_to(&url_of(thread)).len(), 1);
    }

    /// Codex on #741: a reader cancelled while its read is on its way lets
    /// go of the slot too; nothing is kept for the thread.
    #[tokio::test]
    async fn a_cancelled_read_keeps_nothing() {
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:cancelled-net0881@thread.v2";
        slow_thread(&server, thread, 300);
        let cancelled = tokio::time::timeout(
            std::time::Duration::from_millis(50),
            thread_view(&client, thread),
        )
        .await;
        assert!(cancelled.is_err());
        assert!(
            SLOTS
                .lock()
                .unwrap()
                .as_ref()
                .is_none_or(|m| !m.keys().any(|k| k.contains("cancelled-net0881")))
        );
    }

    /// Codex on #741: a write to a thread (a tab's property removed, say)
    /// makes the next read a new one, not one on its way since before it.
    #[tokio::test]
    async fn a_write_to_a_thread_makes_the_next_read_new() {
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:written-net0881@thread.v2";
        slow_thread(&server, thread, 300);
        let seg = crate::api::path_segment(thread);
        let props = format!("{CHAT_SVC}/v1/threads/{seg}/properties?name=tab%3A%3Ax");
        server.json("PUT", &props, 200, json!({}));
        let first = thread_view(&client, thread);
        let after_write = async {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            client
                .chat_request(reqwest::Method::PUT, &props, &json!({}))
                .await
                .unwrap();
            thread_view(&client, thread).await
        };
        let (a, b) = tokio::join!(first, after_write);
        assert!(a.is_ok() && b.is_ok());
        assert_eq!(server.requests_to(&url_of(thread)).len(), 2);
        // (A read doesn't count as a write.)
        wrote(&client, &reqwest::Method::GET, &url_of(thread));
    }

    /// TASK-0916: your conversation's read is shared the same way, and a
    /// write to it (your read position, say) makes the next read new.
    #[tokio::test]
    async fn a_conversation_read_is_shared_until_a_write_to_it() {
        let server = MockServer::start();
        let client = server.sign_in();
        let conv = "19:conversation-net0916@thread.v2";
        let seg = crate::api::path_segment(conv);
        let url = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}?");
        server.on("GET", &url, |_| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            Reply::json(
                200,
                json!({ "properties": { "consumptionhorizon": "1;2;3" } }),
            )
        });
        let (a, b) = tokio::join!(
            conversation_view(&client, conv),
            crate::api::messages::conversation_state(&client, conv),
        );
        assert!(a.is_ok() && b.is_ok());
        assert_eq!(server.requests_to(&url).len(), 1);
        let props = format!(
            "{CHAT_SVC}/v1/users/ME/conversations/{seg}/properties?name=consumptionhorizon"
        );
        server.json("PUT", &props, 200, json!({}));
        let first = conversation_view(&client, conv);
        let after_write = async {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            client
                .chat_request(reqwest::Method::PUT, &props, &json!({}))
                .await
                .unwrap();
            conversation_view(&client, conv).await
        };
        let (a, b) = tokio::join!(first, after_write);
        assert!(a.is_ok() && b.is_ok());
        assert_eq!(server.requests_to(&url).len(), 3);
    }

    #[tokio::test]
    async fn a_read_asked_afresh_doesnt_take_one_on_its_way() {
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:afresh-net0881@thread.v2";
        slow_thread(&server, thread, 300);
        let first = thread_view(&client, thread);
        let second = async {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            read_afresh(&client, thread);
            thread_view(&client, thread).await
        };
        let (a, b) = tokio::join!(first, second);
        assert!(a.is_ok() && b.is_ok());
        assert_eq!(server.requests_to(&url_of(thread)).len(), 2);
    }
}
