// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The App host domain's decisions, apart from its Qt glue
//! (backend_app_host.rs), so they're measured and unit-tested.

use serde_json::json;

/// Where a conversation's tabs are answered: the conversation's strip
/// (channel_tabs_json) or the call window's (meeting_tabs_json).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TabSlot {
    Conversation = 0,
    Meeting = 1,
}

/// The latest load asked for in each tab slot (TASK-1092): an answer to an
/// earlier one, which comes after a later one's (a meeting chat's middle
/// tier is slow), mustn't replace it. And the account and conversation each
/// slot last had a whole answer for: a refresh of it gets no early
/// (thread-only) answer, which would take its middle-tier tabs away, and an
/// open app's page with them, until the whole one comes.
#[derive(Default, Debug)]
pub(crate) struct TabAnswers {
    asked: [u64; 2],
    whole: [(String, String); 2],
    /// The last whole answer's text in each slot (for `whole`'s
    /// conversation): a refresh whose read fails shows it again, with the
    /// error (TASK-1119).
    shown: [String; 2],
}

/// One answer for a tab slot: the account and conversation it's for,
/// whether it's the early one (the thread's tabs before the middle tier's)
/// or an error, and its JSON.
pub(crate) struct TabAnswer {
    pub(crate) account: String,
    pub(crate) conversation: String,
    pub(crate) early: bool,
    pub(crate) failed: bool,
    pub(crate) text: String,
}

impl TabAnswer {
    /// Whether it's still `account`'s to see: an answer read for the
    /// account before isn't shown to the one signed in since.
    pub(crate) fn is_for(&self, account: &str) -> bool {
        self.account == account
    }
}

impl TabAnswers {
    /// A new load into `slot`: its ticket.
    pub(crate) fn ask(&mut self, slot: TabSlot) -> u64 {
        self.asked[slot as usize] += 1;
        self.asked[slot as usize]
    }
    /// `ticket`'s answer's text, if it goes into `slot`: not when a later
    /// load's answer is there or coming, nor an early one for the account's
    /// conversation the slot already has a whole answer for. An error for
    /// that conversation (a refresh whose read failed) keeps the tabs it
    /// shows, with the error added; a first load's error shows no tabs.
    pub(crate) fn take(&mut self, slot: TabSlot, ticket: u64, answer: TabAnswer) -> Option<String> {
        let i = slot as usize;
        if self.asked[i] != ticket {
            return None;
        }
        let whose = (answer.account, answer.conversation);
        if answer.early {
            if self.whole[i] == whose {
                return None;
            }
        } else if answer.failed {
            if self.whole[i] == whose
                && let Some(kept) = with_error(&self.shown[i], &answer.text)
            {
                return Some(kept);
            }
            // (No tabs shown: the next load's early answer goes in.)
            self.whole[i] = Default::default();
            self.shown[i].clear();
        } else {
            self.whole[i] = whose;
            self.shown[i] = answer.text.clone();
        }
        Some(answer.text)
    }
    /// `slot` shows no tabs any more: its next load is a first one.
    pub(crate) fn forget(&mut self, slot: TabSlot) {
        self.whole[slot as usize] = Default::default();
        self.shown[slot as usize].clear();
    }
}

/// The tabs answer `shown` with `failed`'s error added (its "error", else
/// "failed"); None when `shown` isn't an answer object.
fn with_error(shown: &str, failed: &str) -> Option<String> {
    let mut kept: serde_json::Value = serde_json::from_str(shown).ok()?;
    let error = serde_json::from_str::<serde_json::Value>(failed)
        .ok()
        .and_then(|v| v.get("error").cloned())
        .unwrap_or_else(|| json!("failed"));
    kept.as_object_mut()?.insert("error".into(), error);
    Some(kept.to_string())
}
