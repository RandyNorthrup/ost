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
//!
//! A silent renewal isn't a sign-in: nobody chose an account. It is for the
//! one account it renews ([`Renewed`]), and an answer for another is refused
//! before anything of it is stored ([`crate::auth::oauth::begin_renewal`]).

use crate::config::Config;
use crate::identity::AccountIdentity;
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

/// The accounts this process knows of besides the one stored.
struct Known {
    shown: Shown,
    /// The one whose sign-in ended last because its refresh token was
    /// refused, until the next sign-in or a sign-out ([`ended`]).
    ended: Option<Renewed>,
}

impl Known {
    const NOBODY: Known = Known {
        shown: None,
        ended: None,
    };
}

static KNOWN: Mutex<Known> = Mutex::new(Known::NOBODY);

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The record of a test thread with a sign-in of its own: tests sign
    /// different accounts in on many threads at once.
    static KNOWN_HERE: std::cell::RefCell<Known> = const { std::cell::RefCell::new(Known::NOBODY) };
}

fn with_known<T>(f: impl FnOnce(&mut Known) -> T) -> T {
    #[cfg(any(test, feature = "test-support"))]
    if crate::config::test_config::isolated() {
        return KNOWN_HERE.with(|k| f(&mut k.borrow_mut()));
    }
    f(&mut KNOWN.lock().unwrap_or_else(|e| e.into_inner()))
}

fn with_shown<T>(f: impl FnOnce(&mut Shown) -> T) -> T {
    with_known(|k| f(&mut k.shown))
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

/// The account a silent renewal is for: whom it asks Microsoft for, and
/// whom an answer must be of. (No Debug: it names a person.)
#[derive(Clone)]
pub(crate) struct Renewed {
    /// Its object ID (lower case).
    oid: String,
    /// Its tenant (lower case), when known; a personal account has none.
    tenant: Option<String>,
    /// Its sign-in name, when known: the sign-in's `login_hint`.
    pub(crate) upn: Option<String>,
}

impl Renewed {
    /// `config`'s account; None when it can't be told.
    fn of(config: &Config) -> Option<Self> {
        Some(Self {
            oid: normal(config.object_id().as_deref())?,
            tenant: normal(config.tenant_id().as_deref()),
            upn: config.user_principal_name(),
        })
    }

    /// Whether `now` is surely another account: another object ID, or the
    /// same one in another tenant. Not when it isn't known.
    pub(crate) fn another(&self, now: Option<&AccountIdentity>) -> bool {
        let Some(oid) = now.and_then(|n| normal(Some(&n.object_id))) else {
            return false;
        };
        let tenant = normal(now.and_then(|n| n.tenant_id.as_deref()));
        oid != self.oid || matches!((&self.tenant, &tenant), (Some(was), Some(now)) if was != now)
    }
}

/// `config`'s sign-in ends because its refresh token was refused. Its
/// identity goes with its tokens, and a silent renewal follows
/// ([`renewed`]). An end of nothing stored keeps the one before.
pub(crate) fn ended(config: &Config) {
    if let Some(account) = Renewed::of(config) {
        with_known(|k| k.ended = Some(account));
    }
}

/// A sign-in was stored, or the user signed out: nobody is waiting for a
/// renewal of what ended before.
pub(crate) fn forget_ended() {
    with_known(|k| k.ended = None);
}

/// Whom a silent renewal is for now: the account `stored`; with none, the
/// one whose refresh token was just refused; else the window's, of which
/// only the object ID is known. None when none of them can be told.
pub(crate) fn renewed(stored: &Config) -> Option<Renewed> {
    Renewed::of(stored).or_else(|| {
        with_known(|k| {
            let window = || {
                let oid = k.shown.as_ref()?.oid.clone()?;
                Some(Renewed {
                    oid,
                    tenant: None,
                    upn: None,
                })
            };
            k.ended.clone().or_else(window)
        })
    })
}

/// Tests: nothing loaded yet.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub fn forget_for_tests() {
    with_known(|k| *k = Known::NOBODY);
}

/// Tests: the record of this thread goes with its test sign-in.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn forget_this_threads() {
    KNOWN_HERE.with(|k| *k.borrow_mut() = Known::NOBODY);
}

#[cfg(test)]
#[path = "pin_tests.rs"]
mod tests;
