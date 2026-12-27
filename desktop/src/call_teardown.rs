// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Every call of this process ended at exit (TASK-1153): Quit, the tray's
//! Quit, closing the window when OST doesn't keep running, a signal
//! (SIGTERM, SIGINT, SIGHUP), Sign out, Refresh license and restart, and
//! the restart for another account all end at the event loop's return
//! (main.rs), where this runs once.
//! - Our devices go first: microphone, camera, screen share, presenting,
//!   and control of our screen given back.
//! - Then every leg is left: the call shown, every held call (none comes
//!   back), a consult, the meeting moved out of, the main meeting kept for
//!   a breakout or its lobby, the pre-join's call, a call being placed or
//!   answered (its answer, once out, is hung up). A meeting is left, never
//!   ended for everyone.
//! - A call ringing or waiting is dropped here with nothing sent: a
//!   decline from us would reject it on every device (the caller could
//!   reach voicemail while the phone still rings).
//! - Each leave goes with the call's own account's token (its CallKey,
//!   TASK-1172), whoever signed in since.
//! - A placement or answer still running is waited for (its cancel, or
//!   the hang-up of the call it answered), the pre-join's too, and so is a
//!   task that leaves the pre-join's call; and a call that lands in the
//!   slot after the exit took it is taken out again as the slot is let go
//!   ([`take_late`], from the slot guard's drop) and left too.
//! - OST quits once every leave is answered and every placement or answer
//!   has finished, after at most [`LEAVES_WITHIN`].

use super::*;

/// The longest an exit waits for its leaves.
pub(super) const LEAVES_WITHIN: std::time::Duration = std::time::Duration::from_secs(3);

/// Set once, under the call slot's lock, as the exit takes the slot: from
/// then on a call stored in the slot is taken out again and left.
static LEAVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether OST is leaving (the exit has taken the call slot).
pub(super) fn leaving() -> bool {
    LEAVING.load(std::sync::atomic::Ordering::SeqCst)
}

/// How many placements and answers are running (each holds a
/// [`Running`]).
fn running_count() -> &'static tokio::sync::watch::Sender<usize> {
    static COUNT: OnceLock<tokio::sync::watch::Sender<usize>> = OnceLock::new();
    COUNT.get_or_init(|| tokio::sync::watch::Sender::new(0))
}

/// A placement or answer the exit waits for: held by its task until the
/// task has finished, its cancel or hang-up included.
pub(super) struct Running(());

/// One more placement or answer running, until the guard goes.
pub(super) fn running() -> Running {
    running_count().send_modify(|n| *n += 1);
    Running(())
}

impl Drop for Running {
    fn drop(&mut self) {
        running_count().send_modify(|n| *n = n.saturating_sub(1));
    }
}

/// Calls stored in the slot after the exit took it, taken out again.
fn late() -> std::sync::MutexGuard<'static, Vec<Leaving>> {
    static LATE: std::sync::Mutex<Vec<Leaving>> = std::sync::Mutex::new(Vec::new());
    LATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn late_landed() -> &'static tokio::sync::Notify {
    static LANDED: tokio::sync::Notify = tokio::sync::Notify::const_new();
    &LANDED
}

/// As the slot is let go while OST is leaving: whatever a task stored in
/// it since (a placement that connected, an answer, a move) is taken out
/// for the exit to leave, never kept as the call shown.
pub(super) fn take_late(slot: &mut CallSlot) {
    let leaving = take_every_call(slot);
    if leaving.is_empty() {
        return;
    }
    tracing::info!(leaves = leaving.leaves(), "exit: a call landed as OST left");
    late().push(leaving);
    late_landed().notify_one();
}

/// How a placed call or meeting is left.
enum Leave {
    /// As Leave does (a meeting: our leg goes, never the meeting).
    HangUp,
    /// Its conversation left (the pre-join's call).
    Conversation,
}

/// What an exit leaves, taken out of the call slot.
#[derive(Default)]
pub(super) struct Leaving {
    placed: Vec<(OutgoingCall, Leave)>,
    answered: Vec<ActiveCall>,
    kept: Vec<outgoing::KeptConversation>,
    /// A call being placed or answered: told to go (its own task cancels
    /// it, or hangs up what it answered; the exit waits for that task).
    withdrawn: bool,
    /// Held calls taken (their calls are among the above).
    pub(super) held: usize,
    /// Invitations dropped with nothing sent.
    pub(super) dropped: usize,
}

impl Leaving {
    /// Nothing to leave or wait for.
    pub(super) fn is_empty(&self) -> bool {
        self.placed.is_empty() && self.answered.is_empty() && self.kept.is_empty()
    }

    /// How many leaves go.
    pub(super) fn leaves(&self) -> usize {
        self.placed.len() + self.answered.len() + self.kept.len()
    }
}

/// Our devices off on a call before anything is left: nothing more of us
/// is sent.
fn devices_off_placed(c: &mut OutgoingCall) {
    c.set_muted(true);
    if let Err(e) = c.set_camera(false, None) {
        tracing::debug!("exit: camera: {}", short_error(&e));
    }
    c.stop_share();
    let _ = c.cancel_reoffer();
}

fn devices_off_answered(c: &mut ActiveCall) {
    c.set_muted(true);
    if let Err(e) = c.set_camera(false, None) {
        tracing::debug!("exit: camera: {}", short_error(&e));
    }
    c.stop_share();
    let _ = c.cancel_reoffer();
}

/// A placed call or meeting into what goes, our devices off first.
fn push_placed(out: &mut Leaving, c: Option<OutgoingCall>, how: Leave) {
    if let Some(mut c) = c {
        devices_off_placed(&mut c);
        out.placed.push((c, how));
    }
}

