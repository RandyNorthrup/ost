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
use std::collections::HashMap;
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

/// What answered 404 (or 403), and what may have changed since, under one
/// lock: a 404 is kept only if nothing changed while its read was on its way,
/// checked and kept at once (Codex on #800: a change between the check and
/// the keep left a stale 404 kept).
#[derive(Default)]
struct State {
    /// `{account} {name}` for each read that answered 404, and when.
    missing: HashMap<String, std::time::Instant>,
    /// How many times something said each resource may have changed.
    changes: HashMap<String, u64>,
    /// How many times every conversation's rcmetadata may have changed (a
    /// push to Saved, followed threads or reminders: a save, a follow or a
    /// reminder on another device, in any chat).
    all_rc: u64,
    /// How many times everything kept was let go (pushes lost).
    epoch: u64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    f(STATE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default))
}

/// How long a 404 is kept at most: a change whose push was lost and not
/// reported still shows within this (Codex on #800). Teams keeps its own
/// store and reads none of these on an open.
const KEPT_FOR: std::time::Duration = std::time::Duration::from_secs(10 * 60);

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
pub struct Asked(u64, u64, u64);

fn asked_in(s: &State, what: What<'_>) -> Asked {
    let own = s.changes.get(&what.name()).copied().unwrap_or(0);
    let all = match what {
        What::RcMetadata(_) => s.all_rc,
        What::Drafts | What::ReadHorizons(_) => 0,
    };
    Asked(own, all, s.epoch)
}

pub fn asked(what: What<'_>) -> Asked {
    with(|s| asked_in(s, what))
}

/// Whether `what` answered 404 for `client`'s account, with nothing since
/// that may have made it, and not longer ago than [`KEPT_FOR`].
pub fn known_missing(client: &TeamsClient, what: What<'_>) -> bool {
    let key = format!("{} {}", account_key(client), what.name());
    with(|s| {
        s.missing
            .get(&key)
            .is_some_and(|at| at.elapsed() < KEPT_FOR)
    })
}

/// `what` answered 404 to a read asked at `asked`: kept, unless something
/// said it may have changed meanwhile.
pub fn found_missing(client: &TeamsClient, what: What<'_>, asked_at: Asked) {
    let key = format!("{} {}", account_key(client), what.name());
    with(|s| {
        if asked_in(s, what) == asked_at {
            s.missing.insert(key, std::time::Instant::now());
        }
    });
}

/// `what` may exist now (a write here, or a push naming it): the next read
/// asks the service, and a read on its way doesn't keep its 404.
pub fn changed(what: What<'_>) {
    let name = what.name();
    let tail = format!(" {name}");
    with(|s| {
        *s.changes.entry(name).or_insert(0) += 1;
        s.missing.retain(|k, _| !k.ends_with(&tail));
    });
}

/// Every conversation's rcmetadata may exist now (Saved, followed threads
/// or reminders changed: on another device too).
pub fn rcmetadata_may_exist() {
    with(|s| {
        s.all_rc += 1;
        s.missing.retain(|k, _| !k.contains(" rcmetadata "));
    });
}

/// Pushes were lost (the push channel's own loss report, or the app fell
/// behind its pushes): whatever they would have said may have changed, so
/// nothing kept stands, and no read on its way keeps its 404 (Codex on
/// #800).
pub fn forget_all() {
    with(|s| {
        s.epoch += 1;
        s.missing.clear();
    });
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
        // Pushes lost: everything's.
        let drafts = asked(What::Drafts);
        forget_all();
        assert_ne!(asked(What::Drafts), drafts);
    }
}
