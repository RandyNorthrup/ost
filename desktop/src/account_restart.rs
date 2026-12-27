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
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
// The account the window's views were last loaded for (refresh) is recorded
// in the engine, which refuses this process's requests with another's
// sign-in (TASK-1205).
use teams_cli::auth::pin;

/// Set from a policy refusal until the same account signs in again.
static PUSHES_DROPPED: AtomicBool = AtomicBool::new(false);
/// The restart is under way (once per process).
static RESTARTING: AtomicBool = AtomicBool::new(false);

/// For the process after the restart: why it starts at the sign-in page,
/// and how the window was ([`Restart::env_value`]): codes only, never an
/// account's name or a token (TASK-1188 #6).
pub(crate) const RESTART_ENV: &str = "OST_RESTART_REASON";

/// Why OST restarts into the sign-in page (TASK-1153, TASK-1188).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    /// Another account signed in than the one the window was loaded for.
    AnotherAccount,
    /// The account's sign-in ended: its refresh token was refused.
    /// `personal`: a personal account's (Teams words it shorter).
    SessionEnded { personal: bool },
    /// A silent renewal needs the person: Microsoft's page asks again.
    NeedsUser { personal: bool },
    /// The organization's policy refuses a personal account here.
    PolicyPersonal,
    /// The organization's policy refuses this account's organization.
    PolicyTenant,
}

impl Reason {
    const CODES: [(Reason, &'static str); 7] = [
        (Reason::AnotherAccount, "another-account"),
        (Reason::SessionEnded { personal: false }, "session-ended"),
        (
            Reason::SessionEnded { personal: true },
            "session-ended-personal",
        ),
        (Reason::NeedsUser { personal: false }, "needs-user"),
        (Reason::NeedsUser { personal: true }, "needs-user-personal"),
        (Reason::PolicyPersonal, "policy-personal"),
        (Reason::PolicyTenant, "policy-tenant"),
    ];

    pub(crate) fn code(self) -> &'static str {
        Self::CODES
            .iter()
            .find(|(r, _)| *r == self)
            .map(|(_, c)| *c)
            .unwrap_or("another-account")
    }

    fn from_code(code: &str) -> Option<Reason> {
        Self::CODES
            .iter()
            .find(|(_, c)| *c == code)
            .map(|(r, _)| *r)
    }
}

/// How the window was when the restart was decided: the new process comes
/// back the same way, never raised with the focus (TASK-1188 #5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Window {
    Shown,
    /// Minimised (X11 says so; Wayland doesn't, and counts as shown).
    Minimised,
    /// Closed to the tray.
    Hidden,
}

impl Window {
    const CODES: [(Window, &'static str); 3] = [
        (Window::Shown, "shown"),
        (Window::Minimised, "minimised"),
        (Window::Hidden, "hidden"),
    ];

    pub(crate) fn code(self) -> &'static str {
        Self::CODES
            .iter()
            .find(|(w, _)| *w == self)
            .map(|(_, c)| *c)
            .unwrap_or("shown")
    }

    fn from_code(code: &str) -> Option<Window> {
        Self::CODES
            .iter()
            .find(|(_, c)| *c == code)
            .map(|(w, _)| *w)
    }

    /// Main.qml's word for the window now ("shown", "minimised" or
    /// "hidden"); anything else is shown.
    pub(crate) fn from_qml(word: &str) -> Window {
        Window::from_code(word).unwrap_or(Window::Shown)
    }
}

/// A restart's reason and window, as the new process gets them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Restart {
    pub(crate) reason: Reason,
    pub(crate) window: Window,
}

impl Restart {
    /// [`RESTART_ENV`]'s value: `<reason>:<window>`.
    pub(crate) fn env_value(self) -> String {
        format!("{}:{}", self.reason.code(), self.window.code())
    }

    /// The value read back; None for anything else (an old or a made-up
    /// one is ignored, and the start is a plain one).
    pub(crate) fn from_env_value(value: &str) -> Option<Restart> {
        let (reason, window) = value.split_once(':')?;
        Some(Restart {
            reason: Reason::from_code(reason)?,
            window: Window::from_code(window)?,
        })
    }
}

/// The restart decided in this process (set with RESTARTING).
static DECIDED: Mutex<Option<Restart>> = Mutex::new(None);
/// How Main.qml last said the window was (TASK-1188 #5).
static WINDOW: Mutex<Window> = Mutex::new(Window::Shown);

