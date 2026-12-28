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
//! new request, but while its chat is being opened.
//!
//! A chat's open takes its thread from what OST kept (TASK-0935, TASK-1099:
//! Teams' open reads no thread, its store has it). The desktop says when an
//! open begins and ends ([`begin_opening`], [`opened`]) and what the chat
//! list's row says of the thread then: its stamp (`version/rosterVersion`,
//! which a pin, a member added or removed and a rename move). Within the
//! open, every reader gets the kept thread while its stamp is the row's and
//! nothing said it changed since it was read (a push naming the chat, a
//! write of ours, pushes lost); else the first one reads it and the open's
//! other readers get that read, also once it has finished. What nothing
//! says of when it changes ([`UNTOLD`]) is read for every open, one read
//! for all its readers, beside the messages ([`thread_for`]). A reader asked
//! for with the open ([`reader`]) belongs to it also when its turn comes
//! after the open's end. Outside an open (a call to join, a tab to change)
//! a read is a new one, as before; so is one for the call going on in it,
//! always ([`thread_now`]). What is kept goes from memory with the sign-in
//! ([`forget_account`]).

use super::client::{HttpError, TeamsClient};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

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
/// asking while a read is on its way; while its chat is being opened, as
/// kept if that stands (the module's notes).
pub async fn thread_view(client: &TeamsClient, thread: &str) -> Result<Arc<serde_json::Value>> {
    view_for_open(client, thread, Take::Kept).await
}

/// What some of a thread's readers take from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// The chat's tabs.
    Tabs,
    /// A meeting chat's meeting.
    Meeting,
    /// A group chat's own picture.
    Picture,
}

/// The parts that change with neither the thread's stamp moved nor the chat
/// named by a push: their kept copy proves nothing.
pub const UNTOLD: &[Part] = &[Part::Tabs, Part::Meeting, Part::Picture];

/// The thread `thread` for its `part`: as [`thread_view`], but one of
/// [`UNTOLD`] is read for each open of its chat, by one read for them all;
/// as kept only when the service can't be reached.
pub async fn thread_for(
    client: &TeamsClient,
    thread: &str,
    part: Part,
) -> Result<Arc<serde_json::Value>> {
    let take = if UNTOLD.contains(&part) {
        Take::ThisOpens
    } else {
        Take::Kept
    };
    view_for_open(client, thread, take).await
}

/// Which thread a reader may take instead of sending a read of its own.
#[derive(Clone, Copy, PartialEq)]
enum Take {
    /// While its chat is opened, the kept one that stands.
    Kept,
    /// While its chat is opened, one read for that open.
    ThisOpens,
    /// None.
    New,
}

async fn view_for_open(
    client: &TeamsClient,
    thread: &str,
    take: Take,
) -> Result<Arc<serde_json::Value>> {
    use super::missing::{What, known_missing};
    let url = thread_url(client, thread);
    let opening = with_kept(|k| k.open_of(thread).map(|o| o.ready.subscribe()));
    let mut unreached = None;
    if let Some(mut ready) = opening {
        // (An error: another open of it took this one's place.)
        let _ = ready.wait_for(|ready| *ready).await;
        if let Some(view) = kept_for_open(client, thread, take) {
            tracing::debug!(thread, "thread as kept");
            return Ok(view);
        }
        // (A 1:1 chat has none: 404, until a push names it.)
        if known_missing(client, What::Thread(thread)) {
            return Err(anyhow::Error::new(HttpError {
                status: 404,
                url,
                body: String::new(),
                retry_after: None,
            }));
        }
        if take == Take::ThisOpens {
            unreached = kept_for_open(client, thread, Take::Kept);
        }
    }
    match (
        shared(client, &url, Kind::Thread, thread, take).await,
        unreached,
    ) {
        (Err(e), Some(kept)) if status_of(&e).is_none() => {
            tracing::debug!(thread, "thread as kept: {e:#}");
            Ok(kept)
        }
        (read, _) => read,
    }
}

/// The thread `thread` as the chat service has it now, never as kept, also
/// while its chat is being opened: for what its kept copy can't tell, the
/// call going on in it (nothing says that moves the thread's stamp, and the
/// disk's copy is kept without it). A read on its way is shared.
pub async fn thread_now(client: &TeamsClient, thread: &str) -> Result<Arc<serde_json::Value>> {
    shared(
        client,
        &thread_url(client, thread),
        Kind::Thread,
        thread,
        Take::New,
    )
    .await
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
        Take::New,
    )
    .await
}

/// What a shared read reads.
#[derive(Clone, Copy)]
enum Kind {
    Thread,
    Conversation,
}

