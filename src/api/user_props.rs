// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The signed-in user's properties (`GET /v1/users/ME/properties`), read
//! once for everyone asking and kept for a minute (TASK-0883).
//!
//! OST read them 10 times at start, one request per reader (favorites,
//! settings, call accessibility, reactions, teams order, read receipts,
//! the channels layout), and again with every chat list read; that endpoint
//! drew TASK-0849's only 429 (Retry-After 180 s). Teams 26304's start-up
//! reads it 0 times. Readers asking while a read is on its way wait for it
//! and share its answer, and a read within [`KEPT_FOR`] of it uses it too.
//! A property saved here ([`write`]) goes into the kept answer; a write that
//! failed, or crossed another, makes the next read ask again ([`wrote`]).
//! An account's "UserProperties not found" (404) is kept like an answer, as
//! an [`HttpError`]; any other refusal (400, 403, …) only answers the
//! readers that waited for it, and a throttle, a server error or a failed
//! connection isn't kept at all. A write made from what a property holds
//! (the team order, the recent reactions, a setting changed in its JSON
//! object) starts from a read of its own, which the changes that follow
//! within [`SHARED_FOR`] share ([`change`]): the service refuses them after
//! about ten in half an hour, as measured, and OST then holds every chat call
//! for three minutes. The chat list's Retry reads them again ([`read_again`],
//! TASK-1371).

use super::client::{HttpError, TeamsClient};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long a read's answer is used.
pub const KEPT_FOR: Duration = Duration::from_secs(60);

/// How long after the read made for a change the next changes start from it
/// too, with what was saved since in it.
const SHARED_FOR: Duration = Duration::from_secs(10);

/// A read's answer: the properties, or the service's refusal (status, URL,
/// body).
#[derive(Clone)]
enum Answer {
    Props(Arc<serde_json::Value>),
    Refused(u16, String, String),
}

impl Answer {
    /// Whether later readers use it too: the properties, or that there are
    /// none (404). Another refusal may be over by the next read.
    fn lasts(&self) -> bool {
        matches!(self, Answer::Props(_) | Answer::Refused(404, ..))
    }

    fn into_result(self) -> Result<Arc<serde_json::Value>> {
        match self {
            Answer::Props(v) => Ok(v),
            Answer::Refused(status, url, body) => Err(anyhow::Error::new(HttpError {
                status,
                url,
                body,
                retry_after: None,
            })),
        }
    }
}

/// The last answer: when it came, the write count it was asked under (or
/// that of the last write put in it, [`write`]), and whether a change asked
/// for it ([`change`]).
struct Kept {
    at: Instant,
    writes: u64,
    for_change: bool,
    answer: Answer,
}

/// One account's properties: its writes begun or ended so far ([`wrote`]),
/// and the last answer (its lock held while a read is on its way, so the
/// readers asking meanwhile wait for it).
#[derive(Default)]
struct Slot {
    writes: AtomicU64,
    kept: tokio::sync::Mutex<Option<Kept>>,
    /// Each property as last read or saved here this session, by name
    /// (string values; one missing is unset or not known yet). Apart from
    /// the kept answer: a write of any property doesn't forget the others
    /// (TASK-0916, Codex on #980).
    known: Mutex<HashMap<String, String>>,
    /// Held by a write made from what a property holds, from its read to
    /// its answer ([`change`]).
    changing: tokio::sync::Mutex<()>,
}

static SLOTS: Mutex<Option<HashMap<String, Arc<Slot>>>> = Mutex::new(None);

/// Whose properties: the account and the URL (and, in tests, the test
/// server, so tests at once don't share an answer).
fn key(client: &TeamsClient, url: &str) -> String {
    format!("{url} {}", whose(client))
}

/// Whose reads are shared: the account (and, in tests, the test server).
pub(super) fn whose(client: &TeamsClient) -> String {
    client.self_mri().unwrap_or_default() + &scope()
}

/// In tests, this test's server: what others keep at the same time isn't
/// its own.
pub(super) fn scope() -> String {
    #[cfg(any(test, feature = "test-support"))]
    if let Some((addr, id)) = crate::auth::token_hosts::test_route::id() {
        return format!("@{addr}#{id}");
    }
    String::new()
}