/// Main.qml: the window is shown, minimised or hidden now.
pub(crate) fn window_is(window: Window) {
    *WINDOW.lock().unwrap_or_else(|e| e.into_inner()) = window;
}

/// The window as last told.
pub(crate) fn window_now() -> Window {
    *WINDOW.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a load does as it begins ([`load_begins`]).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum LoadBegins {
    /// Another account is stored than the one the window was loaded for:
    /// OST restarts, loading nothing.
    Restart,
    /// It loads, the window's views this account's from now on.
    Go,
}

/// refresh: a load begins with `now` stored (its object ID), in `sign_in`
/// ([`teams_cli::auth::sign_in`], read after `now`), asked and recorded in
/// one step ([`pin::load_begins`]). Another account than the one recorded,
/// both known, restarts OST and records nothing: its sign-in was stored
/// before its completion was handled (a reload in between), or by another
/// process in this profile, and the window still shows the one before.
/// `now` not known (the config unreadable for a moment) keeps the record: a
/// known account is never overwritten by an unknown one. The start's first
/// load records `now`, known or not, and never restarts. Not known then and
/// known now, it is the same account only in the same sign-in, which its
/// silent renewal leaves as it is: after another one it may be somebody
/// else's, so OST restarts as that sign-in's completion would
/// ([`after_sign_in`]; the push socket is the first load's). A sign-in by
/// another process in this profile (`teams-cli login`) doesn't move this
/// one's number: after an unknown first load, and only then, its account is
/// taken for the first load's.
pub(crate) fn load_begins(now: Option<&str>, sign_in: u64) -> LoadBegins {
    if pin::load_begins(now, sign_in) {
        LoadBegins::Go
    } else {
        LoadBegins::Restart
    }
}

/// The account loaded is a personal one.
static PERSONAL_SHOWN: AtomicBool = AtomicBool::new(false);

/// A load begins for a personal account or not.
pub(crate) fn shown_personal(personal: bool) {
    PERSONAL_SHOWN.store(personal, Ordering::SeqCst);
}

/// Whether the account loaded last is a personal one.
pub(crate) fn personal_shown() -> bool {
    PERSONAL_SHOWN.load(Ordering::SeqCst)
}

/// Whether anything of an account was loaded in this process: a refusal
/// then restarts OST (TASK-1188 #3).
pub(crate) fn loaded() -> bool {
    pin::shown().is_some()
}

/// The account the window's views were loaded for (its object ID), when
/// known: the account of every message sent from them, as another
/// account's sign-in restarts OST before anything of it loads, never
/// recorded here (`load_begins`, `after_sign_in`).
pub(crate) fn shown_for() -> Option<String> {
    pin::shown().flatten()
}

/// How long a sign-in stored as another account has to settle at least,
/// once a request of this window was refused for it (TASK-1205).
pub(crate) const SIGN_IN_SETTLES: Duration = Duration::from_secs(2);

/// How long that waits at most for a sign-in of this window that is still
/// open ([`sign_in_here`]).
pub(crate) const SIGN_IN_CHECKS_MAX: Duration = Duration::from_secs(30);

/// This window's sign-ins under way ([`sign_in_here`]).
static SIGN_INS_HERE: AtomicUsize = AtomicUsize::new(0);

/// One sign-in of this window, while it lives.
#[must_use = "the sign-in counts as checked when this is dropped"]
pub(crate) struct SignInHere(());

impl Drop for SignInHere {
    fn drop(&mut self) {
        SIGN_INS_HERE.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A sign-in of this window, from before it is stored until its checks are
/// through (a second personal account's, the policy's, whose it is): only
/// they say what comes of it, however long the store takes on a slow
/// machine. Dropped on every way out.
pub(crate) fn sign_in_here() -> SignInHere {
    SIGN_INS_HERE.fetch_add(1, Ordering::SeqCst);
    SignInHere(())
}

/// Whether a sign-in of this window isn't through its checks yet.
pub(crate) fn sign_in_open() -> bool {
    SIGN_INS_HERE.load(Ordering::SeqCst) > 0
}

/// Another account's sign-in is stored: waits until it has settled. One of
/// this window is refused by its own checks or restarts OST itself; still
/// stored after them and no restart under way, nobody here handled it
/// (another process signed in to this profile), and OST restarts for it.
/// A sign-in still open after [`SIGN_IN_CHECKS_MAX`] (a device code nobody
/// enters) holds it no longer.
pub(crate) async fn sign_in_settles() {
    let began = tokio::time::Instant::now();
    tokio::time::sleep(SIGN_IN_SETTLES).await;
    while sign_in_open() {
        if began.elapsed() >= SIGN_IN_CHECKS_MAX {
            tracing::warn!(
                "a sign-in of this window is still open after {} s: not waited for any longer",
                SIGN_IN_CHECKS_MAX.as_secs()
            );
            return;
        }
        tokio::time::sleep(RESTART_POLL).await;
    }
}

/// How often a refusal's restart asks whether anything still holds it.
pub(crate) const RESTART_POLL: Duration = Duration::from_millis(500);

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

/// A sign-in completed as `now` (its object ID), in `sign_in` (read after
/// `now`). After a first load that didn't know its account, only one that
/// is still that load's sign-in (its silent renewal) goes on.
pub(crate) fn after_sign_in(now: Option<&str>, sign_in: u64) -> AfterSignIn {
    let shown = pin::shown();
    let renewed = pin::first_loads_own(now, sign_in);
    if !renewed && restart_for(shown.as_ref().map(|p| p.as_deref()), now) {
        return AfterSignIn::Restart;
    }
    AfterSignIn::Go {
        resumed: PUSHES_DROPPED.swap(false, Ordering::SeqCst),
    }
}

/// Whether the push loop takes an event: everything, unless dropped since
/// a policy refusal; then only a call's event while we have a call
/// (`have_call`: on, placed, answering, ringing, waiting or held), and
/// never a new call (`new_call`: an invitation, or a call on the account's
/// other devices). on_call_event sorts out whose call it is, as always.
pub(crate) fn passes(dropped: bool, is_call: bool, new_call: bool, have_call: bool) -> bool {
    !dropped || (is_call && have_call && !new_call)
}

/// The first caller of a restart for another account (the next one finds
/// it under way).
pub(crate) fn begin_restart() -> bool {
    begin_restart_for(Reason::AnotherAccount)
}

/// The first caller of a restart, for `reason`, the window as it is now
/// (the next one finds it under way, and its reason stays).
pub(crate) fn begin_restart_for(reason: Reason) -> bool {
    if RESTARTING.swap(true, Ordering::SeqCst) {
        return false;
    }
    *DECIDED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Restart {
        reason,
        window: window_now(),
    });
    true
}

/// Whether a refusal's restart goes after it asked to drop the refused
/// sign-in: `dropped`, it went; else whether a sign-in is `stored` now.
/// Only a sign-in stored since the refusal calls it off (Codex on #1074);
/// the session moved on by a sign-out or another end of the sign-in leaves
/// nothing to lose, and one stored a moment later the new process loads.
pub(crate) fn restart_goes(dropped: bool, stored: bool) -> bool {
    dropped || !stored
}

/// The same account signed in again while a refusal's restart waited for
/// a call (TASK-1188): it doesn't restart after all.
pub(crate) fn cancel_restart() {
    *DECIDED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    CANCELS.fetch_add(1, Ordering::SeqCst);
    RESTARTING.store(false, Ordering::SeqCst);
}

/// Raised at every [`cancel_restart`]: a wait begun before one ends (a
/// later refusal's restart has its own).
static CANCELS: AtomicU64 = AtomicU64::new(0);

/// When the restart under way began to wait ([`restart_now`]): an
/// [`HoldKind::Unkept`] send holds it [`SEND_HOLD_MAX`] from then.
static WAIT_BEGAN: Mutex<Option<Instant>> = Mutex::new(None);

/// The restart under way now, to ask [`still_restarting`] about later; its
/// wait begins now.
pub(crate) fn restart_now() -> u64 {
    *WAIT_BEGAN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    CANCELS.load(Ordering::SeqCst)
}

/// Whether the restart `begun` ([`restart_now`] then) is still under way:
/// not called off since.
pub(crate) fn still_restarting(begun: u64) -> bool {
    restarting() && CANCELS.load(Ordering::SeqCst) == begun
}

/// Another account signed in while a refusal's restart waited: the new
/// process starts with its sign-in (and says so if it isn't kept).
pub(crate) fn another_account_meanwhile() {
    if let Some(r) = DECIDED.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        r.reason = Reason::AnotherAccount;
    }
}

/// Whether a restart is under way (its exec gives the new process
/// [`RESTART_ENV`]).
pub(crate) fn restarting() -> bool {
    RESTARTING.load(Ordering::SeqCst)
}

/// The restart decided, for the new process's [`RESTART_ENV`].
pub(crate) fn decided() -> Option<Restart> {
    restarting()
        .then(|| *DECIDED.lock().unwrap_or_else(|e| e.into_inner()))
        .flatten()
}

/// What this process is the restart for (set by [`take_restarted_env`]).
static RESTARTED: Mutex<Option<Restart>> = Mutex::new(None);

/// First thing in `main`, before any thread: [`RESTART_ENV`] is taken out
/// of the environment (nothing OST starts inherits it) and remembered when
/// it reads as a restart's.
pub(crate) fn take_restarted_env() {
    let Some(value) = std::env::var_os(RESTART_ENV) else {
        return;
    };
    // SAFETY: called first thing in `main`, before any thread exists, so
    // nothing else reads or writes the environment meanwhile.
    unsafe { std::env::remove_var(RESTART_ENV) };
    *RESTARTED.lock().unwrap_or_else(|e| e.into_inner()) =
        value.to_str().and_then(Restart::from_env_value);
}

/// What this process is the restart for, if it is one.
pub(crate) fn restarted() -> Option<Restart> {
    *RESTARTED.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether a start without a stored sign-in opens another signed-in
/// account's window instead of the sign-in page (the first account signed
/// out while others stayed signed in, as Teams). Only a plain start of the
/// first account (no profile, no arguments), and never a restart of ours
/// (`restarted`): a refusal's, or another account's, wants its own sign-in
/// page with the reason, even with another account set up. (#1070's audio
/// start hands the restart's value on to its own restart: still ours.)
pub(crate) fn opens_another_accounts_window(
    stored: bool,
    first_account: bool,
    args: usize,
    restarted: Option<Restart>,
) -> bool {
    !stored && first_account && args <= 1 && restarted.is_none()
}

/// A load has finished in this process (signed in, once).
static LOAD_FINISHED: AtomicBool = AtomicBool::new(false);

/// This process's load finished (signed in): from now on a refusal may
/// restart it again.
pub(crate) fn load_finished() {
    LOAD_FINISHED.store(true, Ordering::SeqCst);
}

/// Whether a refusal restarts OST: only once an account was loaded here;
/// and a process that is itself a refusal's restart only once a load has
/// finished in it (signed in), so refused tokens that couldn't be dropped
/// can't restart it again and again (TASK-1188).
pub(crate) fn refusal_may_restart(
    loaded: bool,
    restarted_for: Option<Reason>,
    load_finished: bool,
) -> bool {
    let a_refusals_restart = restarted_for.is_some_and(|r| r != Reason::AnotherAccount);
    loaded && (!a_refusals_restart || load_finished)
}

/// [`refusal_may_restart`] for this process.
pub(crate) fn refusal_may_restart_now() -> bool {
    refusal_may_restart(
        loaded(),
        restarted().map(|r| r.reason),
        LOAD_FINISHED.load(Ordering::SeqCst),
    )
}

/// What a waiting restart waits for, as the page says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Waits {
    /// A call: signed in again when it ends.
    Call,
    /// Something else (a download, an upload, a clip, a recording, a send).
    Other,
}

/// The wait the restart's loop last saw: none until it has looked.
static WAITS: Mutex<Option<Waits>> = Mutex::new(None);

/// The restart's loop saw this (TASK-1188).
pub(crate) fn waits_for(waits: Option<Waits>) {
    *WAITS.lock().unwrap_or_else(|e| e.into_inner()) = waits;
}

/// What the waiting restart waits for; [`Waits::Other`] until its loop has
/// looked (it may well be a call, but the call words promise one).
pub(crate) fn waiting_for() -> Waits {
    WAITS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .unwrap_or(Waits::Other)
}

/// What else holds a refusal's restart, besides a call we have (TASK-1188
/// #2): something the person started that a restart would cut in half.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HoldKind {
    /// A clip being rendered.
    Clip,
    /// A recording being saved.
    Recording,
    /// A download the person asked for.
    Download,
    /// An upload the person started (a chat's attachment, a video clip,
    /// files to a Files tab), for as long as it runs.
    Upload,
    /// A message being sent from the outbox: held until its answer, at most
    /// [`SEND_HOLD_MAX`] from its start (the outbox keeps it on disk).
    Send,
    /// A message on its way outside the outbox (files, pasted pictures, a
    /// scheduled message, a banner, a forward, a quick message, an edit):
    /// nothing of it is on disk, so it holds until [`SEND_HOLD_MAX`] after
    /// the restart began to wait, however long ago it was pressed, or after
    /// its press if that came later (a file sent into a meeting's chat
    /// while the wait was for the call). With
    /// the refused tokens its requests fail within seconds and its box gets
    /// it back; a stuck one still can't hold the restart for good.
    Unkept,
}