/// A thread as last read for an open, or as the last run kept it.
struct KeptThread {
    view: Arc<serde_json::Value>,
    /// The chat list row's stamp of the thread as it was asked for ("" when
    /// the row said none).
    stamp: String,
    /// When it was asked for ([`Kept::seq`]; 0: in an earlier run).
    asked: u64,
    /// When it was read (None: in an earlier run).
    read: Option<Instant>,
    /// How often pushes had been lost then ([`Kept::losses`]).
    losses: u64,
    /// A call goes on in it: its liveness entry runs out by itself, so it
    /// serves the open it was read for alone.
    live: bool,
}

/// A chat being opened.
struct Opening {
    /// When it began ([`Kept::seq`]): a thread asked for since then was
    /// read for this open.
    began: u64,
    /// Its row's stamp of the thread, "" when it says none.
    stamp: String,
    /// The chat list's rows were as the service has them.
    list_current: bool,
    /// Whether what an earlier run kept has been looked up: its readers
    /// wait for that (one that asks first would read what is on the disk).
    ready: Arc<tokio::sync::watch::Sender<bool>>,
    /// Its readers hold it from when they're asked for ([`reader`]).
    hold: Arc<()>,
    /// It has ended: it goes with the last reader holding it, and until then
    /// is theirs alone.
    over: bool,
}

#[derive(Default)]
struct Kept {
    /// Counts what is asked for and opened, in order.
    seq: u64,
    /// How often pushes were lost.
    losses: u64,
    threads: HashMap<String, KeptThread>,
    opening: HashMap<String, Opening>,
    /// How often something said each thread changed: a read on its way
    /// since before isn't kept.
    changes: HashMap<String, u64>,
    /// How often a sign-in ended ([`forget_account`]; in tests, by test
    /// server): a read on its way since before isn't kept.
    ended: HashMap<String, u64>,
}

impl Kept {
    /// The open of `thread` whoever asks now takes part in.
    fn open_of(&self, thread: &str) -> Option<&Opening> {
        let o = self.opening.get(thread)?;
        let its_reader = || {
            READER
                .try_with(|r| r.hold.as_ref().is_some_and(|h| Arc::ptr_eq(h, &o.hold)))
                .unwrap_or(false)
        };
        (!o.over || its_reader()).then_some(o)
    }

    /// The opens of the chats `which` names end. (Who waits for one that
    /// never began goes on.)
    fn end(&mut self, which: impl Fn(&str) -> bool) {
        for (chat, o) in &mut self.opening {
            if which(chat) {
                o.over = true;
                o.ready.send_replace(true);
            }
        }
        self.drop_ended();
    }

    /// Opens that have ended and have no reader left go.
    fn drop_ended(&mut self) {
        self.opening
            .retain(|_, o| !o.over || Arc::strong_count(&o.hold) > 1);
    }
}

tokio::task_local! {
    /// The reader that runs ([`Reader::read`]).
    static READER: Reader;
}

/// One of an open's readers (a chat's members, its tabs), which run beside
/// its load.
pub struct Reader {
    /// What it reads, for the log.
    what: &'static str,
    hold: Option<Arc<()>>,
}

/// A reader of what `what` says of `chat`, asked for now: while the chat is
/// being opened it belongs to that open, however late its turn comes (on a
/// busy PC the messages can be on screen before it has begun; it then read
/// the thread once more).
pub fn reader(chat: &str, what: &'static str) -> Reader {
    let hold = with_kept(|k| {
        let o = k.opening.get(chat).filter(|o| !o.over)?;
        Some(o.hold.clone())
    });
    Reader { what, hold }
}

impl Reader {
    /// Run `read`, which asks for the thread.
    pub async fn read<T>(self, read: impl Future<Output = T>) -> T {
        READER.scope(self, read).await
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        if self.hold.take().is_some() {
            with_kept(Kept::drop_ended);
        }
    }
}

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

/// Threads kept at most: the ones asked for longest ago go first.
const KEEP_THREADS: usize = 64;

fn with_kept<R>(f: impl FnOnce(&mut Kept) -> R) -> R {
    f(KEPT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default))
}

/// An open's hold: what waits for its look at the disk goes on when it says
/// so, or when its load ends, however it ends.
pub struct OpenBegun(Arc<tokio::sync::watch::Sender<bool>>);

impl OpenBegun {
    /// What an earlier run kept has been looked up ([`restore`]d or not).
    pub fn ready(&self) {
        self.0.send_replace(true);
    }
}

impl Drop for OpenBegun {
    fn drop(&mut self) {
        self.ready();
    }
}

