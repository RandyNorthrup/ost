// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A new chat's first message whose clip is stored after you've moved on
//! (TASK-0953) goes with the quote, delivery option and schedule its own
//! box had set when you left it, as FirstMessageClip.qml holds them and
//! hands them to send_with_clip_to ({quote, importance, scheduleAt}), as
//! its box's Send would take them; nothing of the open chat's box.

use super::{compose_outgoing, options_compose};
use serde_json::json;

const A: &str = "19:first-clip-a@thread.v2";

/// What goes to A with `options`, built as send_with_clip_to builds it
/// (send_composed: the schedule is taken off for Teams' scheduled send).
fn sent_to_a(options: serde_json::Value) -> (teams_cli::api::outbox::Outgoing, Option<i64>) {
    let mut compose = options_compose(&options);
    compose.ams_refs = vec!["clip-1".into()];
    let schedule = compose.schedule_ms.take();
    let o = compose_outgoing(A, A.into(), "<p>hi A</p>".into(), String::new(), compose);
    (o, schedule)
}

/// The quote as the box holds it (root.quoting, setReplyQuote's form).
fn a_quote() -> serde_json::Value {
    json!({
        "message_id": "1797900000001",
        "sender_mri": "8:orgid:aaaa",
        "sender_name": "Ay",
        "preview": "for A"
    })
}

#[test]
fn a_held_first_message_goes_with_its_own_quote() {
    let (o, schedule) = sent_to_a(json!({ "quote": a_quote(), "importance": "", "scheduleAt": 0 }));
    assert_eq!(o.conversation_id, A);
    assert_eq!(o.quote.as_ref().map(|q| q.preview.as_str()), Some("for A"));
    assert!(o.content.contains("1797900000001"), "{}", o.content);
    assert!(o.importance.is_empty() && schedule.is_none());
    assert_eq!(o.ams_references, vec!["clip-1".to_string()]);
}

#[test]
fn a_held_first_message_goes_urgent_as_its_box_was() {
    let (o, schedule) =
        sent_to_a(json!({ "quote": null, "importance": "urgent", "scheduleAt": 0 }));
    assert_eq!(o.importance, "urgent");
    assert!(o.quote.is_none() && schedule.is_none());
    // Only Teams' delivery options.
    let (o, _) = sent_to_a(json!({ "importance": "loud" }));
    assert!(o.importance.is_empty());
}

#[test]
fn a_held_first_message_is_scheduled_as_its_box_was() {
    // (The box's scheduleAt is a JS number of milliseconds.)
    let (o, schedule) =
        sent_to_a(json!({ "quote": null, "importance": "", "scheduleAt": 1_900_000_000_000.0 }));
    // Scheduled for then, not sent now.
    assert_eq!(schedule, Some(1_900_000_000_000));
    assert!(o.quote.is_none() && o.importance.is_empty());
}

#[test]
fn a_held_first_message_with_nothing_set_takes_nothing() {
    let (o, schedule) = sent_to_a(json!({}));
    assert!(o.quote.is_none() && o.importance.is_empty() && schedule.is_none());
    let (o, schedule) = sent_to_a(json!({ "quote": null, "importance": "", "scheduleAt": 0 }));
    assert!(o.quote.is_none() && o.importance.is_empty() && schedule.is_none());
}