/// How long a send holds the restart at most.
pub(crate) const SEND_HOLD_MAX: Duration = Duration::from_secs(30);

static HOLDS: Mutex<Vec<(u64, HoldKind, Instant)>> = Mutex::new(Vec::new());
static NEXT_HOLD: AtomicU64 = AtomicU64::new(1);

/// One thing holding a refusal's restart, while it lives.
#[must_use = "the hold ends when this is dropped"]
pub(crate) struct Hold(u64);

impl Drop for Hold {
    fn drop(&mut self) {
        HOLDS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|(id, _, _)| *id != self.0);
    }
}

/// `kind` under way from now until the hold is dropped.
pub(crate) fn hold(kind: HoldKind) -> Hold {
    let id = NEXT_HOLD.fetch_add(1, Ordering::SeqCst);
    HOLDS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((id, kind, Instant::now()));
    Hold(id)
}

/// Whether `holds` (each one's kind and start) hold a restart at `now`,
/// its wait begun at `waiting` (None: not yet): any but a send; the
/// outbox's send not older than [`SEND_HOLD_MAX`]; a send outside it until
/// [`SEND_HOLD_MAX`] after the later of the wait's start and its press.
pub(crate) fn holds_restart(
    holds: &[(HoldKind, Instant)],
    now: Instant,
    waiting: Option<Instant>,
) -> bool {
    holds.iter().any(|(kind, since)| match kind {
        HoldKind::Send => now.saturating_duration_since(*since) < SEND_HOLD_MAX,
        // (From the later of the two: a message pressed late in a long
        // wait, a call's, holds its own 30 s too.)
        HoldKind::Unkept => {
            waiting.is_none_or(|w| now.saturating_duration_since(w.max(*since)) < SEND_HOLD_MAX)
        }
        HoldKind::Clip | HoldKind::Recording | HoldKind::Download | HoldKind::Upload => true,
    })
}