/// `chat` is being opened, and the chat list's row gives its thread the
/// stamp `stamp` ("": none); `list_current`: the rows are as the service
/// has them. Its readers wait until [`OpenBegun::ready`].
pub fn begin_opening(chat: &str, stamp: &str, list_current: bool) -> OpenBegun {
    with_kept(|k| {
        k.seq += 1;
        // (Its readers may be waiting already: [`expect_opening`].)
        let before = k.opening.get(chat).filter(|o| !o.over);
        let hold = before.map(|o| o.hold.clone()).unwrap_or_default();
        let ready = match before {
            Some(o) if !*o.ready.borrow() => o.ready.clone(),
            _ => Arc::new(tokio::sync::watch::channel(false).0),
        };
        k.opening.insert(
            chat.to_string(),
            Opening {
                began: k.seq,
                stamp: stamp.to_string(),
                list_current,
                ready: ready.clone(),
                hold,
                over: false,
            },
        );
        OpenBegun(ready)
    })
}

/// `chat`'s open is about to begin (its load is on its way to
/// [`begin_opening`]): its readers wait for it. Any other chat's is over.
pub fn expect_opening(chat: &str) {
    with_kept(|k| {
        k.end(|c| c != chat);
        k.seq += 1;
        if k.opening.get(chat).is_some_and(|o| !o.over) {
            return;
        }
        k.opening.insert(
            chat.to_string(),
            Opening {
                began: k.seq,
                stamp: String::new(),
                list_current: false,
                ready: Arc::new(tokio::sync::watch::channel(false).0),
                hold: Arc::default(),
                over: false,
            },
        );
    });
}

/// `chat`'s open is over: a read of its thread is a new one again, but for
/// its readers still on their way ([`reader`]).
pub fn opened(chat: &str) {
    with_kept(|k| k.end(|c| c == chat));
}

/// The chat list was read again, so what an open on its way was told of its
/// row may be behind: only what is read for that open serves it.
pub fn list_read_again() {
    with_kept(|k| k.opening.values_mut().for_each(|o| o.stamp.clear()));
}

/// Pushes were lost: a thread read before counts again only once the chat
/// list, read since, still gives its stamp.
pub fn pushes_lost() {
    with_kept(|k| k.losses += 1);
    list_read_again();
}

/// What a thread's reader starts from.
struct Ask {
    seq: u64,
    changes: u64,
    losses: u64,
    ended: u64,
    /// Its open's stamp; None outside an open.
    opening: Option<String>,
}

fn ask(thread: &str) -> Ask {
    let scope = super::missing::scope();
    with_kept(|k| {
        k.seq += 1;
        Ask {
            seq: k.seq,
            changes: k.changes.get(thread).copied().unwrap_or(0),
            losses: k.losses,
            ended: k.ended.get(&scope).copied().unwrap_or(0),
            opening: k.open_of(thread).map(|o| o.stamp.clone()),
        }
    })
}

/// The kept thread a reader may `take`, if `thread` is being opened.
fn kept_for_open(client: &TeamsClient, thread: &str, take: Take) -> Option<Arc<serde_json::Value>> {
    if take == Take::New {
        return None;
    }
    let key = key(client, &thread_url(client, thread));
    with_kept(|k| {
        let (o, t) = (k.open_of(thread)?, k.threads.get(&key)?);
        let for_this_open = t.asked >= o.began;
        let unchanged = take == Take::Kept
            && !t.live
            && !o.stamp.is_empty()
            && o.stamp == t.stamp
            && (o.list_current || t.losses == k.losses);
        (for_this_open || unchanged).then(|| t.view.clone())
    })
}

/// When the `view` of `thread` that a reader was just given was read: a kept
/// one then (None: in an earlier run), any other now.
pub(super) fn read_at(
    client: &TeamsClient,
    thread: &str,
    view: &Arc<serde_json::Value>,
) -> Option<Instant> {
    let key = key(client, &thread_url(client, thread));
    with_kept(|k| match k.threads.get(&key) {
        Some(t) if Arc::ptr_eq(&t.view, view) => t.read,
        _ => Some(Instant::now()),
    })
}

/// Whether a call goes on in `thread` by its liveness entries.
fn has_live_call(thread: &serde_json::Value) -> bool {
    thread["properties"].as_object().is_some_and(|p| {
        p.iter().any(|(k, v)| {
            k.starts_with("awareness_conversationLiveState")
                && v.as_str().is_some_and(|v| v.contains("Active"))
        })
    })
}

