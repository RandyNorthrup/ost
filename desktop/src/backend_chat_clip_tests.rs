// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A clip message sent to a chat that isn't the one shown (TASK-0953: a new
//! chat's first message whose clip is stored after you've moved on) takes
//! nothing the open chat's compose box set, and leaves it to that chat.

use super::ChatRust;

const A: &str = "19:first-clip-a@thread.v2";
const B: &str = "19:first-clip-b@thread.v2";

/// B shown, its box having set a quote, Urgent and a schedule.
fn b_with_its_box() -> ChatRust {
    let mut chat = ChatRust::showing_for_tests(B);
    chat.reply_quote = Some(teams_cli::api::messages::Quote {
        message_id: "1797900000003".into(),
        sender_mri: "8:orgid:bbbb".into(),
        sender_name: "Bee".into(),
        preview: "for B".into(),
    });
    chat.next_importance = "urgent".into();
    chat.next_schedule_ms = Some(1_797_900_000_000);
    chat
}

#[test]
fn a_clip_to_another_chat_takes_nothing_of_the_open_chats_box() {
    let mut chat = b_with_its_box();
    let to_a = chat.clip_compose(A);
    assert!(to_a.quote.is_none() && to_a.importance.is_empty() && to_a.schedule_ms.is_none());
    // B's box keeps what it set, for B's own next send.
    let kept = chat.take_compose();
    assert_eq!(kept.quote.map(|q| q.preview), Some("for B".to_string()));
    assert_eq!(kept.importance, "urgent");
    assert!(kept.schedule_ms.is_some());
}

#[test]
fn a_clip_to_the_open_chat_takes_its_box() {
    let mut chat = b_with_its_box();
    let to_b = chat.clip_compose(B);
    assert_eq!(to_b.importance, "urgent");
    assert!(to_b.quote.is_some() && to_b.schedule_ms.is_some());
    assert!(chat.take_compose().quote.is_none());
}

#[test]
fn no_chat_takes_nothing() {
    let mut chat = b_with_its_box();
    assert!(chat.clip_compose("").quote.is_none());
    assert!(chat.take_compose().quote.is_some());
}
