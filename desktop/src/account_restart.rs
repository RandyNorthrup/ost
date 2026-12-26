// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Another account signed in within one run (TASK-1153).
//!
//! The push socket and its event loop start once per process (start_push)
//! and keep the account they started for: a session runs up to an hour
//! with that account's registrations. When that account's sign-in is
//! refused or ends, and another account signs in in the same window, the
//! account before's pushes (notifications with their sender and preview)
//! would show in the next one's window, and what the window still holds
//! of it (the calendar, calls, people, files) would stay. So:
//! - from a policy refusal until the same account signs in again, the
//!   running socket's pushes are dropped, but for a call that is up;
//! - a sign-in that isn't the account the window was last loaded for (both
//!   known and the same) restarts OST, once, after the account before's
//!   state is gone: whether its push socket started or not.
//!
//! The account is its object ID (a work or guest account's `oid` in the
//! tenant signed in to, a personal account's `oid`), which stays the same
//! however its MRI is written (a personal account's `8:live:.cid.…` or its
//! Skype name's `8:<name>`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// The account the window's views were last loaded for (refresh): None
/// before the first load; then its object ID, None when it wasn't known.
static SHOWN_FOR: Mutex<Option<Option<String>>> = Mutex::new(None);
/// Set from a policy refusal until the same account signs in again.
static PUSHES_DROPPED: AtomicBool = AtomicBool::new(false);
/// The restart is under way (once per process).
static RESTARTING: AtomicBool = AtomicBool::new(false);

/// For the process after the restart: its sign-in screen says why it asks
/// again (a sign-in kept in memory only is gone).
pub(crate) const RESTARTED_ENV: &str = "OST_RESTARTED_FOR_ANOTHER_ACCOUNT";

/// refresh: a load begins for `oid` ("" when not known), the window's
/// views its from now on.
pub(crate) fn shown_for(oid: &str) {
    let oid = Some(oid.trim().to_ascii_lowercase()).filter(|o| !o.is_empty());
    *SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()) = Some(oid);
}

/// Whether a sign-in as `now` restarts OST, the window having last been
/// loaded for `shown`: unless both are known and the same account.
pub(crate) fn restart_for(shown: Option<Option<&str>>, now: Option<&str>) -> bool {
    match shown {
        None => false,
        Some(was) => {
            !matches!((was, now), (Some(a), Some(b)) if a.trim().eq_ignore_ascii_case(b.trim()))
        }
    }
}

/// What a completed sign-in does ([`after_sign_in`]).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AfterSignIn {
    /// Not the account shown: OST restarts.
    Restart,
    /// It goes on; `resumed`: the pushes dropped since a refusal flow again.
    Go { resumed: bool },
}

/// A sign-in completed as `now` (its object ID).
pub(crate) fn after_sign_in(now: Option<&str>) -> AfterSignIn {
    let shown = SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if restart_for(shown.as_ref().map(|p| p.as_deref()), now) {
        return AfterSignIn::Restart;
    }
    AfterSignIn::Go {
        resumed: PUSHES_DROPPED.swap(false, Ordering::SeqCst),
    }
}

/// Whether the push loop takes an event: everything, unless dropped since
/// a policy refusal; then only a call's events while a call is up (its
/// end, roster and mute), never a new ring or anything else.
pub(crate) fn passes(dropped: bool, is_call: bool, call_up: bool) -> bool {
    !dropped || (is_call && call_up)
}

/// The first caller of a restart (the next one finds it under way).
pub(crate) fn begin_restart() -> bool {
    !RESTARTING.swap(true, Ordering::SeqCst)
}

/// main: whether this restart is the one for another account (its exec
/// gives the new process [`RESTARTED_ENV`]).
pub(crate) fn restarting() -> bool {
    RESTARTING.load(Ordering::SeqCst)
}

/// This process is that restart (set by [`take_restarted_env`]).
static RESTARTED: AtomicBool = AtomicBool::new(false);

/// First thing in `main`, before any thread: [`RESTARTED_ENV`] is taken out
/// of the environment (nothing OST starts inherits it) and remembered.
pub(crate) fn take_restarted_env() {
    if std::env::var_os(RESTARTED_ENV).is_some() {
        // SAFETY: called first thing in `main`, before any thread exists, so
        // nothing else reads or writes the environment meanwhile.
        unsafe { std::env::remove_var(RESTARTED_ENV) };
        RESTARTED.store(true, Ordering::SeqCst);
    }
}

/// Whether this process is the restart for another account.
pub(crate) fn restarted_for_another_account() -> bool {
    RESTARTED.load(Ordering::SeqCst)
}

/// The account's sign-in was refused by the organization's policy.
pub(crate) fn drop_pushes() {
    PUSHES_DROPPED.store(true, Ordering::SeqCst);
}

/// Whether the push loop drops what it receives.
pub(crate) fn pushes_dropped() -> bool {
    PUSHES_DROPPED.load(Ordering::SeqCst)
}

#[cfg(test)]
#[path = "account_restart_tests.rs"]
mod tests;