fn keep(client: &TeamsClient, thread: &str, a: Ask, view: &Arc<serde_json::Value>) {
    let Some(stamp) = a.opening else { return };
    let key = key(client, &thread_url(client, thread));
    let scope = super::missing::scope();
    with_kept(|k| {
        if k.changes.get(thread).copied().unwrap_or(0) != a.changes
            || k.ended.get(&scope).copied().unwrap_or(0) != a.ended
        {
            return;
        }
        k.threads.insert(
            key,
            KeptThread {
                view: view.clone(),
                stamp,
                asked: a.seq,
                read: Some(Instant::now()),
                losses: a.losses,
                live: has_live_call(view),
            },
        );
        while k.threads.len() > KEEP_THREADS {
            let oldest = k.threads.iter().min_by_key(|(_, t)| t.asked);
            let Some(oldest) = oldest.map(|(key, _)| key.clone()) else {
                break;
            };
            k.threads.remove(&oldest);
        }
    });
}

/// `thread` as an earlier run kept it with the stamp `stamp`, which the
/// chat list, current, still gives it. This run's own stays.
pub fn restore(client: &TeamsClient, thread: &str, stamp: &str, view: serde_json::Value) {
    let key = key(client, &thread_url(client, thread));
    with_kept(|k| {
        if k.threads.get(&key).is_some_and(|t| t.stamp == stamp) {
            return;
        }
        let losses = k.losses;
        k.threads.insert(
            key,
            KeptThread {
                view: Arc::new(view),
                stamp: stamp.to_string(),
                asked: 0,
                read: None,
                losses,
                live: false,
            },
        );
    });
}

/// What the next run needs of the thread kept with `stamp`: who is in it
/// (their ids alone) and its properties, without a call's liveness.
pub fn for_next_run(client: &TeamsClient, thread: &str, stamp: &str) -> Option<serde_json::Value> {
    let key = key(client, &thread_url(client, thread));
    let view = with_kept(|k| {
        let t = k.threads.get(&key)?;
        (!stamp.is_empty() && t.stamp == stamp && !t.live).then(|| t.view.clone())
    })?;
    let members: Vec<_> = view["members"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| serde_json::json!({ "id": m["id"] }))
        .collect();
    let mut properties = view["properties"].clone();
    if let Some(p) = properties.as_object_mut() {
        p.retain(|k, _| !k.starts_with("awareness_"));
    }
    Some(serde_json::json!({ "members": members, "properties": properties }))
}

/// The sign-in has ended, or another was stored: no thread it kept stays in
/// memory, nor does one whose read is on its way. (In tests, this test's
/// server's alone.)
pub(crate) fn forget_account() {
    let Some(scope) = super::missing::ended_scope() else {
        return;
    };
    with_kept(|k| {
        k.threads.retain(|key, _| !key.ends_with(&scope));
        *k.ended.entry(scope).or_default() += 1;
    });
}

/// A new start, for tests: nothing of `thread` kept or being opened.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub fn forget_for_tests(thread: &str) {
    changed(thread);
    opened(thread);
}

/// Something changed `thread` (or may have): what is kept of it goes, and a
/// read on its way isn't kept.
fn changed(thread: &str) {
    let part = thread_part(thread);
    with_kept(|k| {
        *k.changes.entry(thread.to_string()).or_default() += 1;
        k.threads.retain(|key, _| !key.contains(&part));
    });
    super::missing::changed(super::missing::What::Thread(thread));
}

fn thread_part(thread: &str) -> String {
    format!("/v1/threads/{}?", super::path_segment(thread))
}

fn status_of(e: &anyhow::Error) -> Option<u16> {
    e.chain()
        .find_map(|c| c.downcast_ref::<HttpError>())
        .map(|h| h.status)
}