/// A download the person asked for (TASK-1188 #2): `work`, its requests and
/// its file's write, holds a refusal's restart from this call until it has
/// run. Every file the desktop writes for the person is written inside one
/// of these or [`download_now`]; a writer outside is red in
/// `every_file_written_for_the_person_holds_the_restart` (Codex on #1074:
/// a folder's ZIP and a chat file's download went round the holds).
pub(crate) fn download<F: std::future::Future>(
    work: F,
) -> impl std::future::Future<Output = F::Output> {
    let held = hold(HoldKind::Download);
    async move {
        let _held = held;
        work.await
    }
}

/// [`download`] for a file written here and now (from bytes already in
/// hand, on a worker or the Qt thread).
pub(crate) fn download_now<T>(work: impl FnOnce() -> T) -> T {
    let _held = hold(HoldKind::Download);
    work()
}

/// How many messages on their way outside the outbox are still open (for
/// the line when a restart goes all the same).
pub(crate) fn unkept_open() -> usize {
    HOLDS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|(_, k, _)| *k == HoldKind::Unkept)
        .count()
}

/// Whether what is under way now holds a restart.
pub(crate) fn held_now() -> bool {
    let holds: Vec<(HoldKind, Instant)> = HOLDS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .map(|(_, k, at)| (*k, *at))
        .collect();
    let waiting = *WAIT_BEGAN.lock().unwrap_or_else(|e| e.into_inner());
    holds_restart(&holds, Instant::now(), waiting)
}

/// The account's sign-in was refused (an ended session, a renewal that
/// needs you, the organization's policy; TASK-1188).
pub(crate) fn drop_pushes() {
    PUSHES_DROPPED.store(true, Ordering::SeqCst);
}

/// Whether the push loop drops what it receives.
pub(crate) fn pushes_dropped() -> bool {
    PUSHES_DROPPED.load(Ordering::SeqCst)
}

/// Whether what came in the sign-in `sign_in` may still notify by itself
/// (an urgent message's reminders, TASK-1069): while that sign-in lasts and
/// wasn't refused. A refusal keeps the tokens until its restart, which a
/// call we have may hold for long, but the account's notifications go at
/// once.
pub(crate) fn still_notifies(sign_in: u64) -> bool {
    sign_in == teams_cli::auth::sign_in() && !pushes_dropped()
}

#[cfg(test)]
#[path = "account_restart_tests.rs"]
mod tests;