/// What `client` keeps under `key` in `slots`. One that isn't there yet is
/// added only while the client's sign-in lasts, under the session's lock,
/// as the sign-out that empties `slots`: a reader that comes after it gets
/// one of its own, which goes with it (Codex on #1192). (Locks: the
/// session's, then `slots`'.)
pub(super) fn slot_in<S: Default>(
    slots: &Mutex<Option<HashMap<String, Arc<S>>>>,
    key: String,
    client: &TeamsClient,
) -> Arc<S> {
    let slots = || slots.lock().unwrap_or_else(|e| e.into_inner());
    let there = slots().as_ref().and_then(|s| s.get(&key).cloned());
    there.unwrap_or_else(|| {
        let mut slot = Arc::default();
        crate::auth::save_in_session(client.session(), || {
            let mut slots = slots();
            let slots = slots.get_or_insert_with(Default::default);
            slot = slots.entry(key).or_default().clone();
        });
        slot
    })
}

/// Every account's properties go (a sign-out, a new sign-in stored).
pub fn forget() {
    if let Some(slots) = SLOTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        // (In tests, this test's server's alone.)
        let mine = scope();
        slots.retain(|key, _| !key.ends_with(&mine));
    }
}

/// The next read asks the service again, whatever is kept (the chat list's
/// Retry). What's known of each property ([`known`]) stays till its answer.
pub fn read_again() {
    let mine = scope();
    let slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
    for (_, slot) in slots
        .iter()
        .flatten()
        .filter(|(key, _)| key.ends_with(&mine))
    {
        slot.writes.fetch_add(1, Ordering::SeqCst);
    }
}

/// How many accounts' properties this test's server has given.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn held() -> usize {
    let mine = scope();
    let slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
    let slots = slots.iter().flat_map(HashMap::keys);
    slots.filter(|key| key.ends_with(&mine)).count()
}

fn properties_url(client: &TeamsClient) -> String {
    format!("{}/v1/users/ME/properties", client.chat_service_url())
}

fn slot(client: &TeamsClient) -> Arc<Slot> {
    slot_in(&SLOTS, key(client, &properties_url(client)), client)
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// Whether a test keeps answers (`keep_in_this_test`): the tests that
    /// change a mock's properties between reads read them each time.
    static KEEP_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether an answer is used again: always, but in a test with its own mock
/// server that didn't ask for it (readers asking at once still share one).
pub(super) fn keeping() -> bool {
    #[cfg(any(test, feature = "test-support"))]
    if crate::auth::token_hosts::test_route::id().is_some() {
        return KEEP_IN_TEST.with(|k| k.get());
    }
    true
}

/// This test's reads keep their answers, as the app's do.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn keep_in_this_test() {
    KEEP_IN_TEST.with(|k| k.set(true));
}

/// A property saved here (`value` as sent): what it is until the next read
/// ([`known`]).
pub fn note_saved(client: &TeamsClient, name: &str, value: &str) {
    slot(client)
        .known
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(name.to_string(), value.to_string());
}

/// A property as last read or saved here, however long ago, with no request
/// (None when it's unset, or before the first read or save). A write of
/// another property since leaves it as it was.
pub fn known(client: &TeamsClient, name: &str) -> Option<String> {
    slot(client)
        .known
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(name)
        .cloned()
}

/// A read's properties as the ones known (`known`). If a write began since
/// it was asked (`writes`), its answer may be from before that write: it
/// only fills in the names not known yet (a value saved meanwhile stays),
/// so a first read under a write still gives receipts that are off (Codex
/// on #980).
fn note_read(slot: &Slot, writes: u64, props: &serde_json::Value) {
    let Some(props) = props.as_object() else {
        return;
    };
    let values = props
        .iter()
        .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string())));
    let mut known = slot.known.lock().unwrap_or_else(|e| e.into_inner());
    if slot.writes.load(Ordering::SeqCst) == writes {
        *known = values.collect();
    } else {
        for (k, v) in values {
            known.entry(k).or_insert(v);
        }
    }
}

/// Whether `url` names the user's properties (any of them).
fn is_user_properties(url: &str) -> bool {
    url.split('?')
        .next()
        .is_some_and(|p| p.ends_with("/v1/users/ME/properties"))
}

