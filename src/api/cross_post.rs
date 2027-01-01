// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Posts for several channels that didn't reach each of them (TASK-1335).
//!
//! The service answers such a post, and its edit, with the channels it
//! didn't bring it to: `failedChannelIds`, each with its HTTP status. Teams
//! keeps that with your own copy of the post and says it there, with Retry
//! while one of the statuses may pass, and Cancel, which only takes the
//! words away (read in Teams 26334's code on 2026-12-28, not seen in it).
//! It's kept in the profile's state folder, so a quit doesn't lose it, and
//! goes at sign-out and when another account signs in here.

use super::client::TeamsClient;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, MutexGuard};

/// A post, or its edit, that some of its channels didn't get.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Missed {
    /// The post's own channel, and its id there: the copy that says it.
    pub channel: String,
    pub post: String,
    /// An edit didn't reach them; else the post itself.
    pub edit: bool,
    /// The channels it didn't reach.
    pub channels: Vec<String>,
    /// Those of them the edit took the post out of.
    pub taken_out: Vec<String>,
    /// Asking again may help.
    pub can_retry: bool,
    /// Asked again just now: nothing is said until the answer.
    #[serde(skip)]
    pub retrying: bool,
}

#[derive(Default)]
struct Store {
    path: Option<PathBuf>,
    loaded: bool,
    /// By the cross-post's id.
    missed: BTreeMap<String, Missed>,
    /// Moved on by [`clear`]: an answer that comes after it isn't kept.
    account: u64,
}

static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Default::default);
static CHANGED: LazyLock<tokio::sync::watch::Sender<u64>> =
    LazyLock::new(|| tokio::sync::watch::channel(0).0);

fn lock() -> MutexGuard<'static, Store> {
    STORE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Told of each change of what [`all`] gives.
pub fn changes() -> tokio::sync::watch::Receiver<u64> {
    CHANGED.subscribe()
}

fn changed(s: MutexGuard<'_, Store>) {
    save(&s);
    drop(s);
    CHANGED.send_modify(|n| *n += 1);
}

/// Where this profile keeps them (`None`: in memory only), read once.
pub fn open(path: Option<PathBuf>) {
    let mut s = lock();
    if s.loaded {
        return;
    }
    s.loaded = true;
    let kept: BTreeMap<String, Missed> = path
        .as_deref()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    for (id, m) in kept {
        s.missed.entry(id).or_insert(m);
    }
    s.path = path;
    changed(s);
}

fn save(s: &Store) {
    let Some(path) = &s.path else { return };
    let saved = if s.missed.is_empty() {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        serde_json::to_vec(&s.missed)
            .map_err(std::io::Error::other)
            .and_then(|b| crate::private_fs::write_private(path, &b))
    };
    if let Err(e) = saved {
        tracing::warn!("missed channels not saved: {e}");
    }
}

/// The account's are forgotten, in memory and on disk (sign-out, another
/// account's sign-in).
pub fn clear() {
    let mut s = lock();
    s.missed.clear();
    s.account += 1;
    changed(s);
}

/// What there is to say, by the cross-post's id.
pub fn all() -> BTreeMap<String, Missed> {
    lock().missed.clone()
}

/// Cancel: the post no longer says it. Nothing is asked of the service.
pub fn dismiss(id: &str) {
    let mut s = lock();
    if s.missed.remove(id).is_some() {
        changed(s);
    }
}

/// Whose answers are kept now: read before a request, for [`answered`].
pub(super) fn account() -> u64 {
    lock().account
}

/// The statuses after which Teams offers Retry (its 93789 `IE`).
const MAY_PASS: [u64; 5] = [408, 409, 412, 429, 500];

/// The channels an answer names as not reached, and whether asking again
/// may help.
fn missed_in(answer: &serde_json::Value) -> Option<(Vec<String>, bool)> {
    let failed = answer.get("failedChannelIds")?.as_object()?;
    if failed.is_empty() {
        return None;
    }
    let may_pass = |s: &serde_json::Value| s.as_u64().is_some_and(|s| MAY_PASS.contains(&s));
    Some((
        failed.keys().cloned().collect(),
        failed.values().any(may_pass),
    ))
}

/// The service's `answer` about the cross-post `id`, whose own copy is
/// `post` in `channel`: what it missed is kept, or, when it reached all of
/// its channels, what was said of it before is over. `edit`: it was an edit,
/// for these channels.
pub(super) fn answered(
    account: u64,
    id: &str,
    (channel, post): (&str, &str),
    edit: Option<&[String]>,
    answer: &serde_json::Value,
) {
    let mut s = lock();
    if s.account != account || id.is_empty() {
        return;
    }
    let before = s.missed.remove(id);
    if let Some((channels, can_retry)) = missed_in(answer) {
        tracing::warn!(
            "a post for several channels didn't reach {} of them",
            channels.len()
        );
        let mut taken_out = channels.clone();
        taken_out.retain(|c| edit.is_some_and(|to| !to.contains(c)));
        s.missed.insert(
            id.to_string(),
            Missed {
                channel: channel.to_string(),
                post: post.to_string(),
                edit: edit.is_some(),
                channels,
                taken_out,
                can_retry,
                retrying: false,
            },
        );
    } else if before.is_none() {
        return;
    }
    changed(s);
}

/// Retry, as Teams does it: a post is asked for again by its cross-post
/// (`POST …/users/me/crossposts/{id}`, which knows what it missed); an edit
/// is saved again, as the post is now, to all of its channels. The service's
/// list of them has only those that have the post, and Teams asks for no
/// more; here one the edit added and missed is asked for too, and one it
/// took out and missed is taken out again. A retry that fails leaves what
/// was said, Retry with it. One at a time.
pub async fn retry(client: &TeamsClient, id: &str) -> Result<()> {
    let (account, m) = {
        let mut s = lock();
        let account = s.account;
        let m = s.missed.get_mut(id).context("Nothing to retry")?;
        if m.retrying {
            return Ok(());
        }
        m.retrying = true;
        let m = m.clone();
        changed(s);
        (account, m)
    };
    let tried = if m.edit {
        super::messages::save_post_again(client, id, &m).await
    } else {
        super::messages::retry_cross_post(client, id)
            .await
            .map(|v| answered(account, id, (&m.channel, &m.post), None, &v))
    };
    // (Its answer has replaced or removed it; else it's as it was.)
    let mut s = lock();
    if s.account == account
        && let Some(m) = s.missed.get_mut(id).filter(|m| m.retrying)
    {
        m.retrying = false;
        m.can_retry = true;
        changed(s);
    }
    tried
}

#[cfg(test)]
#[path = "cross_post_tests.rs"]
mod tests;
