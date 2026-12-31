// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call still being started (placed, joined, moved to, answered, a
//! consult) when it is left. Leave takes its cancel; accepted by then, the
//! start connects its media all the same, for seconds, and nothing reads
//! the cancel any more. So the end of each start asks, under the slot's
//! lock its call goes into, whether it was left meanwhile ([`over`]), and
//! then the call is hung up and never shown ([`left`]). From the press on
//! no sound of ours goes out in it ([`shut_mute`]).

use super::*;

/// Presses that leave a call: Leave's ([`leave_pressed`]), End meeting's.
static LEAVES: AtomicU64 = AtomicU64::new(0);

/// A call is being left: a start that is over, but that the window
/// doesn't show yet, isn't shown any more ([`Stands::still`]).
pub(super) fn note_leave() {
    LEAVES.fetch_add(1, Ordering::SeqCst);
}

/// A start whose call goes into the slot, or a move that is on its way:
/// nobody left it so far.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stands {
    leaves: u64,
}

impl Stands {
    /// As a move of the call shown begins (into a room, back from it, to
    /// another meeting): nobody left it so far.
    pub(super) fn now() -> Self {
        Self {
            leaves: LEAVES.load(Ordering::SeqCst),
        }
    }

    /// Whether that holds still. Asked on the Qt thread as the window is to
    /// show the call: left since, its Leave has it, and the window has ended.
    pub(super) fn still(self) -> bool {
        LEAVES.load(Ordering::SeqCst) == self.leaves
    }
}

/// The start `id` is over, asked under the slot's lock before its call goes
/// into the slot. None: it was left meanwhile, or another start took its
/// place, and its call is nobody's ([`left`]).
#[must_use]
pub(super) fn over(id: u64) -> Option<Stands> {
    // (Read first: a Leave after the question counts too.)
    let stands = Stands::now();
    clear_cancel_placing(id).then_some(stands)
}

/// What Leave does at the press, before it waits for the slot: the cancel
/// of the call being started is taken (returned, to be sent), and no sound
/// of ours goes out in that call any more.
pub(super) fn leave_pressed() -> Option<tokio::sync::oneshot::Sender<()>> {
    let placing = take_cancel_placing();
    note_leave();
    shut_mute();
    placing
}

/// Leave (or End consult) while a call starts: its mic is shut from the
/// press on, and no later click opens it.
pub(super) fn shut_mute() {
    if let Some(mute) = starting_mute() {
        mute.store(true, Ordering::SeqCst);
        end_start(&mute);
    }
}

/// A start that was left is over, under the slot's lock. The call it
/// brought all the same, if any, goes into no window: its late events are
/// nobody's, and its media ends here, leaving another call's alone. A call
/// held behind it comes back (`restore`). Returns the call, to be hung up
/// once the slot is let go ([`hang_up`]).
#[must_use]
pub(super) fn left(
    slot: &mut CallSlot,
    mut call: Option<OutgoingCall>,
    restore: impl FnOnce(&mut CallSlot) -> bool,
) -> Option<OutgoingCall> {
    if let Some(call) = &mut call {
        tracing::info!("left while it was started; hanging it up");
        slot.left_tags.push(call.call_tag().to_string());
        if goes_on_beside(slot) {
            call.supersede_media();
        }
        call.stop_media();
    }
    back_to_held(slot, restore);
    call
}

/// As [`left`], for a call that was answered; the held one comes back, and
/// its hang-up goes, with the answer's end.
pub(super) fn left_answered(slot: &mut CallSlot, call: &ActiveCall) {
    slot.left_tags.extend(call.call_tag().map(str::to_string));
    if goes_on_beside(slot) {
        call.supersede_media();
    }
}

/// Whether another call goes on (shown, held or being started) as one that
/// was started ends: it keeps the echo canceller and the send estimate.
pub(super) fn goes_on_beside(slot: &CallSlot) -> bool {
    slot.waiting_held.is_some() || slot.held_main.is_some() || shown_or_starting(slot)
}

fn shown_or_starting(slot: &CallSlot) -> bool {
    slot.outgoing.is_some() || slot.active.is_some() || cancel_placing().is_some()
}

/// A start came to nothing: the call held behind it comes back (`restore`),
/// unless another call is shown, or being started, by now. Whether it did.
pub(super) fn back_to_held(
    slot: &mut CallSlot,
    restore: impl FnOnce(&mut CallSlot) -> bool,
) -> bool {
    !shown_or_starting(slot) && restore(slot)
}

/// Hang up what [`left`] took.
pub(super) async fn hang_up(call: Option<OutgoingCall>) {
    if let Some(call) = call
        && let Err(e) = call.hang_up().await
    {
        tracing::warn!("leaving the call that was started: {}", short_error(&e));
    }
}

/// Leave the main meeting's conversation a start meant to go back through
/// and didn't use: Leave found it in no slot.
pub(super) async fn leave_kept(kept: Option<outgoing::KeptConversation>) {
    if let Some(kept) = kept
        && let Err(e) = kept.leave().await
    {
        tracing::warn!("leaving the kept main conversation: {}", short_error(&e));
    }
}

/// Whether the call window has ended, or none is there: a call that went
/// from one place in the slot to another was left meanwhile.
pub(super) fn window_over() -> bool {
    let state = calling::call_state().to_string();
    state.is_empty() || state == "ended"
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_starting_logic_tests.rs"]
mod tests;
