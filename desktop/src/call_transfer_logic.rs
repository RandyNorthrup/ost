// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Someone transfers (or parks) the call we're in: the service asks us to
//! place the new call ourselves (`call/transfer/`, `take_transfer`). It is
//! placed only for the call shown, and takes that call's place once it's
//! answered, however long that rings. Leaving meanwhile, or taking another
//! call, calls it off: it never becomes a call of ours then, with its
//! microphone on and no window. Decided under the call slot's lock, apart
//! from the window, so it can be tested.

use super::*;
use std::sync::Arc;

/// The transfer being taken (one at a time).
struct Taking {
    id: u64,
    /// The request's completion link: tells the same request again.
    link: Option<String>,
    /// The call shown, which it was asked in.
    from: OpQueue,
    /// Withdraws the call being placed.
    cancel: Option<tokio::sync::oneshot::Sender<()>>,
    /// The new call's mute, from its first frame, until it's handed over.
    mute: Option<Arc<AtomicBool>>,
    /// Called off: you left, or took another call.
    off: bool,
}

fn taking() -> std::sync::MutexGuard<'static, Option<Taking>> {
    static TAKING: std::sync::Mutex<Option<Taking>> = std::sync::Mutex::new(None);
    TAKING.lock().unwrap_or_else(|e| e.into_inner())
}

/// A transfer being taken, until the window shows its call or it's over.
pub(super) struct Placing {
    id: u64,
    pub(super) mute: Arc<AtomicBool>,
}

impl Placing {
    /// Whether it was called off ([`call_off`]).
    pub(super) fn is_off(&self) -> bool {
        taking()
            .as_ref()
            .filter(|t| t.id == self.id)
            .is_none_or(|t| t.off)
    }
}

impl Drop for Placing {
    fn drop(&mut self) {
        end_start(&self.mute);
        let mut now = taking();
        if now.as_ref().is_some_and(|t| t.id == self.id) {
            *now = None;
        }
    }
}

/// What a request for a transfer comes to.
pub(super) enum Asked {
    /// The new call is placed (its cancel is received here).
    Places(Placing, tokio::sync::oneshot::Receiver<()>),
    /// It isn't for the call shown, or another one is being taken: the
    /// transferor is told it failed, and nothing is placed.
    Refused,
    /// The same request delivered again: nothing.
    Again,
}

/// A transfer asked of us, its event with the callback tag `tag` and its
/// completion link `link`, with the slot as it is. `leaving`: whether Leave
/// is on its way ([`call_replacement::Leaving::any`]).
pub(super) fn asked(
    slot: &CallSlot,
    tag: Option<&str>,
    link: Option<&str>,
    leaving: impl Fn() -> bool,
) -> Asked {
    static IDS: AtomicU64 = AtomicU64::new(0);
    let mut now = taking();
    if let Some(t) = now.as_ref() {
        return if link.is_some() && t.link.as_deref() == link {
            Asked::Again
        } else {
            Asked::Refused
        };
    }
    let Some(from) = slot_call(slot).filter(|_| call_replacement::is_shown_calls(slot, tag)) else {
        return Asked::Refused;
    };
    // The new call's mute: the call we're transferred from's, from its
    // first frame, and a click while it's placed reaches it (TASK-1131).
    let mute = begin_mute(slot.shown_mute());
    let (cancel, cancelled) = tokio::sync::oneshot::channel();
    let id = IDS.fetch_add(1, Ordering::SeqCst) + 1;
    *now = Some(Taking {
        id,
        link: link.map(str::to_string),
        from: from.clone(),
        cancel: Some(cancel),
        mute: Some(mute.clone()),
        off: false,
    });
    drop(now);
    let placing = Placing { id, mute };
    // (Read only now: Leave marks itself, then looks for a transfer to call
    // off, so one pressed by now shows in either.)
    if leaving() {
        return Asked::Refused;
    }
    Asked::Places(placing, cancelled)
}

/// You left the call, or took another one: a transfer still being placed is
/// withdrawn, silent from now on; one that connects all the same is hung up
/// ([`hand_over`]).
pub(super) fn call_off() {
    if let Some(t) = taking().as_mut() {
        t.off = true;
        if let Some(mute) = &t.mute {
            mute.store(true, Ordering::SeqCst);
        }
        if let Some(cancel) = t.cancel.take() {
            let _ = cancel.send(());
        }
    }
}

/// The other side ends the call shown (still in the slot): if a transfer
/// asked in it is being placed, its window closes now, so the new call is
/// muted from its first frame.
pub(super) fn shown_call_ends(slot: &CallSlot) {
    if let Some(t) = taking().as_ref()
        && slot_call(slot).is_some_and(|c| c.same(&t.from))
        && let Some(mute) = &t.mute
    {
        mute.store(true, Ordering::SeqCst);
    }
}

/// What becomes of the new call once it's answered.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum HandOver {
    /// It takes the place of the call it was asked in, still shown.
    Takes,
    /// The other side ended that call meanwhile, and nothing else is on: it
    /// goes on by itself, muted, in a window of its own.
    GoesOn,
    /// Called off, or another call is on: it's hung up.
    Drops,
}

/// What becomes of the new call, with the slot as it is.
pub(super) fn hand_over(slot: &CallSlot, placing: &Placing) -> HandOver {
    let mut now = taking();
    let taking = now.as_mut().filter(|t| t.id == placing.id && !t.off);
    let does = match (&taking, slot_call(slot)) {
        (Some(t), Some(shown)) if shown.same(&t.from) => HandOver::Takes,
        (Some(_), None) if !slot.busy() => HandOver::GoesOn,
        _ => HandOver::Drops,
    };
    if does != HandOver::Takes {
        placing.mute.store(true, Ordering::SeqCst);
    }
    // From here on its mute is the call's own.
    if let Some(t) = taking
        && does != HandOver::Drops
    {
        t.mute = None;
    }
    does
}

#[cfg(test)]
#[path = "call_transfer_logic_tests.rs"]
mod tests;