/// `client` is sending a request other than a read of `url`, or its answer
/// came: if it writes a user property, the next read asks the service again
/// (both times, so a read on its way meanwhile isn't kept either).
pub fn wrote(client: &TeamsClient, method: &reqwest::Method, url: &str) {
    if method != reqwest::Method::GET && is_user_properties(url) {
        slot(client).writes.fetch_add(1, Ordering::SeqCst);
    }
}

/// The user's properties as the chat service has them, shared and kept for
/// [`KEPT_FOR`].
pub async fn user_properties(client: &TeamsClient) -> Result<Arc<serde_json::Value>> {
    read(client, false).await
}

/// [`user_properties`], or (`for_change`) as a request sent from now on
/// answers, whatever was kept or is on its way, but for the answer to
/// another change's within [`SHARED_FOR`].
async fn read(client: &TeamsClient, for_change: bool) -> Result<Arc<serde_json::Value>> {
    let url = properties_url(client);
    let slot = slot(client);
    let asked = Instant::now();
    let mut kept = slot.kept.lock().await;
    let writes = slot.writes.load(Ordering::SeqCst);
    // (Kept within the minute; a refusal that doesn't last, or in a test
    // that doesn't keep answers, only one that came while this reader
    // waited.)
    let usable = |k: &&Kept| {
        let (age, lasts) = (k.at.elapsed(), keeping() && k.answer.lasts());
        let good = if for_change {
            k.for_change && lasts && age < SHARED_FOR
        } else {
            (lasts || k.at >= asked) && age < KEPT_FOR
        };
        good && k.writes == writes
    };
    if let Some(k) = kept.as_ref().filter(usable) {
        tracing::debug!("user properties shared");
        return k.answer.clone().into_result();
    }
    tracing::debug!("user properties read");
    let read: Result<Arc<serde_json::Value>> = async {
        let v: serde_json::Value = client
            .chat_get(&url)
            .await?
            .json()
            .await
            .context("User properties reply")?;
        Ok(Arc::new(v))
    }
    .await;
    if let Ok(v) = &read {
        note_read(&slot, writes, v);
    }
    let answer = match &read {
        Ok(v) => Some(Answer::Props(v.clone())),
        Err(e) => e
            .chain()
            .find_map(|c| c.downcast_ref::<HttpError>())
            .filter(|h| (400..500).contains(&h.status) && h.status != 429)
            .map(|h| Answer::Refused(h.status, h.url.clone(), h.body.clone())),
    };
    *kept = answer.map(|answer| Kept {
        at: Instant::now(),
        writes,
        for_change,
        answer,
    });
    read
}

/// Save the property `name`: `body` as Teams sends it, `{name: value}` with
/// the value a string. The kept answer has it from then on, unless another
/// write (which of the two came last only the service knows) or a Retry
/// came since it was asked: then the next read asks again.
pub(super) async fn write(
    client: &TeamsClient,
    name: &str,
    body: &serde_json::Value,
) -> Result<()> {
    let slot = slot(client);
    let before = slot.writes.load(Ordering::SeqCst);
    client
        .chat_request(
            reqwest::Method::PUT,
            &format!("{}?name={name}", properties_url(client)),
            body,
        )
        .await?;
    let Some(value) = body.get(name).and_then(|v| v.as_str()) else {
        return Ok(());
    };
    note_saved(client, name, value);
    // (This write counted twice, as it began and as it was answered: `wrote`.
    // A read on its way holds the lock, and was asked after the first.)
    let after = before + 2;
    if let Ok(mut kept) = slot.kept.try_lock()
        && let Some(k) = kept.as_mut()
        && k.writes == before
        && k.answer.lasts()
        && slot.writes.load(Ordering::SeqCst) == after
    {
        let mut props = match &k.answer {
            Answer::Props(props) => props.as_object().cloned().unwrap_or_default(),
            // (The account had none: this is its first.)
            Answer::Refused(..) => serde_json::Map::new(),
        };
        props.insert(name.to_string(), value.into());
        k.answer = Answer::Props(Arc::new(props.into()));
        k.writes = after;
    }
    Ok(())
}

