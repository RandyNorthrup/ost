// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The pre-join's preheated call: what the window is told of Phone audio
//! and whether the call is still the window's, decided apart from the live
//! call and the Qt thread (TASK-0943.07). preheat_for_prejoin asks these
//! and applies what they say.

use super::*;
use teams_cli::calling::phone_audio::{has_meeting_details, prejoin_fallback, prejoin_pstn};

/// Whether the pre-join offers Phone audio, decided once: from the
/// meeting's latest details as soon as they can tell, else from what they
/// say of PSTN conferencing when the wait for them is over.
#[derive(Debug, Default)]
pub(super) struct PhoneChoice {
    latest: Option<serde_json::Value>,
    decided: bool,
}

impl PhoneChoice {
    /// It is decided: nothing that comes later changes it.
    pub(super) fn decided(&self) -> bool {
        self.decided
    }

    /// The meeting answered the join with these details.
    pub(super) fn answered(&mut self, details: &serde_json::Value) {
        self.latest = Some(details.clone());
    }

    /// Decide from the latest details, if they can tell: Some only then,
    /// and only the first time.
    pub(super) fn settle(&mut self) -> Option<bool> {
        if !self.decided
            && let Some(available) = self.latest.as_ref().and_then(|d| prejoin_pstn(d, false))
        {
            self.decided = true;
            return Some(available);
        }
        None
    }

    /// An update of the meeting: its details, when it has any, are the
    /// latest now, and may settle it. One without details changes nothing.
    pub(super) fn updated(&mut self, update: serde_json::Value) -> Option<bool> {
        if has_meeting_details(&update) {
            self.latest = Some(update);
            return self.settle();
        }
        None
    }

    /// The wait for the details is over: decided from the latest there are
    /// (none: not offered).
    pub(super) fn fall_back(&mut self) -> bool {
        self.decided = true;
        prejoin_fallback(self.latest.as_ref())
    }
}

/// Whether the call tagged `tag` is still the pre-join's: its page is the
/// one open (`current`) and the slot still holds it. Not once the pre-join
/// was closed or opened again, or Join now took it: then nothing more is
/// told for it, and its answer is left. Checked under the slot's lock.
pub(super) fn is_ours(slot: &CallSlot, current: bool, tag: &str) -> bool {
    current && slot.preheat.as_ref().is_some_and(|p| p.tag == tag)
}

/// A call event that is of the call tagged `tag`: another call's or
/// meeting's says nothing of this one.
pub(super) fn own_event(json: &str, tag: &str) -> Option<serde_json::Value> {
    let v = serde_json::from_str::<serde_json::Value>(json).ok()?;
    if v["callTag"].as_str() != Some(tag) {
        return None;
    }
    Some(v)
}

/// What to do with the placed call's answer.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Answer<C, E> {
    /// The pre-join's call is up: kept for Join now.
    Preheated(C),
    /// It was withdrawn while it was being placed: left at once, or it
    /// would stay in the meeting.
    Withdrawn(C),
    /// Withdrawn, and there is no call: nothing is left to do.
    Nothing,
    /// It couldn't be placed: the pre-join goes on without it.
    Failed(E),
}

/// The answer to placing the call, by whether it is still the pre-join's
/// ([`is_ours`], under the same lock).
pub(super) fn answer<C, E>(placed: Result<C, E>, ours: bool) -> Answer<C, E> {
    match placed {
        Ok(call) if ours => Answer::Preheated(call),
        Ok(call) => Answer::Withdrawn(call),
        Err(_) if !ours => Answer::Nothing,
        Err(e) => Answer::Failed(e),
    }
}

/// The call couldn't be placed: it isn't being placed any more, so Join
/// now doesn't wait for it but joins afresh.
pub(super) fn placing_failed(slot: &mut CallSlot, tag: &str) {
    if let Some(p) = slot.preheat.as_mut().filter(|p| p.tag == tag) {
        p.cancel = None;
    }
}

#[cfg(test)]
#[path = "prejoin_call_logic_tests.rs"]
mod tests;
