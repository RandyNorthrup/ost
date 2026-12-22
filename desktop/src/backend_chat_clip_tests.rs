// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A clip message sent to a chat that isn't the one shown (TASK-0953: a new
//! chat's first message whose clip is stored after you've moved on) takes
//! nothing the open chat's compose box set, and leaves it to that chat; it
//! goes with the quote, delivery option and schedule its own chat's box had
//! set, kept with that chat's saved draft, as its box's Send would.

use super::super::Draft;
use super::{ChatRust, compose_outgoing};
use std::collections::HashMap;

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

fn a_quote() -> teams_cli::api::messages::Quote {
    teams_cli::api::messages::Quote {
        message_id: "1797900000001".into(),
        sender_mri: "8:orgid:aaaa".into(),
        sender_name: "Ay".into(),
        preview: "for A".into(),
    }
}

/// B shown (its box set its own), A's first message's draft kept with what
/// A's box had set when you left it.
fn a_left_with(draft: Draft) -> ChatRust {
    let mut chat = b_with_its_box();
    chat.drafts = Some(HashMap::from([(A.to_string(), draft)]));
    chat
}

fn a_draft() -> Draft {
    Draft {
        text: "hi A".into(),
        html: "<p>hi A</p>".into(),
        ..Default::default()
    }
}

/// What goes to A, built as send_with_clip_to builds it (send_composed:
/// the schedule is taken off for Teams' scheduled messages).
fn sent_to_a(chat: &mut ChatRust) -> (teams_cli::api::outbox::Outgoing, Option<i64>) {
    let mut compose = chat.clip_compose(A);
    compose.ams_refs = vec!["clip-1".into()];
    let schedule = compose.schedule_ms.take();
    let o = compose_outgoing(A, A.into(), "<p>hi A</p>".into(), String::new(), compose);
    (o, schedule)
}

/// B's box keeps what it set, for B's own next send.
fn bs_box_untouched(chat: &mut ChatRust) {
    let kept = chat.take_compose();
    assert_eq!(kept.quote.map(|q| q.preview), Some("for B".to_string()));
    assert_eq!(kept.importance, "urgent");
    assert_eq!(kept.schedule_ms, Some(1_797_900_000_000));
}

#[test]
fn a_clip_to_a_chat_not_open_goes_with_its_drafts_quote() {
    let mut chat = a_left_with(Draft {
        quote: Some(a_quote()),
        ..a_draft()
    });
    let (o, schedule) = sent_to_a(&mut chat);
    assert_eq!(o.conversation_id, A);
    assert_eq!(o.quote.as_ref().map(|q| q.preview.as_str()), Some("for A"));
    assert!(o.content.contains("1797900000001"), "{}", o.content);
    assert!(o.importance.is_empty() && schedule.is_none());
    assert_eq!(o.ams_references, vec!["clip-1".to_string()]);
    // A's draft is as it was (send_composed clears it once the message
    // goes; it stays whole when the send refuses).
    let d = &chat.drafts.as_ref().unwrap()[A];
    assert_eq!(d.quote.as_ref().map(|q| q.preview.as_str()), Some("for A"));
    assert_eq!(d.text, "hi A");
    bs_box_untouched(&mut chat);
}

#[test]
fn a_clip_to_a_chat_not_open_goes_urgent_as_its_draft_was() {
    let mut chat = a_left_with(Draft {
        importance: "urgent".into(),
        ..a_draft()
    });
    let (o, schedule) = sent_to_a(&mut chat);
    assert_eq!(o.importance, "urgent");
    assert!(o.quote.is_none() && schedule.is_none());
    assert_eq!(chat.drafts.as_ref().unwrap()[A].importance, "urgent");
    bs_box_untouched(&mut chat);
}

#[test]
fn a_clip_to_a_chat_not_open_is_scheduled_as_its_draft_was() {
    let mut chat = a_left_with(Draft {
        schedule_ms: 1_900_000_000_000,
        ..a_draft()
    });
    let (o, schedule) = sent_to_a(&mut chat);
    // Scheduled for then, not sent now.
    assert_eq!(schedule, Some(1_900_000_000_000));
    assert!(o.quote.is_none() && o.importance.is_empty());
    assert_eq!(
        chat.drafts.as_ref().unwrap()[A].schedule_ms,
        1_900_000_000_000
    );
    bs_box_untouched(&mut chat);
}

#[test]
fn a_clip_to_a_chat_not_open_without_a_draft_takes_nothing() {
    let mut chat = b_with_its_box();
    let (o, schedule) = sent_to_a(&mut chat);
    assert!(o.quote.is_none() && o.importance.is_empty() && schedule.is_none());
    bs_box_untouched(&mut chat);
}
