// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The account this process's window was loaded for (TASK-1205).
//!
//! Another account's sign-in only ever restarts the desktop (TASK-1153), so
//! no request of its process is right with that account's tokens. But a
//! request takes whatever sign-in is stored at that moment: work begun for
//! the account before, whose client is made or token minted after the new
//! sign-in was stored, would go out as the new account. So the desktop
//! records here the account it loads for, and the places that take a
//! sign-in for a request read it through [`Config::of_window`], which
//! refuses one that is surely another account's: a client
//! ([`crate::api::client::TeamsClient::new`]), a minted or brokered token
//! and a refresh ([`crate::auth::oauth`]). An account that can't be told,
//! or none recorded, goes as before; but where the first load couldn't
//! tell its own, one stored by another sign-in since counts as another's,
//! for which the desktop restarts too (TASK-1322).
//!
//! The command line tool and the terminal UI record nothing, so nothing is
//! refused there. A sign-in itself is never refused: it takes its tokens
//! from its own code, not from the sign-in stored.

use crate::config::Config;
use std::sync::{Arc, Mutex, OnceLock};

/// What the window's first load recorded.
#[derive(Debug, Clone)]
struct Loaded {
    /// The account's object ID (lower case), None when it wasn't known.
    oid: Option<String>,
    /// The sign-in ([`crate::auth::sign_in`]) it loaded in: its silent
    /// renewal keeps the number.
    sign_in: u64,
}

impl Loaded {
    /// Whether `now`, known and stored in `sign_in`, is another account: not
    /// the same one, or, where the load didn't know its own, one of another
    /// sign-in. (`sign_in` is only asked for then: a sign-in being saved
    /// holds it, and the window's thread checks here too.)
    fn another(&self, now: &str, sign_in: impl FnOnce() -> u64) -> bool {
        match &self.oid {
            Some(was) => was != now,
            None => self.sign_in != sign_in(),
        }
    }
}

/// None before anything was loaded.
type Shown = Option<Loaded>;

static SHOWN_FOR: Mutex<Shown> = Mutex::new(None);

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The record of a test thread with a sign-in of its own: tests sign
    /// different accounts in on many threads at once.
    static SHOWN_HERE: std::cell::RefCell<Shown> = const { std::cell::RefCell::new(None) };
}

fn with_shown<T>(f: impl FnOnce(&mut Shown) -> T) -> T {
    #[cfg(any(test, feature = "test-support"))]
    if crate::config::test_config::isolated() {
        return SHOWN_HERE.with(|s| f(&mut s.borrow_mut()));
    }
    f(&mut SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()))
}

fn normal(oid: Option<&str>) -> Option<String> {
    oid.map(|o| o.trim().to_ascii_lowercase())
        .filter(|o| !o.is_empty())
}

/// A load begins with `now` stored (its object ID), in `sign_in`
/// ([`crate::auth::sign_in`]): asked and recorded in one step. False, and
/// nothing recorded, when it is another account than the one recorded
/// ([`Loaded::another`]): the caller restarts instead of loading. `now` not
/// known (the config unreadable for a moment) keeps the record.
pub fn load_begins(now: Option<&str>, sign_in: u64) -> bool {
    let oid = normal(now);
    with_shown(|shown| {
        match (shown.as_ref(), oid.as_ref()) {
            (Some(was), Some(now)) if was.another(now, || sign_in) => return false,
            (Some(_), None) => return true,
            _ => {}
        }
        *shown = Some(Loaded { oid, sign_in });
        true
    })
}

/// The record: None before anything was loaded, then the account's object
/// ID when it was known.
pub fn shown() -> Option<Option<String>> {
    with_shown(|shown| shown.as_ref().map(|s| s.oid.clone()))
}

/// Whether `now`, known and stored in `sign_in`, is the account of a first
/// load that couldn't tell it: the same sign-in still, renewed at most.
pub fn first_loads_own(now: Option<&str>, sign_in: u64) -> bool {
    normal(now).is_some()
        && with_shown(|shown| {
            shown
                .as_ref()
                .is_some_and(|s| s.oid.is_none() && s.sign_in == sign_in)
        })
}

/// Whether `stored`, the account stored now, is surely another than the one
/// recorded ([`Loaded::another`]); not when it isn't known.
fn surely_another(stored: Option<&str>) -> bool {
    let (Some(shown), Some(stored)) = (with_shown(|s| s.clone()), normal(stored)) else {
        return false;
    };
    shown.another(&stored, crate::auth::sign_in)
}

/// Whether the sign-in stored now is surely another account's than the one
/// the window was loaded for.
pub fn another_is_stored() -> bool {
    let stored = Config::shared().ok().and_then(|c| c.object_id());
    surely_another(stored.as_deref())
}

/// A request wasn't made: the sign-in stored is another account's than the
/// one its window was loaded for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("Another account signed in here: OST is restarting for it")]
pub struct AnotherAccount;

/// What the desktop does when a request is refused ([`on_refused`]).
static ON_REFUSED: OnceLock<fn()> = OnceLock::new();

/// Has `f` called at every refused request, on its thread, before its
/// error is returned (once per process; the desktop restarts).
pub fn on_refused(f: fn()) {
    let _ = ON_REFUSED.set(f);
}

/// `config`, just read, for a request of this process's window: refused
/// when it is surely another account's.
pub(crate) fn checked(config: Arc<Config>) -> Result<Arc<Config>, AnotherAccount> {
    if !surely_another(config.object_id().as_deref()) {
        return Ok(config);
    }
    tracing::info!("a request refused: another account's sign-in is stored than the window's");
    if let Some(f) = ON_REFUSED.get() {
        f();
    }
    Err(AnotherAccount)
}

/// Tests: nothing loaded yet.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub fn forget_for_tests() {
    with_shown(|shown| *shown = None);
}

/// Tests: the record of this thread goes with its test sign-in.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn forget_this_threads() {
    SHOWN_HERE.with(|s| *s.borrow_mut() = None);
}

#[cfg(test)]
#[path = "pin_tests.rs"]
mod tests;
