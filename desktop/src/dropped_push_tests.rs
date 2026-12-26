// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! While pushes are dropped after a policy refusal (TASK-1153): a call
//! event passes while we have a call, unless it's a new call; a new call
//! never rings for the account no longer signed in here.

use super::*;
use crate::account_restart::passes;

fn invitation(id: &str) -> String {
    format!(
        r#"{{"callNotification":{{"from":{{"id":"8:orgid:caller"}},"links":{{"attach":"https://x/{id}"}}}},"debugContent":{{"callId":"{id}","ecsEtag":"e"}}}}"#
    )
}

/// A call's end as Teams pushes it (untagged: an answered call's).
fn end_of(id: &str) -> String {
    format!(
        r#"{{"body":{{"debugContent":{{"callId":"{id}"}},"callEnd":{{"code":0}}}},"url":"https://x/callEnd"}}"#
    )
}

/// A transfer replacing the call we're in: its body is the new call's
/// invitation.
fn replacement() -> String {
    format!(
        r#"{{"callAgentPath":"call/replacement/","body":{}}}"#,
        invitation("replacing")
    )
}

/// A call on one of the account's devices (Teams' user call entry).
const ON_ANOTHER_DEVICE: &str = r#"{"correlationId":"c1","conversationController":"https://cc/conv/1","participants":["8:orgid:a","8:orgid:b"]}"#;

/// The push loop's decision for `json` with the slot as it is.
fn taken(slot: &CallSlot, json: &str) -> bool {
    passes(true, true, is_new_call(json), slot.has_call())
}

fn call(id: &str) -> IncomingCall {
    IncomingCall::parse(&invitation(id)).expect("an invitation")
}

#[test]
fn a_new_call_never_passes_a_refusal_a_call_we_have_does() {
    // Ringing (the calls a unit test can build: an answered, placed or
    // held call can't be).
    let slot = CallSlot {
        ringing: Some(call("ours")),
        ..CallSlot::default()
    };
    assert!(slot.has_call());
    assert!(
        !taken(&slot, &invitation("new")),
        "an unrelated call's invitation, with a call of ours on, rings nothing"
    );
    assert!(
        !taken(&slot, ON_ANOTHER_DEVICE),
        "nor does a call on the account's other devices"
    );
    assert!(taken(&slot, &end_of("ours")), "our call's end comes");
    assert!(
        taken(&slot, &end_of("theirs")),
        "an end on_call_event sorts out itself"
    );
    assert!(
        taken(&slot, &replacement()),
        "a transfer replacing the call we have comes"
    );
    // The second call waiting with its toast: its end comes.
    let waiting = CallSlot {
        waiting: Some(call("second")),
        ..CallSlot::default()
    };
    assert!(waiting.has_call());
    assert!(
        taken(&waiting, &end_of("second")),
        "a waiting call's end comes"
    );
    // Our answer out, the call not up yet: its end comes.
    let answering = CallSlot {
        answering: Some("answered".into()),
        ..CallSlot::default()
    };
    assert!(answering.has_call());
    assert!(
        taken(&answering, &end_of("answered")),
        "an answering call's end comes"
    );
    // Without a call: nothing of the account before, a replacement neither
    // (it would be answered at once).
    let free = CallSlot::default();
    assert!(!free.has_call());
    assert!(!taken(&free, &invitation("new")), "no ring");
    assert!(
        !taken(&free, &replacement()),
        "no replacement without a call"
    );
    assert!(!taken(&free, &end_of("any")));
    // Not dropped: the same invitation rings as ever.
    assert!(passes(false, true, is_new_call(&invitation("new")), false));
}

#[test]
fn a_held_call_alone_is_a_call_we_have() {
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
}