/// Change the property `name` from what it holds now: a read of the
/// properties made for it, or for another change within [`SHARED_FOR`]
/// (`{}` for an account that has none), then its write, the body `make`
/// gives for them. One change of an account's at a time, so a second one
/// starts from the first. When the read fails, or the sign-in `client` was
/// made in has ended, nothing is written.
pub(super) async fn change(
    client: &TeamsClient,
    name: &str,
    make: impl FnOnce(&serde_json::Value) -> Result<serde_json::Value>,
) -> Result<()> {
    let slot = slot(client);
    let _turn = slot.changing.lock().await;
    let still = || {
        anyhow::ensure!(
            crate::auth::session() == client.session(),
            "the sign-in has ended"
        );
        anyhow::Ok(())
    };
    still()?;
    let now = match read(client, true).await {
        Ok(v) => v,
        Err(e) if none_yet(&e) => Arc::new(serde_json::json!({})),
        Err(e) => return Err(e.context(format!("{name} not read, so not written"))),
    };
    let body = make(&now)?;
    still()?;
    write(client, name, &body).await
}

/// Whether a read failed because the account never saved a property (404).
fn none_yet(e: &anyhow::Error) -> bool {
    e.chain()
        .find_map(|c| c.downcast_ref::<HttpError>())
        .is_some_and(|h| h.status == 404)
}

#[cfg(test)]
#[path = "user_props_change_tests.rs"]
mod change_tests;

