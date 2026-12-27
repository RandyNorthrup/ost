// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Screen and content-camera capture offer decisions, moved out of
//! `offer_capture` so consent, call-identity, queue, hold, policy, describe-error
//! rollback and pending-share staging rules are measured and unit-tested apart
//! from live calls (TASK-0943.09).

use std::future::Future;

use anyhow::Context;

use super::*;

/// Whether a connected call (`call_id`) matches the call a share click was for
/// (`expected`: `None` matches any connected call).
pub(super) fn matches_expected(call_id: Option<&str>, expected: Option<&str>) -> bool {
    expected.is_none_or(|e| call_id == Some(e))
}

/// Snapshot of the connected call read under the call slot lock after its
/// queue turn has been acquired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TurnCall {
    pub id: Option<String>,
    pub same_queue: bool,
    /// Our hold: nothing of ours is sent.
    pub held: bool,
    pub describes_media: bool,
}

/// What `offer_capture` does once it holds the call's queue turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TurnAction {
    /// Meeting / group call: start sending immediately and describe media.
    StartAndDescribe,
    /// 1:1 call: send a re-offer and wait for Teams' answer before sending.
    Reoffer,
}

/// Decide under the call slot lock what `offer_capture` does on its turn, in
/// this order:
/// 1. Refuse with [`ConsentNeeded`] if the meeting requires recording consent
///    (recording may have started while the desktop picker was open).
/// 2. Refuse with `"The call has ended"` if the call ended, changed to another
///    call, or moved to another queue while waiting for the turn.
/// 3. Refuse with `"The call is on hold"` if it was held meanwhile: our hold
///    ends a share that is starting too, and Resume doesn't bring it back
///    (TASK-1220).
/// 4. For a 1:1 call (`!describes_media`), return [`TurnAction::Reoffer`]
///    without evaluating `share_still_allowed` here (re-checked when Teams'
///    re-offer answer arrives).
/// 5. For a meeting (`describes_media`), re-check `share_still_allowed` (it may
///    have changed while the token and the turn were awaited, TASK-0642), then
///    return [`TurnAction::StartAndDescribe`].
pub(super) fn on_turn(
    consent_required: bool,
    call: Option<&TurnCall>,
    expected: Option<&str>,
    share_still_allowed: impl FnOnce() -> bool,
) -> anyhow::Result<TurnAction> {
    if consent_required {
        return Err(anyhow::Error::new(ConsentNeeded));
    }
    let call = call
        .filter(|c| matches_expected(c.id.as_deref(), expected) && c.same_queue)
        .context("The call has ended")?;
    anyhow::ensure!(!call.held, "The call is on hold");
    if !call.describes_media {
        return Ok(TurnAction::Reoffer);
    }
    if !share_still_allowed() {
        tracing::info!("share: your meeting policy doesn't allow it");
        anyhow::bail!("Your meeting policy doesn't allow sharing this");
    }
    Ok(TurnAction::StartAndDescribe)
}

/// Complete a meeting's immediate share once `start_share` succeeded:
/// - if `describe` fails, stop the share on the call that started it and
///   propagate the error (never calling `undo_unconsented`);
/// - if `describe` succeeds, `undo_unconsented` says what became of the share:
///   [`Started::Asks`] (consent became required while describing) returns
///   [`ConsentNeeded`], [`Started::Stopped`] (it was stopped, and nothing asks
///   any more) `Ok(false)`, [`Started::Runs`] `Ok(true)` (it's shared).
pub(super) async fn complete_described<DFut, SFut, UFut>(
    describe: DFut,
    stop_share: impl FnOnce() -> SFut,
    undo_unconsented: impl FnOnce() -> UFut,
) -> anyhow::Result<bool>
where
    DFut: Future<Output = anyhow::Result<()>>,
    SFut: Future<Output = ()>,
    UFut: Future<Output = Started>,
{
    if let Err(e) = describe.await {
        stop_share().await;
        return Err(e);
    }
    match undo_unconsented().await {
        Started::Runs => Ok(true),
        Started::Asks => Err(anyhow::Error::new(ConsentNeeded)),
        Started::Stopped => Ok(false),
    }
}

/// Stage the capture in `slot.share_pending` while a 1:1 re-offer is in flight,
/// as `keep` makes it (with the queue of the call it was offered to).
///
/// Only replaces `share_pending` (and returns `true` so the caller records
/// `waiting`) when the re-offer goes out (`goes_out`): if another re-offer is
/// still waiting for its answer, its pending capture is left alone.
pub(super) fn stage_reoffer_share<S, P>(
    goes_out: bool,
    share: &mut Option<S>,
    share_pending: &mut Option<P>,
    keep: impl FnOnce(S) -> P,
) -> bool {
    if goes_out {
        *share_pending = share.take().map(keep);
    }
    goes_out
}

/// Clear `slot.share_pending` after a failed re-offer only when the call shown
/// still uses the queue that staged it.
pub(super) fn clear_pending_share<S>(same_queue: bool, share_pending: &mut Option<S>) {
    if same_queue {
        *share_pending = None;
    }
}

/// Complete a 1:1 re-offer:
/// - `None` (the call ended or was held before the offer) fails with `"The call
///   has ended or is on hold"` without running `clear_pending`;
/// - `Some(Err(e))` runs `clear_pending` only when `has_waiting` is true
///   (this offer staged its capture), then returns `Err(e)`;
/// - `Some(Ok(()))` leaves the staged capture waiting for Teams' answer and
///   returns `Ok(false)`.
pub(super) async fn complete_reoffer<CFut>(
    offered: Option<anyhow::Result<()>>,
    has_waiting: bool,
    clear_pending: impl FnOnce() -> CFut,
) -> anyhow::Result<bool>
where
    CFut: Future<Output = ()>,
{
    let offered = offered.context("The call has ended or is on hold")?;
    if offered.is_err() && has_waiting {
        clear_pending().await;
    }
    offered.map(|()| false)
}

#[cfg(test)]
#[path = "offer_capture_logic_tests.rs"]
mod tests;