/// `url`'s answer, read once for everyone asking while a read of it is on
/// its way; or the thread a reader may `take` instead.
async fn shared(
    client: &TeamsClient,
    url: &str,
    kind: Kind,
    id: &str,
    take: Take,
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
            // (Once this reader's turn has come: a thread read for its open
            // meanwhile, by one that let go of the slot, is this one's too.)
            if let Some(view) = kept_for_open(client, id, take) {
                return Ok(view);
            }
            let from = ask(id);
            let missing = super::missing::asked(super::missing::What::Thread(id));
            let pushes = super::smart_replies::pushes(client, id);
            // (With "… read shared", what a run's log needs to tell a
            // reader that shared a read from one that sent its own.)
            match kind {
                Kind::Thread => tracing::debug!(
                    thread = id,
                    asked,
                    reader = READER.try_with(|r| r.what).unwrap_or_default(),
                    open = from.opening.as_deref().unwrap_or("none"),
                    "thread read sent"
                ),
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
            match (kind, &read) {
                (Kind::Thread, Ok(view)) => keep(client, id, from, view),
                (Kind::Thread, Err(e)) if status_of(e) == Some(404) => {
                    let what = super::missing::What::Thread(id);
                    super::missing::found_missing(client, what, missing);
                }
                (Kind::Conversation, Ok(view)) => {
                    super::smart_replies::note_read(client, id, pushes, view);
                }
                (_, Err(_)) => {}
            }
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
/// shared after it (Codex on #980), nor is what was kept of it.
pub fn read_afresh_everywhere(thread: &str) {
    changed(thread);
    let part = thread_part(thread);
    if let Some(map) = SLOTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        map.retain(|k, _| !k.contains(&part));
    }
}

/// The next read of `thread` sends a request of its own, even while one is
/// on its way (a read before a write: a pin's list), or one is kept.
pub fn read_afresh(client: &TeamsClient, thread: &str) {
    changed(thread);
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

    /// The opens' tests' turn: pushes lost and the list read again reach
    /// every open.
    static OPENS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    /// The thread as the service gives it from now on.
    fn thread_says(server: &MockServer, thread: &str, topic: &str) {
        server.json(
            "GET",
            &url_of(thread),
            200,
            json!({ "members": [{ "id": "8:orgid:aaaa", "role": "Admin" }],
                    "properties": { "topic": topic, "awareness_x": "1" } }),
        );
    }

    async fn topic(client: &TeamsClient, thread: &str) -> String {
        let v = thread_view(client, thread).await.unwrap();
        v["properties"]["topic"].as_str().unwrap().to_string()
    }

    /// A kept thread names the picture its chat had when it was read: no new
    /// look at it (TASK-1087 draws a picture from a thread read moments ago),
    /// and never in the place of a newer one.
    #[tokio::test]
    async fn a_kept_threads_picture_is_as_old_as_its_read() {
        use crate::api::chat::picture_member_ids;
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:kept-picture-net0935@thread.v2";
        let address = |picture: &str| format!("https://example.test/{picture}");
        let with = |picture: &str| {
            json!({ "members": [{ "id": "8:orgid:aaaa" }],
                    "properties": { "picture": format!("URL@{}", address(picture)) } })
        };
        let now = || {
            let picture = crate::api::thread_picture(thread).unwrap_or_default();
            (server.requests_to(&url_of(thread)).len(), picture)
        };
        restore(&client, thread, "5/7", with("old"));
        for before in ["old", "new"] {
            // (As kept, whatever the open asks: nothing answers.)
            server.on("GET", &url_of(thread), |_| Reply::hang_up());
            begin_opening(thread, "5/7", true).ready();
            let members = crate::api::thread_member_ids(&client, thread).await;
            assert_eq!(members.unwrap(), ["8:orgid:aaaa"]);
            opened(thread);
            let (asked, picture) = now();
            assert_eq!(picture, address(before), "opened as kept");
            server.json("GET", &url_of(thread), 200, with("new"));
            picture_member_ids(&client, thread).await.unwrap();
            let reads = asked + usize::from(before == "old");
            assert_eq!(now(), (reads, address("new")), "its picture drawn");
        }
    }

    /// TASK-0935: an open takes the thread as it was read for an earlier one
    /// while the chat list gives it the same stamp; a new stamp, a push
    /// naming the chat, a write of ours and pushes lost have it read again,
    /// once for all the open's readers. Outside an open each read is a new
    /// one.
    #[tokio::test]
    async fn an_open_takes_the_thread_as_kept_while_nothing_changed_it() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:kept-net0935@thread.v2";
        let reads = || server.requests_to(&url_of(thread)).len();
        let opens = |stamp: &'static str, current: bool| {
            let client = &client;
            async move {
                let open = begin_opening(thread, stamp, current);
                open.ready();
                let first = topic(client, thread).await;
                assert_eq!(topic(client, thread).await, first, "its other readers");
                opened(thread);
                first
            }
        };
        thread_says(&server, thread, "one");
        assert_eq!(opens("5/7", true).await, "one");
        assert_eq!(
            reads(),
            1,
            "an open's readers share a read that has finished"
        );
        thread_says(&server, thread, "two");
        assert_eq!(opens("5/7", true).await, "one");
        // (The list's rows not known to be current: no push was lost since
        // the read, so it stands all the same.)
        assert_eq!(opens("5/7", false).await, "one");
        assert_eq!(reads(), 1);
        assert_eq!(topic(&client, thread).await, "two", "no open: read");
        assert_eq!(opens("6/7", true).await, "two", "another stamp: read");
        assert_eq!(reads(), 3);
        // Without a stamp, only what was read for the open itself.
        assert_eq!(opens("", true).await, "two");
        assert_eq!(opens("", true).await, "two");
        assert_eq!(reads(), 5);
        assert_eq!(opens("6/7", true).await, "two");
        assert_eq!(reads(), 6);
        read_afresh_everywhere(thread);
        assert_eq!(opens("6/7", true).await, "two");
        assert_eq!(reads(), 7, "a push named it");
        wrote(
            &client,
            &reqwest::Method::PUT,
            &format!("{}x", url_of(thread)),
        );
        assert_eq!(opens("6/7", true).await, "two");
        assert_eq!(reads(), 8, "a write of ours");
        pushes_lost();
        assert_eq!(opens("6/7", true).await, "two");
        assert_eq!(reads(), 8, "the list, read since, still gives its stamp");
        assert_eq!(opens("6/7", false).await, "two");
        assert_eq!(reads(), 9, "pushes lost since, and no list read");
    }

    /// An app's tab added there isn't a write the chat service's client sees,
    /// yet the thread's tabs etag may come with it.
    #[tokio::test]
    async fn an_app_tab_added_in_the_middle_tier_has_the_thread_read_again() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        server.mint_tokens();
        let thread = "19:mt-tab-net0935@thread.v2";
        let opens = || async {
            begin_opening(thread, "5/7", true).ready();
            let read = topic(&client, thread).await;
            opened(thread);
            read
        };
        thread_says(&server, thread, "one");
        assert_eq!(opens().await, "one");
        thread_says(&server, thread, "two");
        assert_eq!(opens().await, "one");
        let tabs = format!(
            "https://teams.microsoft.com/api/mt/amer/beta/chats/{}/tabs",
            crate::api::path_segment(thread)
        );
        server.json("POST", &tabs, 201, json!({ "value": { "id": "t-added" } }));
        let session = crate::auth::session();
        crate::api::tab_add::open_app_tab(&client, session, thread, "app-net0935", "App")
            .await
            .unwrap();
        assert_eq!(server.requests_to(&tabs).len(), 1);
        assert_eq!(opens().await, "two");
    }

    async fn topic_for(client: &TeamsClient, thread: &str, part: Part) -> Result<String> {
        let v = thread_for(client, thread, part).await?;
        Ok(v["properties"]["topic"].as_str().unwrap().to_string())
    }

    /// What nothing says of when it changes is read for every open, once for
    /// all that ask for it, while the rest is as kept; it's as kept when the
    /// service can't be reached, and not when it refuses.
    #[tokio::test]
    async fn what_nothing_tells_of_is_read_for_every_open() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:untold-net0935@thread.v2";
        let reads = || server.requests_to(&url_of(thread)).len();
        let open = || begin_opening(thread, "5/7", true).ready();
        thread_says(&server, thread, "0");
        open();
        topic(&client, thread).await;
        for (n, part) in UNTOLD.iter().enumerate() {
            let now = format!("{}", n + 1);
            thread_says(&server, thread, &now);
            open();
            assert_eq!(topic(&client, thread).await, format!("{n}"), "{part:?}");
            assert_eq!(reads(), n + 1);
            let (a, b) = tokio::join!(
                topic_for(&client, thread, *part),
                topic_for(&client, thread, *part),
            );
            assert_eq!((a.unwrap(), b.unwrap()), (now.clone(), now.clone()));
            assert_eq!(topic_for(&client, thread, *part).await.unwrap(), now);
            assert_eq!(topic(&client, thread).await, now, "the open's others too");
            assert_eq!(reads(), n + 2, "{part:?}");
        }
        let part = UNTOLD[0];
        server.json("GET", &url_of(thread), 403, json!({}));
        open();
        let e = topic_for(&client, thread, part).await.unwrap_err();
        assert_eq!(status_of(&e), Some(403));
        server.go_offline();
        // (A new client: the old one's connection is still open.)
        let client = server.sign_in();
        let kept = topic_for(&client, thread, part).await.unwrap();
        assert_eq!(kept, format!("{}", UNTOLD.len()));
        opened(thread);
        assert!(topic_for(&client, thread, part).await.is_err());
    }

    /// The change that comes while a read is on its way: that answer is from
    /// before it, and isn't kept.
    #[tokio::test]
    async fn a_thread_changed_while_it_was_read_isnt_kept() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:kept-late-net0935@thread.v2";
        slow_thread(&server, thread, 200);
        let open = begin_opening(thread, "5/7", true);
        open.ready();
        let change = async {
            while server.requests_to(&url_of(thread)).is_empty() {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            read_afresh_everywhere(thread);
        };
        let (read, ()) = tokio::join!(thread_view(&client, thread), change);
        assert!(read.is_ok());
        thread_view(&client, thread).await.unwrap();
        assert_eq!(server.requests_to(&url_of(thread)).len(), 2);
        // The list read again meanwhile: what was read for this open still
        // serves it, what an earlier one kept doesn't.
        list_read_again();
        thread_view(&client, thread).await.unwrap();
        assert_eq!(server.requests_to(&url_of(thread)).len(), 2);
        let again = begin_opening(thread, "5/7", true);
        again.ready();
        list_read_again();
        thread_view(&client, thread).await.unwrap();
        assert_eq!(server.requests_to(&url_of(thread)).len(), 3);
        opened(thread);
    }

    /// An open's readers wait for its look at the disk, however it ends, and
    /// what an earlier run kept serves them; the ids and the properties are
    /// all that is kept for the next run.
    #[tokio::test]
    async fn an_opens_readers_wait_for_what_an_earlier_run_kept() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:kept-disk-net0935@thread.v2";
        thread_says(&server, thread, "one");
        begin_opening(thread, "5/7", true).ready();
        topic(&client, thread).await;
        opened(thread);
        assert!(for_next_run(&client, thread, "6/7").is_none());
        let kept = for_next_run(&client, thread, "5/7").unwrap();
        assert_eq!(
            kept,
            json!({ "members": [{ "id": "8:orgid:aaaa" }], "properties": { "topic": "one" } })
        );
        forget_for_tests(thread);
        // The members asked before the load began.
        expect_opening(thread);
        let load = async {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            let open = begin_opening(thread, "5/7", true);
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            restore(&client, thread, "5/7", kept);
            open.ready();
        };
        let (read, ()) = tokio::join!(topic(&client, thread), load);
        assert_eq!(read, "one");
        assert_eq!(server.requests_to(&url_of(thread)).len(), 1);
        // A load that ends without a word, and an open that never began.
        drop(begin_opening(thread, "9/9", true));
        topic(&client, thread).await;
        opened(thread);
        expect_opening(thread);
        tokio::join!(topic(&client, thread), async { opened(thread) });
        assert_eq!(server.requests_to(&url_of(thread)).len(), 3);
    }

    /// A reader asked for with the open and run only after its end (a busy
    /// PC) is served by it, unless the thread or its row changed; anyone
    /// else's read is a new one by then. The open goes with its last reader.
    #[tokio::test]
    async fn an_opens_late_reader_is_still_its_own() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:late-reader-net0935@thread.v2";
        let reads = || server.requests_to(&url_of(thread)).len();
        let being_opened = || with_kept(|k| k.opening.contains_key(thread));
        thread_says(&server, thread, "one");
        expect_opening(thread);
        let late: Vec<_> = (0..4).map(|_| reader(thread, "tabs")).collect();
        let mut late = late.into_iter();
        let mut next = || late.next().unwrap().read(topic(&client, thread));
        begin_opening(thread, "5/7", true).ready();
        assert_eq!(topic(&client, thread).await, "one");
        opened(thread);
        thread_says(&server, thread, "two");
        assert_eq!(next().await, "one");
        assert_eq!(reads(), 1);
        assert_eq!(topic(&client, thread).await, "two", "not its reader");
        assert_eq!(reads(), 2);
        // (Asked for when the open was over: no part of it.)
        let after = reader(thread, "members");
        assert_eq!(after.read(topic(&client, thread)).await, "two");
        assert_eq!(reads(), 3);
        read_afresh_everywhere(thread);
        assert_eq!(next().await, "two", "a push named it");
        assert_eq!(next().await, "two");
        assert_eq!(reads(), 4, "one read for those that are left");
        assert!(being_opened());
        assert_eq!(next().await, "two");
        assert!(!being_opened());
        assert_eq!(reads(), 4);

        // The next open of it isn't the late one's, and another chat's
        // select ends one that never began: its reader isn't left waiting.
        begin_opening(thread, "5/7", true).ready();
        let left = reader(thread, "tabs");
        opened(thread);
        expect_opening(thread);
        let waits = reader(thread, "members");
        expect_opening("19:late-other-net0935@thread.v2");
        let both = async {
            tokio::join!(
                waits.read(topic(&client, thread)),
                left.read(topic(&client, thread)),
            )
        };
        let limit = std::time::Duration::from_secs(20);
        assert!(tokio::time::timeout(limit, both).await.is_ok());
        assert!(!being_opened());
        opened("19:late-other-net0935@thread.v2");
    }

    /// A 1:1 chat without a thread (404) isn't asked for it again on each
    /// open, until a push names it. A call going on isn't kept past its
    /// open, and another account gets nothing of this one's.
    #[tokio::test]
    async fn no_thread_a_live_call_and_another_account() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let reads = |thread: &str| server.requests_to(&url_of(thread)).len();
        let none = "19:kept-none-net0935@unq.gbl.spaces";
        server.json("GET", &url_of(none), 404, json!({ "errorCode": 404 }));
        for _ in 0..2 {
            begin_opening(none, "", true).ready();
            let e = thread_view(&client, none).await.unwrap_err();
            assert!(format!("{e:#}").contains("HTTP 404"), "{e:#}");
        }
        assert_eq!(reads(none), 1);
        read_afresh_everywhere(none);
        assert!(thread_view(&client, none).await.is_err());
        assert_eq!(reads(none), 2);
        opened(none);
        assert!(thread_view(&client, none).await.is_err());
        assert_eq!(reads(none), 3, "no open: asked");

        let live = "19:kept-live-net0935@thread.v2";
        server.json(
            "GET",
            &url_of(live),
            200,
            json!({ "members": [], "properties": {
                "awareness_conversationLiveState:1": "{\"status\":\"Active\",\"expiration\":1}" } }),
        );
        for n in 1..=2 {
            begin_opening(live, "5/7", true).ready();
            thread_view(&client, live).await.unwrap();
            thread_view(&client, live).await.unwrap();
            assert_eq!(reads(live), n);
        }
        assert!(for_next_run(&client, live, "5/7").is_none());
        opened(live);

        let both = "19:kept-account-net0935@thread.v2";
        thread_says(&server, both, "mine");
        begin_opening(both, "5/7", true).ready();
        topic(&client, both).await;
        let mut other = crate::test_support::signed_in_config();
        other.set_identity(crate::identity::AccountIdentity::work(
            "22222222-3333-4444-5555-666666666666",
            Some(crate::test_support::TENANT.into()),
            None,
            None,
        ));
        let other = server.sign_in_with(other);
        thread_says(&server, both, "theirs");
        begin_opening(both, "5/7", true).ready();
        assert_eq!(topic(&other, both).await, "theirs");
        assert!(for_next_run(&other, "19:kept-none@thread.v2", "5/7").is_none());
        opened(both);
    }

    /// The call going on is looked for in the thread as it is now, never in
    /// the kept one, also while the chat is being opened: a call begun since
    /// moves no stamp.
    #[tokio::test]
    async fn a_call_is_never_the_kept_threads() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:kept-call-net0935@thread.v2";
        thread_says(&server, thread, "one");
        begin_opening(thread, "5/7", true).ready();
        topic(&client, thread).await;
        let soon = crate::clock::now_ms() / 1000 + 3600;
        let live = json!({ "status": "Active", "expiration": soon, "conversationId": "call-0935" });
        server.json(
            "GET",
            &url_of(thread),
            200,
            json!({ "members": [], "properties": {
                "topic": "two", "awareness_conversationLiveState:1": live.to_string() } }),
        );
        begin_opening(thread, "5/7", true).ready();
        assert_eq!(topic(&client, thread).await, "one", "the open's own");
        let call = crate::api::thread_live_call(&client, thread).await.unwrap();
        assert_eq!(call.map(|c| c.call_id).as_deref(), Some("call-0935"));
        opened(thread);
    }

    /// A sign-in's end takes the kept threads from memory, and one whose
    /// read was on its way isn't kept after it: the same account signing in
    /// again has heard of no change meanwhile.
    #[tokio::test]
    async fn a_kept_thread_doesnt_outlive_the_sign_in() {
        let _turn = OPENS.lock().await;
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:kept-signed-out-net0935@thread.v2";
        let reads = || server.requests_to(&url_of(thread)).len();
        let sign_out = crate::auth::oauth::forget_opened_chats;
        thread_says(&server, thread, "one");
        begin_opening(thread, "5/7", true).ready();
        topic(&client, thread).await;
        assert!(for_next_run(&client, thread, "5/7").is_some());
        sign_out();
        assert!(for_next_run(&client, thread, "5/7").is_none());
        topic(&client, thread).await;
        assert_eq!(reads(), 2);
        sign_out();
        slow_thread(&server, thread, 200);
        let meanwhile = async {
            while reads() < 3 {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            sign_out();
        };
        let (read, ()) = tokio::join!(thread_view(&client, thread), meanwhile);
        assert!(read.is_ok());
        assert!(for_next_run(&client, thread, "5/7").is_none());
        opened(thread);
    }
}
