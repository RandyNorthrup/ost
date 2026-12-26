// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! While pushes are dropped after a policy refusal (TASK-1153), what a
//! call push is to our calls: a new call's invitation never rings for the
//! account no longer signed in here; our calls' events still come.

use super::*;
use crate::account_restart::{CallPush, passes};

fn invitation(id: &str) -> String {
    format!(
        r#"{{"callNotification":{{"from":{{"id":"8:orgid:caller"}},"links":{{"attach":"https://x/{id}"}}}},"debugContent":{{"callId":"{id}","ecsEtag":"e"}}}}"#
    )
}

/// An invitation that names no call id (none in its debug content): told
/// by what it is alone.
const BARE_INVITATION: &str =
    r#"{"callNotification":{"from":{"id":"8:orgid:caller"},"links":{"attach":"https://x/bare"}}}"#;

/// A call's end as Teams pushes it (untagged: an answered call's).
fn end_of(id: &str) -> String {
    format!(
        r#"{{"body":{{"debugContent":{{"callId":"{id}"}},"callEnd":{{"code":0}}}},"url":"https://x/callEnd"}}"#
    )
}

/// The push loop's decision for `json` with the slot as it is.
fn taken(slot: &CallSlot, json: &str) -> bool {
    passes(true, true, slot.push_of(json), slot.has_call())
}

#[test]
fn a_new_calls_invitation_never_passes_a_refusal_our_calls_events_do() {
    let mut slot = CallSlot::default();
    // A call of ours, ringing (one a unit test can build: an answered,
    // placed or held call can't be).
    slot.ringing = Some(IncomingCall::parse(&invitation("ours")).expect("an invitation"));
    assert!(slot.has_call());
    assert!(
        !taken(&slot, BARE_INVITATION),
        "an invitation naming no call, with a call of ours on, rings nothing"
    );
    assert_eq!(slot.push_of(BARE_INVITATION), CallPush::Invitation);
    assert_eq!(slot.push_of(&invitation("new")), CallPush::Invitation);
    assert!(
        !taken(&slot, &invitation("new")),
        "an unrelated call's invitation, with a call of ours on, rings nothing"
    );
    assert_eq!(slot.push_of(&end_of("ours")), CallPush::OfOurs);
    assert!(taken(&slot, &end_of("ours")), "our call's end comes");
    assert_eq!(slot.push_of(&end_of("theirs")), CallPush::OfAnother);
    assert!(
        !taken(&slot, &end_of("theirs")),
        "another call's end doesn't"
    );
    let unnamed = r#"{"url":"https://x/conversation/rosterUpdate","body":{}}"#;
    assert_eq!(slot.push_of(unnamed), CallPush::Unnamed);
    assert!(
        taken(&slot, unnamed),
        "naming no call, with a call on: it comes"
    );
    // Without a call: nothing of the account before.
    let free = CallSlot::default();
    assert!(!free.has_call());
    assert!(!taken(&free, &invitation("new")), "no ring");
    assert!(!taken(&free, unnamed));
    // Not dropped: the same invitation rings as ever.
    assert!(passes(false, true, free.push_of(&invitation("new")), false));
}

#[test]
fn a_held_calls_end_counts_as_ours() {
    // (A held call can't be built here: by the source.)
    let src = include_str!("backend.rs");
    let f = &src[src
        .find("    fn has_call(&self) -> bool {")
        .expect("has_call")..];
    let f = &f[..f.find("\n    }\n").unwrap()];
    assert!(
        f.contains("call_waiting::held_count(self) > 0"),
        "a held call alone is a call we have"
    );
    let p = &src[src
        .find("    fn push_of(&self, json: &str)")
        .expect("push_of")..];
    let p = &p[..p.find("\n    }\n").unwrap()];
    assert!(
        p.contains("call_waiting::held_ids(self).iter().any(|h| h == id)"),
        "a held call's events are ours by its id"
    );
    // The invitation test is on_call_event's own, after a replacement's.
    let replacement = p.find("replacement_invitation(json)").unwrap();
    let invitation = p.find("IncomingCall::parse(json).is_some()").unwrap();
    assert!(replacement < invitation);
}
