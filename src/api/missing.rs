// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Reads the chat service answered 404 for (nothing there yet), or refused
//! for good, by account: asked again only after something here writes
//! there, or a push says it may have changed (TASK-0916).
//!
//! In TASK-0849's re-run (2026-12-19, OST Test 2), opening ten chats read
//! `/v1/users/ME/drafts` ten times, a 404 each time: the account has no
//! drafts. Six of the chats' rcmetadata also answered 404, on every open.
//! Teams 26334 read neither. The `48:` streams' 404s are kept the same way
//! (quick_views, TASK-0893). One chat's read horizons answered 403 on each
//! of its opens, and the open read them again; Teams asked for them in
//! none of its opens of that chat.
//!
//! A 404 is kept only if nothing said the resource may have changed while
//! its read was on its way (Codex on #764: a push that came between the
//! request and its answer).

use super::client::TeamsClient;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// What answered 404.
#[derive(Clone, Copy, Debug)]
pub enum What<'a> {
    /// Your drafts list (scheduled messages, roamed drafts).
    Drafts,
    /// A conversation's reply-chain metadata (saved, followed, reminders).
    RcMetadata(&'a str),
    /// A chat's members' read horizons, refused (403: "You don't have
    /// access to this"): Teams 26334 didn't ask for them in the same chat.
    ReadHorizons(&'a str),
}

impl What<'_> {
    fn name(self) -> String {
        match self {
            What::Drafts => "drafts".to_string(),
            What::RcMetadata(conv) => format!("rcmetadata {conv}"),
            What::ReadHorizons(conv) => format!("horizons {conv}"),
        }
    }
}

/// `{account} {name}` for each read that answered 404.
static MISSING: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// How many times something said each resource may have changed, by name.
static CHANGES: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);

/// How many times something said every conversation's rcmetadata may have
/// changed (a push to Saved, followed threads or reminders: a save, a follow
/// or a reminder on another device, in any chat).
static ALL_RC_CHANGES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Whose reads: the account and, in tests, the test server, so tests that
/// run at once don't share what's missing.
fn account_key(client: &TeamsClient) -> String {
    let k = client.self_mri().unwrap_or_default();
    #[cfg(any(test, feature = "test-support"))]
    if let Some((addr, id)) = crate::auth::token_hosts::test_route::id() {
        return format!("{k}@{addr}#{id}");
    }
    k
}

/// Where `what` stands: taken before its read is sent, and handed to
/// [`found_missing`] with the 404.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked(u64, u64);

pub fn asked(what: What<'_>) -> Asked {
    let own = CHANGES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|m| m.get(&what.name()).copied())
        .unwrap_or(0);
    let all = match what {
        What::RcMetadata(_) => ALL_RC_CHANGES.load(std::sync::atomic::Ordering::SeqCst),
        What::Drafts | What::ReadHorizons(_) => 0,
    };
    Asked(own, all)
}

/// Whether `what` answered 404 for `client`'s account, with nothing since
/// that may have made it.
pub fn known_missing(client: &TeamsClient, what: What<'_>) -> bool {
    let key = format!("{} {}", account_key(client), what.name());
    MISSING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|s| s.contains(&key))
}

/// `what` answered 404 to a read asked at `asked`: kept, unless something
/// said it may have changed meanwhile.
pub fn found_missing(client: &TeamsClient, what: What<'_>, asked_at: Asked) {
    if asked(what) != asked_at {
        return;
    }
    MISSING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .insert(format!("{} {}", account_key(client), what.name()));
}

/// `what` may exist now (a write here, or a push naming it): the next read
/// asks the service, and a read on its way doesn't keep its 404.
pub fn changed(what: What<'_>) {
    let name = what.name();
    *CHANGES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .entry(name.clone())
        .or_insert(0) += 1;
    let tail = format!(" {name}");
    if let Some(set) = MISSING.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        set.retain(|k| !k.ends_with(&tail));
    }
}

/// Every conversation's rcmetadata may exist now (Saved, followed threads
/// or reminders changed: on another device too).
pub fn rcmetadata_may_exist() {
    ALL_RC_CHANGES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if let Some(set) = MISSING.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        set.retain(|k| !k.contains(" rcmetadata "));
    }
}

/// `client` is sending a request other than a read of `url`, or its answer
/// came: a draft written (`/v1/users/ME/drafts…`) or a conversation's
/// reply-chain metadata written (`/conversations/{id}/rcmetadata…`) may
/// make what answered 404. Both times, so a read on its way meanwhile
/// doesn't keep its 404.
pub fn wrote(_client: &TeamsClient, method: &reqwest::Method, url: &str) {
    if method == reqwest::Method::GET {
        return;
    }
    let path = url.split('?').next().unwrap_or_default();
    if path.contains("/v1/users/ME/drafts") {
        changed(What::Drafts);
    }
    if path.contains("/rcmetadata")
        && let Some(rest) = path.split("/conversations/").nth(1)
    {
        let conv = crate::text::percent_decode(rest.split('/').next().unwrap_or_default());
        if !conv.is_empty() {
            changed(What::RcMetadata(&conv));
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_change_meanwhile_outdates_a_404() {
        let conv = "19:missing-unit0916@thread.v2";
        let before = asked(What::RcMetadata(conv));
        changed(What::RcMetadata(conv));
        assert_ne!(asked(What::RcMetadata(conv)), before);
        // Another conversation's change doesn't.
        let other = asked(What::RcMetadata("19:missing-unit0916-b@thread.v2"));
        changed(What::RcMetadata(conv));
        assert_eq!(
            asked(What::RcMetadata("19:missing-unit0916-b@thread.v2")),
            other
        );
        // Saved, followed threads or reminders changed: every one's.
        rcmetadata_may_exist();
        assert_ne!(
            asked(What::RcMetadata("19:missing-unit0916-b@thread.v2")),
            other
        );
    }
}
