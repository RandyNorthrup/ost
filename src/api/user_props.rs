// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The signed-in user's properties (`GET /v1/users/ME/properties`), read
//! once for everyone asking and kept for a minute (TASK-0883).
//!
//! OST read them once per reader (favorites, settings, call accessibility,
//! reactions, teams order, read receipts, the channels layout), several
//! times at start and again with every chat list read; that endpoint drew
//! TASK-0849's only 429 (Retry-After 180 s), which holds back every chat
//! request ([`super::client::chat_gate`]). Teams' start-up reads it 0 times.
//! Readers asking while a read is on its way wait for it and share its
//! answer, and a read within [`KEPT_FOR`] of it uses it too.
//!
//! - A change written here (`chat_request` of `…/users/ME/properties?
//!   name=…`) makes the next read ask again ([`wrote`]).
//! - What OST writes back whole after merging a change into it (personal
//!   settings, call accessibility, Settings' JSON properties) starts from
//!   [`user_properties_fresh`], never from the kept answer, so a change
//!   made in Teams meanwhile isn't written over.
//! - The kept answer is the account's, in its tenant and sign-in session:
//!   another account or a new sign-in reads again, and signing out forgets
//!   every answer ([`forget_all`]); so does the chat list's Retry.
//! - Only the service's "no properties yet" (404) is kept like an answer; a
//!   failure (throttle, server error, refusal, no connection) reaches the
//!   readers that waited for that read, once, and the next reader asks
//!   again.
//!
//! A change made in Teams shows in OST at the latest a minute later, with
//! the next read of the chat list (before: with the next read).

use super::client::{HttpError, TeamsClient};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long a read's answer is used.
pub const KEPT_FOR: Duration = Duration::from_secs(60);

/// A read's answer: the properties, the service's "none yet" (status, URL,
/// body), or a failure for the readers who waited for it.
#[derive(Clone)]
enum Answer {
    Props(Arc<serde_json::Value>),
    Refused(u16, String, String, Option<Duration>),
    Failed(String),
}

impl Answer {
    fn of(read: &Result<Arc<serde_json::Value>>) -> Answer {
        match read {
            Ok(v) => Answer::Props(v.clone()),
            Err(e) => match e.chain().find_map(|c| c.downcast_ref::<HttpError>()) {
                Some(h) => Answer::Refused(h.status, h.url.clone(), h.body.clone(), h.retry_after),
                None => Answer::Failed(format!("{e:#}")),
            },
        }
    }

    /// Whether later readers may use it: the properties, or an account's
    /// "UserProperties not found" (it has saved none yet).
    fn lasting(&self) -> bool {
        match self {
            Answer::Props(_) => true,
            Answer::Refused(status, ..) => *status == 404,
            Answer::Failed(_) => false,
        }
    }

    fn into_result(self) -> Result<Arc<serde_json::Value>> {
        match self {
            Answer::Props(v) => Ok(v),
            Answer::Refused(status, url, body, retry_after) => Err(anyhow::Error::new(HttpError {
                status,
                url,
                body,
                retry_after,
            })),
            Answer::Failed(e) => Err(anyhow::anyhow!(e)),
        }
    }
}

/// The last answer: when it came, and the write count it was asked under.
struct Kept {
    at: Instant,
    writes: u64,
    answer: Answer,
}

/// One account's properties: its writes begun or ended so far ([`wrote`]),
/// and the last answer (its lock held while a read is on its way, so the
/// readers asking meanwhile wait for it).
#[derive(Default)]
struct Slot {
    writes: AtomicU64,
    kept: tokio::sync::Mutex<Option<Kept>>,
}

static SLOTS: Mutex<Option<HashMap<String, Arc<Slot>>>> = Mutex::new(None);

/// Whose properties: the sign-in session, the tenant, the account and the
/// URL (and, in tests, the test server, so tests at once don't share an
/// answer).
fn key(client: &TeamsClient, url: &str) -> String {
    let account = format!(
        "{} {} {url}",
        client.tenant_id().unwrap_or_default(),
        client.self_mri().unwrap_or_default()
    );
    // (A test's server stands for its session: another test signing out
    // meanwhile doesn't change it.)
    #[cfg(any(test, feature = "test-support"))]
    if let Some(route) = test_route() {
        return format!("{account}{route}");
    }
    format!("{} {account}", crate::auth::session())
}

