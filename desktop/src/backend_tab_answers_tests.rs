// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A conversation's tab answers (TASK-1092): a meeting chat's come twice,
//! the middle tier's late, and a channel's or a chat's may come after the
//! next conversation's, so an earlier load's answer mustn't replace a later
//! one's in the same slot. Every answer is written through TabAnswers::take
//! (AppHostBackend::put_tabs).

use super::app_host::{TabAnswers, TabSlot};

fn take(answers: &TabAnswers, slot: TabSlot, ticket: u64, text: &str) -> Option<String> {
    answers.take(slot, ticket, text.to_string())
}

#[test]
fn a_slow_loads_late_answers_dont_replace_a_fast_ones_in_either_slot() {
    for slot in [TabSlot::Conversation, TabSlot::Meeting] {
        let mut answers = TabAnswers::default();
        // A (a meeting chat with a slow middle tier, or a channel) is
        // asked, then B (a plain chat) before A's answers come.
        let a = answers.ask(slot);
        let b = answers.ask(slot);
        // B's answer goes in; A's early and late ones, after it, don't.
        assert_eq!(
            take(&answers, slot, b, "B").as_deref(),
            Some("B"),
            "{slot:?}"
        );
        assert_eq!(take(&answers, slot, a, "A early"), None, "{slot:?}");
        assert_eq!(take(&answers, slot, a, "A late"), None, "{slot:?}");
        // Asking for A again makes its answers the ones that go in.
        let a2 = answers.ask(slot);
        assert_eq!(
            take(&answers, slot, a2, "A").as_deref(),
            Some("A"),
            "{slot:?}"
        );
        assert_eq!(take(&answers, slot, b, "B"), None, "{slot:?}");
    }
}

#[test]
fn each_slot_keeps_its_own_latest_load() {
    let mut answers = TabAnswers::default();
    // The call window's meeting chat, then the conversation's strip going
    // to another chat: the call window's answers still go in.
    let meeting = answers.ask(TabSlot::Meeting);
    let strip = answers.ask(TabSlot::Conversation);
    assert!(take(&answers, TabSlot::Meeting, meeting, "m").is_some());
    assert!(take(&answers, TabSlot::Conversation, strip, "c").is_some());
    // A channel's load in the strip replaces a chat's still to come, and a
    // chat's after it replaces the channel's.
    let channel = answers.ask(TabSlot::Conversation);
    assert_eq!(take(&answers, TabSlot::Conversation, strip, "chat"), None);
    assert!(take(&answers, TabSlot::Conversation, channel, "channel").is_some());
    let chat = answers.ask(TabSlot::Conversation);
    assert_eq!(
        take(&answers, TabSlot::Conversation, channel, "channel"),
        None
    );
    assert!(take(&answers, TabSlot::Conversation, chat, "chat").is_some());
    assert!(take(&answers, TabSlot::Meeting, meeting, "m").is_some());
}