#[cfg(test)]
#[path = "user_props_refusal_tests.rs"]
mod refusal_tests;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use crate::test_support::{MockServer, Reply};
    use serde_json::json;

    const PROPS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/properties";

    fn reads(server: &MockServer) -> usize {
        server
            .requests()
            .iter()
            .filter(|r| r.method == "GET" && r.url.split('?').next() == Some(PROPS))
            .count()
    }

    /// TASK-0883: start-up's readers of the user properties, together, make
    /// one request; a read within the minute uses it, with what is saved here
    /// meanwhile in it (TASK-1371); after the minute the next one asks again.
    #[tokio::test]
    async fn start_ups_readers_share_one_read_kept_for_a_minute() {
        keep_in_this_test();
        let server = MockServer::start();
        let client = server.sign_in();
        server.on("GET", PROPS, |_| {
            std::thread::sleep(std::time::Duration::from_millis(200));
            Reply::json(
                200,
                json!({
                    "favorites": "{\"19:fav@thread.v2\":1}",
                    "readReceiptsEnabled": "false",
                    "enableChannelsV2": "true"
                }),
            )
        });
        server.json(
            "PUT",
            &format!("{PROPS}?name=readReceiptsEnabled"),
            200,
            json!({}),
        );
        // (As last read: nothing before the first read, and no request.)
        let known = || crate::api::messages::favorites_known(&client);
        assert!(known().is_empty());
        let (favorites, receipts, channels, all, settings) = tokio::join!(
            crate::api::messages::favorites(&client),
            crate::api::messages::read_receipts_enabled(&client),
            crate::api::channels::new_posts_at_bottom(&client),
            crate::api::preferences::all_properties(&client),
            crate::api::preferences::call_accessibility_settings(&client),
        );
        assert_eq!(favorites.unwrap(), ["19:fav@thread.v2"]);
        assert!(!receipts.unwrap());
        assert!(channels.is_ok());
        assert!(all.is_ok() && settings.is_ok());
        assert_eq!(reads(&server), 1);
        // Within the minute: no request.
        crate::api::messages::favorites(&client).await.unwrap();
        assert_eq!(reads(&server), 1);
        // A property saved here is in it.
        crate::api::messages::set_read_receipts_enabled(&client, true)
            .await
            .unwrap();
        let receipts = crate::api::messages::read_receipts_enabled(&client).await;
        assert!(receipts.unwrap());
        assert_eq!(reads(&server), 1);
        // Older than the minute: asked again.
        slot(&client)
            .kept
            .try_lock()
            .unwrap()
            .as_mut()
            .expect("an answer")
            .at = Instant::now()
            .checked_sub(KEPT_FOR + Duration::from_secs(1))
            .unwrap();
        assert_eq!(known(), ["19:fav@thread.v2"], "however old");
        assert_eq!(reads(&server), 1);
        crate::api::messages::favorites(&client).await.unwrap();
        assert_eq!(reads(&server), 2);
    }

    /// An account that never saved a property (404 "UserProperties not
    /// found"): each reader reads it as before, from one request; a server
    /// error isn't kept.
    #[tokio::test]
    async fn no_properties_reads_as_before_and_a_server_error_isnt_kept() {
        keep_in_this_test();
        let server = MockServer::start();
        let client = server.sign_in();
        server.sequence(
            "GET",
            PROPS,
            vec![
                Reply::json(404, json!({"message": "UserProperties not found"})),
                Reply::json(500, json!({})),
            ],
        );
        let all = crate::api::preferences::all_properties(&client)
            .await
            .unwrap();
        assert_eq!(all, json!({}));
        let settings = crate::api::preferences::call_accessibility_settings(&client).await;
        assert!(settings.is_ok(), "{:?}", settings.err());
        assert!(crate::api::messages::favorites(&client).await.is_err());
        assert_eq!(reads(&server), 1);
        // A write: asked again; a server error then isn't kept.
        wrote(
            &client,
            &reqwest::Method::PUT,
            &format!("{PROPS}?name=favorites"),
        );
        let failed = crate::api::preferences::all_properties(&client).await;
        assert!(failed.is_err());
        let failed = crate::api::preferences::all_properties(&client).await;
        assert!(failed.is_err());
        assert_eq!(reads(&server), 3);
    }

    /// Codex on #980: a read answered after a write began fills in only the
    /// names not known yet: receipts read as off stay off, and a value saved
    /// meanwhile stays.
    #[tokio::test]
    async fn a_first_read_under_a_write_still_gives_the_properties_not_known() {
        let server = MockServer::start();
        let client = server.sign_in();
        let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
        let (release, released) = std::sync::mpsc::channel::<()>();
        let entered_tx = Mutex::new(entered_tx);
        let released = Mutex::new(released);
        server.on("GET", PROPS, move |_| {
            let _ = entered_tx.lock().unwrap().send(());
            let _ = released.lock().unwrap().recv();
            Reply::json(
                200,
                json!({ "readReceiptsEnabled": "false", "messageDensity": "comfy" }),
            )
        });
        let write = async {
            while entered.try_recv().is_err() {
                tokio::task::yield_now().await;
            }
            // Another property written while the first read is on its way.
            wrote(
                &client,
                &reqwest::Method::PUT,
                &format!("{PROPS}?name=messageDensity"),
            );
            note_saved(&client, "messageDensity", "compact");
            release.send(()).unwrap();
        };
        let ((), read) = tokio::join!(write, user_properties(&client));
        read.unwrap();
        assert_eq!(
            known(&client, "readReceiptsEnabled").as_deref(),
            Some("false"),
            "receipts off weren't taken from a read answered under a write"
        );
        assert_eq!(
            known(&client, "messageDensity").as_deref(),
            Some("compact"),
            "the value saved meanwhile was overwritten by the older read"
        );
    }

    /// A sign-out forgets them, and a reader of the ended sign-in that asks
    /// only after it (it waited for something else meanwhile) keeps none.
    #[tokio::test]
    async fn a_sign_out_forgets_them_and_a_later_read_of_its_keeps_nothing() {
        keep_in_this_test();
        let server = MockServer::start();
        server.json("GET", PROPS, 200, json!({"readReceiptsEnabled": "false"}));
        let client = server.sign_in();
        let receipts = || known(&client, "readReceiptsEnabled");
        user_properties(&client).await.unwrap();
        assert_eq!((held(), receipts().as_deref()), (1, Some("false")));
        crate::auth::oauth::sign_out_on_this_thread();
        crate::auth::oauth::forget_account_caches();
        assert_eq!(held(), 0, "forgotten at the sign-out");
        user_properties(&client).await.unwrap();
        note_saved(&client, "readReceiptsEnabled", "false");
        assert_eq!((held(), receipts()), (0, None), "read after it");
        assert_eq!(reads(&server), 2);
    }

    #[tokio::test]
    async fn only_a_write_of_a_user_property_counts() {
        let server = MockServer::start();
        let client = server.sign_in();
        let writes = || slot(&client).writes.load(Ordering::SeqCst);
        wrote(
            &client,
            &reqwest::Method::GET,
            &format!("{PROPS}?name=favorites"),
        );
        wrote(
            &client,
            &reqwest::Method::PUT,
            "https://x/v1/users/ME/conversations/19:a/properties?name=x",
        );
        assert_eq!(writes(), 0);
        wrote(
            &client,
            &reqwest::Method::PUT,
            &format!("{PROPS}?name=favorites"),
        );
        assert_eq!(writes(), 1);
    }
}