/// `@{server}#{route}` in a test with its own mock server.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
fn test_route() -> Option<String> {
    crate::auth::token_hosts::test_route::id().map(|(addr, id)| format!("@{addr}#{id}"))
}

fn properties_url(client: &TeamsClient) -> String {
    format!("{}/v1/users/ME/properties", client.chat_service_url())
}

fn slot(client: &TeamsClient) -> Arc<Slot> {
    SLOTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .entry(key(client, &properties_url(client)))
        .or_default()
        .clone()
}

/// Forget every kept answer: signing out, and the chat list's Retry
/// (a read on its way still answers the readers waiting for it).
pub fn forget_all() {
    let mut slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
    // (In a test, only its own: tests side by side keep theirs.)
    #[cfg(any(test, feature = "test-support"))]
    if let Some(map) = slots.as_mut() {
        let route = test_route();
        map.retain(|k, _| match &route {
            Some(r) => !k.ends_with(r.as_str()),
            None => k.contains('@'),
        });
        return;
    }
    *slots = None;
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// Whether a test keeps answers (`keep_in_this_test`): the tests that
    /// change a mock's properties between reads read them each time.
    static KEEP_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether an answer is used again: always, but in a test with its own mock
/// server that didn't ask for it (readers asking at once still share one).
fn keeping() -> bool {
    #[cfg(any(test, feature = "test-support"))]
    if crate::auth::token_hosts::test_route::id().is_some() {
        return KEEP_IN_TEST.with(|k| k.get());
    }
    true
}

/// This test's reads keep their answers, as the app's do.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn keep_in_this_test() {
    KEEP_IN_TEST.with(|k| k.set(true));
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

/// One request for the properties.
async fn read(client: &TeamsClient) -> Result<Arc<serde_json::Value>> {
    let v: serde_json::Value = client
        .chat_get(&properties_url(client))
        .await?
        .json()
        .await
        .context("User properties reply")?;
    Ok(Arc::new(v))
}

/// The user's properties as the chat service has them, shared and kept for
/// [`KEPT_FOR`].
pub async fn user_properties(client: &TeamsClient) -> Result<Arc<serde_json::Value>> {
    let slot = slot(client);
    let asked = Instant::now();
    let mut kept = slot.kept.lock().await;
    let writes = slot.writes.load(Ordering::SeqCst);
    // (An answer that came while this reader waited, whatever it was; a
    // lasting one within the minute, in a test that keeps answers.)
    if let Some(k) = kept.as_ref()
        && k.writes == writes
        && (k.at >= asked || (k.answer.lasting() && k.at.elapsed() < KEPT_FOR && keeping()))
    {
        tracing::debug!("user properties shared");
        return k.answer.clone().into_result();
    }
    tracing::debug!("user properties read");
    let read = read(client).await;
    *kept = Some(Kept {
        at: Instant::now(),
        writes,
        answer: Answer::of(&read),
    });
    read
}

/// The properties read now, for what is merged and written back whole: never
/// the kept answer, nor one asked for before this call (the answer is kept
/// for the readers after it).
pub async fn user_properties_fresh(client: &TeamsClient) -> Result<Arc<serde_json::Value>> {
    let slot = slot(client);
    let mut kept = slot.kept.lock().await;
    let writes = slot.writes.load(Ordering::SeqCst);
    tracing::debug!("user properties read afresh");
    let read = read(client).await;
    *kept = Some(Kept {
        at: Instant::now(),
        writes,
        answer: Answer::of(&read),
    });
    read
}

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
    /// one request; a read within the minute uses it; a write here makes the
    /// next read ask again, and so does the minute passing.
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
                    "enableChannelsV2": "true",
                    "teamsOrder": "[]"
                }),
            )
        });
        server.json(
            "PUT",
            &format!("{PROPS}?name=readReceiptsEnabled"),
            200,
            json!({}),
        );
        let (favorites, receipts, channels, all, settings, personal, reactions) = tokio::join!(
            crate::api::messages::favorites(&client),
            crate::api::messages::read_receipts_enabled(&client),
            crate::api::channels::new_posts_at_bottom(&client),
            crate::api::preferences::all_properties(&client),
            crate::api::preferences::call_accessibility_settings(&client),
            crate::api::preferences::personal_settings(&client),
            crate::api::emoticons::reaction_prefs(&client),
        );
        assert_eq!(favorites.unwrap(), ["19:fav@thread.v2"]);
        assert!(!receipts.unwrap());
        assert!(channels.is_ok());
        assert!(all.is_ok() && settings.is_ok() && personal.is_ok());
        let _ = reactions;
        assert_eq!(reads(&server), 1, "the start's readers share one read");
        // Within the minute: no request.
        crate::api::messages::favorites(&client).await.unwrap();
        assert_eq!(reads(&server), 1);
        // A property written here: the next read asks again.
        crate::api::messages::set_read_receipts_enabled(&client, true)
            .await
            .unwrap();
        crate::api::messages::favorites(&client).await.unwrap();
        assert_eq!(reads(&server), 2);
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
        crate::api::messages::favorites(&client).await.unwrap();
        assert_eq!(reads(&server), 3);
    }

    /// The value a PUT of `?name={name}` wrote, its JSON string parsed.
    fn written(server: &MockServer, name: &str) -> serde_json::Value {
        let r = server
            .requests()
            .into_iter()
            .rfind(|r| r.method == "PUT" && r.url.ends_with(&format!("?name={name}")))
            .unwrap_or_else(|| panic!("no PUT of {name}"));
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        serde_json::from_str(body[name].as_str().unwrap()).unwrap()
    }

    /// What is merged and written back whole starts from the service's
    /// properties now, not the kept ones: a setting changed in Teams after
    /// OST kept its answer stays in what OST writes (personal settings,
    /// call accessibility, a Settings JSON property).
    #[tokio::test]
    async fn a_merged_write_starts_from_a_fresh_read_not_the_kept_answer() {
        keep_in_this_test();
        let server = MockServer::start();
        let client = server.sign_in();
        let old = json!({
            "favorites": "{\"19:old@thread.v2\":1}",
            "userPersonalSettings": "{\"chatSettings\":{\"mruChatHeaderCallOption\":\"VOICE_CALL\"}}",
            "keyboardShortcutsSettings": "{\"shortcutProfile\":\"Teams\"}"
        });
        // Changed in Teams since: a new favorite and a setting in each.
        let newer = json!({
            "favorites": "{\"19:old@thread.v2\":1,\"19:new@thread.v2\":2}",
            "userPersonalSettings": "{\"chatSettings\":{\"mruChatHeaderCallOption\":\"VOICE_CALL\"},\"fromTeams\":{\"set\":true}}",
            "callAccessibilitySettings": "{\"profanityFilterEnabled\":true}",
            "keyboardShortcutsSettings": "{\"shortcutProfile\":\"Teams\",\"customShortcuts\":{\"fromTeams\":1}}"
        });
        server.sequence(
            "GET",
            PROPS,
            vec![Reply::json(200, old), Reply::json(200, newer)],
        );
        server.json("PUT", &format!("{PROPS}?name="), 200, json!({}));
        // OST keeps the old answer (start-up's readers).
        assert_eq!(
            crate::api::messages::favorites(&client).await.unwrap(),
            ["19:old@thread.v2"]
        );
        crate::api::preferences::personal_settings(&client)
            .await
            .unwrap();
        crate::api::preferences::call_accessibility_settings(&client)
            .await
            .unwrap();
        assert_eq!(reads(&server), 1);
        // The header's call choice changed in OST.
        crate::api::preferences::update_personal_settings(
            &client,
            &crate::api::preferences::header_call_patch(true),
        )
        .await
        .unwrap();
        let personal = written(&server, "userPersonalSettings");
        assert_eq!(personal["fromTeams"], json!({ "set": true }), "{personal}");
        assert_eq!(
            personal["chatSettings"]["mruChatHeaderCallOption"],
            "VIDEO_CALL"
        );
        assert_eq!(reads(&server), 2, "the write read afresh");
        // The next read (after a write) has the favorite added in Teams.
        assert_eq!(
            crate::api::messages::favorites(&client).await.unwrap(),
            ["19:old@thread.v2", "19:new@thread.v2"]
        );
        // Call accessibility (its own writer) and a Settings JSON property.
        crate::api::preferences::update_call_accessibility_settings(
            &client,
            &json!({ "startCaptionsAutomatically": true }),
        )
        .await
        .unwrap();
        let calls = written(&server, "callAccessibilitySettings");
        assert_eq!(calls["profanityFilterEnabled"], true, "{calls}");
        assert_eq!(calls["startCaptionsAutomatically"], true);
        crate::api::preferences::set_property(
            &client,
            "keyboardShortcutsSettings",
            &json!({ "shortcutProfile": "Windows" }),
        )
        .await
        .unwrap();
        let keys = written(&server, "keyboardShortcutsSettings");
        assert_eq!(keys["customShortcuts"], json!({ "fromTeams": 1 }), "{keys}");
        assert_eq!(keys["shortcutProfile"], "Windows");
    }

    /// Another account, or the same one after signing out and in again,
    /// doesn't get the kept answer.
    #[tokio::test]
    async fn the_kept_answer_is_the_accounts_and_goes_with_signing_out() {
        keep_in_this_test();
        let server = MockServer::start();
        let client = server.sign_in();
        server.json(
            "GET",
            PROPS,
            200,
            json!({ "favorites": "{\"19:a@thread.v2\":1}" }),
        );
        crate::api::messages::favorites(&client).await.unwrap();
        crate::api::messages::favorites(&client).await.unwrap();
        assert_eq!(reads(&server), 1);
        // Another account (another MRI and tenant) on the same server.
        let mut config = crate::test_support::signed_in_config();
        config.set_identity(crate::identity::AccountIdentity::work(
            "00000000-0000-0000-0000-0000000000b2",
            Some("00000000-0000-0000-0000-0000000000c3".into()),
            Some("Other User".into()),
            Some("other.user@example.test".into()),
        ));
        let other = server.sign_in_with(config);
        assert_ne!(key(&client, PROPS), key(&other, PROPS));
        assert_ne!(client.tenant_id(), other.tenant_id());
        crate::api::messages::favorites(&other).await.unwrap();
        assert_eq!(reads(&server), 2);
        crate::api::messages::favorites(&other).await.unwrap();
        assert_eq!(reads(&server), 2);
        // Signed out (as `auth::sign_out` does): forgotten.
        forget_all();
        crate::api::messages::favorites(&client).await.unwrap();
        assert_eq!(reads(&server), 3);
    }

    /// A failed read reaches every reader that waited for it, from one
    /// request, and isn't kept: the next reader asks again. An account with
    /// no properties yet (404) is kept like an answer.
    #[tokio::test]
    async fn a_failure_is_shared_by_its_waiters_and_not_kept() {
        keep_in_this_test();
        let server = MockServer::start();
        let client = server.sign_in();
        let mut replies = vec![];
        for status in [429, 500] {
            replies.push(Reply::json(status, json!({ "message": "no" })));
        }
        replies.push(Reply::json(
            404,
            json!({"message": "UserProperties not found"}),
        ));
        let replies = std::sync::Mutex::new(replies.into_iter());
        server.on("GET", PROPS, move |_| {
            std::thread::sleep(std::time::Duration::from_millis(200));
            replies
                .lock()
                .unwrap()
                .next()
                .unwrap_or_else(|| Reply::json(500, json!({})))
        });
        // A throttle: five readers at once, one request, five errors.
        let (a, b, c, d, e) = tokio::join!(
            crate::api::messages::favorites(&client),
            crate::api::messages::read_receipts_enabled(&client),
            crate::api::channels::new_posts_at_bottom(&client),
            crate::api::preferences::personal_settings(&client),
            crate::api::messages::favorites(&client),
        );
        assert!(a.is_err() && b.is_err() && c.is_err() && d.is_err() && e.is_err());
        assert_eq!(reads(&server), 1);
        let held = a.unwrap_err();
        assert_eq!(
            held.chain()
                .find_map(|c| c.downcast_ref::<HttpError>())
                .map(|h| h.status),
            Some(429)
        );
        // Not kept: asked again (a server error, not kept either).
        assert!(crate::api::messages::favorites(&client).await.is_err());
        assert_eq!(reads(&server), 2);
        // None saved yet: Settings' defaults, kept.
        let all = crate::api::preferences::all_properties(&client)
            .await
            .unwrap();
        assert_eq!(all, json!({}));
        let settings = crate::api::preferences::call_accessibility_settings(&client).await;
        assert!(settings.is_ok(), "{:?}", settings.err());
        assert_eq!(reads(&server), 3);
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
