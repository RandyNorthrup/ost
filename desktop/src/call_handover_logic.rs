// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call that goes over to another one, another leg or someone else,
//! decided apart from on_call_event's Qt-thread glue and the live calls,
//! so it's measured and unit-tested (TASK-0943.06). on_call_event asks
//! these under the same locks and in the same order as when they stood
//! there, and applies what they say.

use super::*;

/// What a replacement says to the window as it rings.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Ringing {
    /// Its answer starts muted.
    pub start_muted: bool,
    pub peer: String,
    pub peer_id: String,
}

/// A replacement takes the place of the call shown, whichever that is: an
/// answered one's person and id are noted (its end isn't the new call's),
/// and both kinds leave the slot, for the caller to hang up.
pub(super) fn take_replaced(slot: &mut CallSlot) -> Dropped {
    let old = slot.active.as_ref().map(|c| (c.peer_id(), c.call_id()));
    if let Some((peer, id)) = old {
        note_replaced(slot, peer, id);
    }
    // The new call is answered (untagged): its end is ours, whatever
    // an earlier transfer or park left behind.
    slot.superseded_untagged = false;
    Dropped {
        active: slot.active.take(),
        outgoing: slot.outgoing.take(),
    }
}

/// The answered call a replacement replaces: whose ends (by who sends
/// them, by its id) aren't those of the call we're in from now on.
fn note_replaced(slot: &mut CallSlot, peer: Option<String>, id: Option<String>) {
    slot.replaced_peer = peer;
    slot.left_calls.extend(id);
}

/// Whether there was a call to replace: its share ends, and it is left.
/// (It may have ended while the replacement was on its way.)
pub(super) fn replaces_a_call(replaced: &Dropped) -> bool {
    replaced.active.is_some() || replaced.outgoing.is_some()
}

/// What `call` takes over from the call it replaces: its mic as it was
/// shut there. (A replaced placed call's events are left behind.)
pub(super) fn carry_over(slot: &mut CallSlot, replaced: &Dropped, call: &IncomingCall) {
    let hold = slot.own_hold_counts();
    carry_mute(
        slot,
        replaced.active.as_ref().map(|c| c.mic_shut(hold)),
        replaced.outgoing.as_ref().map(|c| c.mic_shut(hold)),
        call,
    );
    if let Some(old) = &replaced.outgoing {
        slot.left_tags.push(old.call_tag().to_string());
    }
}

/// Answered as muted as the call it replaces (Teams keeps your mute),
/// this invitation only; "Don't use audio" or a hold of ours there
/// keeps its mic shut too (`mic_shut`: else the answer opened it,
/// Codex on #981).
fn carry_mute(
    slot: &mut CallSlot,
    active: Option<bool>,
    outgoing: Option<bool>,
    call: &IncomingCall,
) {
    slot.replacement_muted =
        carried_mute(active, outgoing).then(|| call_waiting::waiting_key(call));
}

/// The replacement is the call ringing now, and what the window shows of
/// it.
pub(super) fn ring_replacement(slot: &mut CallSlot, call: IncomingCall) -> Ringing {
    let ringing = Ringing {
        start_muted: slot.replacement_muted.is_some(),
        peer: call.caller_name(),
        peer_id: call.caller_id().unwrap_or_default(),
    };
    slot.ringing = Some(call);
    ringing
}

#[cfg(test)]
#[path = "call_handover_logic_tests.rs"]
mod tests;