/// Take every call of this process out of the slot, our devices off on
/// each first; nothing is restored and nothing is sent yet.
pub(super) fn take_every_call(slot: &mut CallSlot) -> Leaving {
    // Control of our screen given back, and a share not started yet
    // dropped, before anything else.
    super::presenting::set_control_granted(false);
    slot.share_pending = None;
    let mut out = Leaving::default();
    push_placed(&mut out, slot.outgoing.take(), Leave::HangUp);
    push_placed(&mut out, slot.consult.take(), Leave::HangUp);
    push_placed(&mut out, slot.moved_from.take(), Leave::HangUp);
    push_placed(&mut out, slot.held_main.take().map(|h| h.0), Leave::HangUp);
    push_placed(
        &mut out,
        slot.lobby_return.take().map(|h| h.0),
        Leave::HangUp,
    );
    if let Some(mut p) = slot.preheat.take() {
        p.stop.notify_one();
        if let Some(cancel) = p.cancel.take() {
            let _ = cancel.send(());
        }
        push_placed(&mut out, p.call.take(), Leave::Conversation);
    }
    if let Some(cancel) = slot.cancel_consult.take() {
        let _ = cancel.send(());
    }
    if let Some(mut c) = slot.active.take() {
        devices_off_answered(&mut c);
        out.answered.push(c);
    }
    for held in call_waiting::take_all_held(slot) {
        out.held += 1;
        let (active, outgoing) = held.into_calls();
        push_placed(&mut out, outgoing, Leave::HangUp);
        if let Some(mut c) = active {
            devices_off_answered(&mut c);
            out.answered.push(c);
        }
    }
    if let Some(kept) = slot.kept_main.take() {
        out.kept.push(kept);
    }
    // Ringing or waiting: dropped here, nothing sent (no decline).
    out.dropped =
        usize::from(slot.ringing.take().is_some()) + usize::from(slot.waiting.take().is_some());
    // Being placed or answered: told to go.
    if let Some(cancel) = take_cancel_placing() {
        out.withdrawn = cancel.send(()).is_ok();
    }
    out.withdrawn |= slot.answering.is_some();
    out
}

/// Every leave sent at once; the answering call's own task hangs it up.
async fn leave_all(leaving: Leaving) {
    let mut leaves: Vec<std::pin::Pin<Box<dyn std::future::Future<Output = ()>>>> = Vec::new();
    for (call, how) in leaving.placed {
        leaves.push(Box::pin(async move {
            let left = match how {
                Leave::HangUp => call.hang_up().await,
                Leave::Conversation => call.leave().await,
            };
            if let Err(e) = left {
                tracing::warn!("exit: leaving a call: {}", short_error(&e));
            }
        }));
    }
    for call in leaving.answered {
        leaves.push(Box::pin(async move {
            // (With the call's own key, TASK-1172: its account's stored
            // token while that is still signed in, else the call's own.)
            let key = call.key().clone();
            let left = async { CallAuth::load(&key).await?.hang_up(call).await }.await;
            if let Err(e) = left {
                tracing::warn!("exit: leaving a call: {}", short_error(&e));
            }
        }));
    }
    for kept in leaving.kept {
        leaves.push(Box::pin(async move {
            if let Err(e) = kept.leave().await {
                tracing::warn!("exit: leaving the kept meeting: {}", short_error(&e));
            }
        }));
    }
    futures::future::join_all(leaves).await;
}

/// Until every placement and answer has finished: what lands in the slot
/// meanwhile ([`take_late`]) is left as it comes.
async fn leave_what_lands_late() {
    let mut running = running_count().subscribe();
    loop {
        let landed = late_landed().notified();
        tokio::pin!(landed);
        landed.as_mut().enable();
        // (Read before the late calls: a task stores its call before its
        // guard goes, so none is missed once all have finished.)
        let idle = *running.borrow_and_update() == 0;
        let calls = std::mem::take(&mut *late());
        let none = calls.is_empty();
        for leaving in calls {
            leave_all(leaving).await;
        }
        if idle && none {
            return;
        }
        if none {
            tokio::select! {
                _ = running.changed() => {}
                _ = &mut landed => {}
            }
        }
    }
}

/// Everything the exit took left, and everything still running waited
/// for, together.
pub(super) async fn leave_everything(first: Leaving) {
    tokio::join!(leave_all(first), leave_what_lands_late());
}

/// `leaves` within `limit`: false when the time ran out first.
pub(super) async fn within<F: std::future::Future<Output = ()>>(
    leaves: F,
    limit: std::time::Duration,
) -> bool {
    tokio::time::timeout(limit, leaves).await.is_ok()
}

/// At exit (main.rs, the event loop returned): every call of this process
/// ended, waiting at most [`LEAVES_WITHIN`] for the leaves; at once when
/// there is none.
pub(crate) fn end_every_call_at_exit() {
    let done = runtime().block_on(within(
        async {
            let leaving = {
                let mut guard = call_slot().lock().await;
                LEAVING.store(true, std::sync::atomic::Ordering::SeqCst);
                take_every_call(&mut guard)
            };
            let busy = *running_count().borrow() > 0;
            if leaving.is_empty() && !busy {
                return;
            }
            tracing::info!(
                leaves = leaving.leaves(),
                held = leaving.held,
                dropped = leaving.dropped,
                withdrawn = leaving.withdrawn,
                busy,
                "exit: ending every call"
            );
            leave_everything(leaving).await;
        },
        LEAVES_WITHIN,
    ));
    if !done {
        tracing::warn!("exit: not every leave answered in time");
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_teardown_tests.rs"]
mod tests;
