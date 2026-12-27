// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The pre-join's preheated call: what the window is told of Phone audio,
//! decided apart from the live call and the Qt thread (TASK-0943.07).
//! preheat_for_prejoin asks these and applies what they say.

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

#[cfg(test)]
#[path = "prejoin_call_logic_tests.rs"]
mod tests;
