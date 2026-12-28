// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A transferred call that replaces one of ours (`call/replacement/`:
//! someone we consulted transferred their caller to us). It is answered by
//! itself, with no ringing, only when it replaces the call shown: Teams'
//! client looks for the call to replace, and one it doesn't find rings as
//! an ordinary call. Decided under the call slot's lock, apart from the
//! window, so it can be tested.

use super::*;
use std::sync::atomic::AtomicUsize;

/// How many hang-ups were pressed whose call is still to leave the slot.
static LEAVING: AtomicUsize = AtomicUsize::new(0);
/// How often [`Leaving::over`] looks, and how long at most.
const LEAVING_LOOK: std::time::Duration = std::time::Duration::from_millis(10);
const LEAVING_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// A hang-up on its way: from the press of Leave (on the Qt thread, before
/// anything else of it) until its call has left the slot. A call still in
/// the slot meanwhile is over for the user.
pub(super) struct Leaving(());

impl Leaving {
    pub(super) fn begins() -> Self {
        LEAVING.fetch_add(1, Ordering::SeqCst);
        Self(())
    }

    /// Whether one is on its way.
    pub(super) fn any() -> bool {
        LEAVING.load(Ordering::SeqCst) > 0
    }

    /// Until none is (they only wait for the call slot, never the
    /// network), so what rings then isn't rung over the call being left.
    pub(super) async fn over() {
        let gone = async {
            while Self::any() {
                tokio::time::sleep(LEAVING_LOOK).await;
            }
        };
        let _ = tokio::time::timeout(LEAVING_WAIT, gone).await;
    }
}

impl Drop for Leaving {
    fn drop(&mut self) {
        LEAVING.fetch_sub(1, Ordering::SeqCst);
    }
}

/// What a replacement does.
pub(super) enum Replacement {
    /// It takes the place of the call shown (taken out of the slot, to be
    /// left) and is answered at once, muted as that call was.
    Answers {
        replaced: Box<Dropped>,
        start_muted: bool,
    },
    /// The call it replaces isn't the one shown: it rings.
    Rings,
    /// Delivered before: nothing.
    Again,
}

/// Whether an event with the callback tag `tag` is the call shown's: its
/// own tag. One without a tag is only a call's that has none itself (its
/// callbacks were given without one).
pub(super) fn is_shown_calls(slot: &CallSlot, tag: Option<&str>) -> bool {
    let own = match (&slot.outgoing, &slot.active) {
        (Some(c), _) => Some(c.call_tag()),
        (None, Some(c)) => c.call_tag(),
        (None, None) => return false,
    };
    match (own, tag) {
        (Some(own), Some(tag)) => own.eq_ignore_ascii_case(tag),
        (None, None) => true,
        _ => false,
    }
}

/// The call with the callback tag `tag`, which `call` replaces, is over for
/// us (left for it, being hung up, or gone already): its late events are its
/// own. Its end, sent by us, may name neither, and stopped the new call's
/// ringing. (Not a tag the new call answers with, nor a held call's.)
fn leave_behind(slot: &mut CallSlot, call: &IncomingCall, tag: Option<&str>) {
    let Some(tag) = tag else {
        return;
    };
    let is = |t: Option<String>| t.is_some_and(|t| t.eq_ignore_ascii_case(tag));
    if !is(call.callback_tag())
        && !call_waiting::held_calls(slot).any(|h| is(h.tag()))
        && !slot.is_left_call_event(Some(tag))
    {
        slot.left_tags.push(tag.to_string());
    }
}

/// Whether an event (its callback tag `tag`) is a call's we left
/// ([`CallSlot::is_left_call_event`]). Not one that names the call ringing,
/// waiting or being answered: a replacement may still be told its end where
/// it was told itself, on the replaced call's callback.
pub(super) fn is_left_event(slot: &CallSlot, tag: Option<&str>, json: &str) -> bool {
    if !slot.is_left_call_event(tag) {
        return false;
    }
    let event = serde_json::from_str::<serde_json::Value>(json).unwrap_or_default();
    let Some(id) = event
        .pointer("/body/debugContent/callId")
        .and_then(|i| i.as_str())
    else {
        return true;
    };
    let unanswered = [slot.ringing.as_ref(), slot.waiting.as_ref()];
    slot.answering.as_deref() != Some(id)
        && !unanswered
            .into_iter()
            .flatten()
            .any(|c| c.call_id().as_deref() == Some(id))
}

/// What the replacement `call`, whose event has the callback tag `tag`,
/// does with the slot as it is; `leaving`: Leave was pressed, and the call
/// shown is only still here ([`Leaving`]). Only what it answers changes the
/// call shown; the one replaced is left behind either way.
pub(super) fn replacement(
    slot: &mut CallSlot,
    call: &IncomingCall,
    tag: Option<&str>,
    leaving: bool,
) -> Replacement {
    let id = call.call_id();
    if id
        .as_ref()
        .is_some_and(|i| slot.replacements_seen.contains(i))
    {
        return Replacement::Again;
    }
    let shown = is_shown_calls(slot, tag);
    leave_behind(slot, call, tag);
    if leaving || !shown {
        return Replacement::Rings;
    }
    slot.note_replacement(id);
    let old = slot.active.as_ref().map(|c| (c.peer_id(), c.call_id()));
    if let Some((peer, id)) = old {
        slot.replaced_peer = peer;
        slot.left_calls.extend(id);
    }
    // The new call is answered (untagged): its end is ours, whatever
    // an earlier transfer or park left behind.
    slot.superseded_untagged = false;
    // Answered as muted as the call it replaces (Teams keeps your mute),
    // this invitation only; "Don't use audio" or a hold of ours there
    // keeps its mic shut too (`mic_shut`: else the answer opened it,
    // Codex on #981).
    let start_muted = slot.shown_mute();
    let active = slot.active.take();
    let outgoing = slot.outgoing.take();
    slot.replacement_muted = start_muted.then(|| call_waiting::waiting_key(call));
    Replacement::Answers {
        replaced: Box::new(Dropped { active, outgoing }),
        start_muted,
    }
}

/// A replacement that was to ring (`id`) was announced if it rings or waits
/// now: the same one delivered again doesn't ring twice. (One that couldn't
/// ring, busy as we were, may when it comes again.)
pub(super) fn note_rung(slot: &mut CallSlot, id: Option<String>) {
    let at = [slot.ringing.as_ref(), slot.waiting.as_ref()];
    if id.is_some() && at.into_iter().flatten().any(|c| c.call_id() == id) {
        slot.note_replacement(id);
    }
}

/// The replacement `key` was to be answered by itself, but the window's
/// call was hung up before that began: taken back out of the slot, to ring
/// as any call does (nor does its answer carry a mute over then).
pub(super) fn take_unanswered(
    slot: &mut CallSlot,
    key: &(Option<String>, Option<String>),
) -> Option<IncomingCall> {
    slot.replacement_muted = None;
    slot.ringing
        .take_if(|c| call_waiting::waiting_key(c) == *key)
}

#[cfg(test)]
#[path = "call_replacement_logic_tests.rs"]
mod tests;
