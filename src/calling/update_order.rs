// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The order of a conversation's updates (TASK-1286). The conversation's
//! answer to a start or join and each conversationUpdate after it carry a
//! `sequenceNumber`. Teams' web client (26334) keeps the newest one per call
//! and leaves an update with a lower one out whole: its links, the meeting's
//! timer and notes, a live event's phase. An update without a number counts
//! as -1. The numbers inside single states (a timer's, a live event's
//! `seqNum`) aren't compared; Teams only sends them back with its own.

use serde_json::Value;

/// An update without a number, and a call that hasn't had one.
const NONE: i64 = -1;

/// The newest update a call has had. A new call (the same meeting joined
/// again) starts anew.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateOrder(i64);

impl Default for UpdateOrder {
    fn default() -> Self {
        Self(NONE)
    }
}

impl UpdateOrder {
    /// From the service's answer to a call's create or join request.
    pub fn from_answer(answer: &Value) -> Self {
        Self(number(answer.get("sequenceNumber")).max(number(
            answer.pointer("/conversationResponse/sequenceNumber"),
        )))
    }

    /// Whether `event` is a conversationUpdate older than one the call has
    /// had, to be left out; else it's the newest from now on. Any other
    /// event is never late.
    pub fn is_late(&mut self, event: &Value) -> bool {
        if !is_update(event) {
            return false;
        }
        let n = number(event.pointer("/body/sequenceNumber"));
        if n < self.0 {
            tracing::info!(
                number = n,
                newest = self.0,
                "an older conversation update came late"
            );
            return true;
        }
        self.0 = n;
        false
    }
}

/// Whether `event` is a conversationUpdate without a number: whether it's
/// older than one with a number can't be told.
pub(super) fn is_unnumbered(event: &Value) -> bool {
    is_update(event) && number(event.pointer("/body/sequenceNumber")) == NONE
}

pub(super) fn is_update(event: &Value) -> bool {
    event
        .get("callAgentPath")
        .and_then(Value::as_str)
        .is_some_and(|p| p.starts_with("conversation/conversationUpdate"))
}

fn number(n: Option<&Value>) -> i64 {
    n.and_then(Value::as_i64)
        .filter(|n| *n >= 0)
        .unwrap_or(NONE)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    fn update(number: Value) -> Value {
        json!({ "callAgentPath": "conversation/conversationUpdate/", "body": { "sequenceNumber": number } })
    }

    #[test]
    fn only_an_older_update_is_late() {
        let mut order = UpdateOrder::default();
        for (n, late) in [
            // Before the first number an update without one counts too.
            (Value::Null, false),
            (json!(0), false),
            (json!(3), false),
            // The same again (sent twice), a newer one, an older one.
            (json!(3), false),
            (json!(7), false),
            (json!(6), true),
            // Without a number, once there was one.
            (Value::Null, true),
            (json!("8"), true),
            (json!(-5), true),
            // The late ones changed nothing.
            (json!(7), false),
            (json!(8), false),
        ] {
            assert_eq!(order.is_late(&update(n.clone())), late, "{n}");
        }
        let bare = json!({ "callAgentPath": "conversation/conversationUpdate/" });
        assert!(order.is_late(&bare));
    }

    #[test]
    fn other_events_have_an_order_of_their_own() {
        let mut order = UpdateOrder::from_answer(&json!({ "sequenceNumber": 9 }));
        for path in ["conversation/rosterUpdate/", "call/acceptance/", ""] {
            let other = json!({ "callAgentPath": path, "body": { "sequenceNumber": 2 } });
            assert!(!order.is_late(&other), "{path}");
        }
        assert!(!order.is_late(&json!({ "body": { "sequenceNumber": 40 } })));
        assert_eq!(order, UpdateOrder(9), "none of them is the newest update");
    }

    /// The join's answer is the first of the row; the same meeting joined
    /// again starts anew, however far the last call's numbers had come.
    #[test]
    fn a_call_starts_from_its_own_answer() {
        for answer in [
            json!({ "sequenceNumber": 4 }),
            json!({ "conversationResponse": { "sequenceNumber": 4 } }),
        ] {
            let mut order = UpdateOrder::from_answer(&answer);
            assert!(order.is_late(&update(json!(3))), "{answer}");
            assert!(!order.is_late(&update(json!(4))), "{answer}");
            assert!(!order.is_late(&update(json!(90))), "{answer}");
            let mut again = UpdateOrder::from_answer(&answer);
            assert!(!again.is_late(&update(json!(5))), "{answer}");
        }
        assert_eq!(UpdateOrder::from_answer(&json!({})), UpdateOrder::default());
        assert_eq!(UpdateOrder::from_answer(&json!([])), UpdateOrder::default());
    }
}
