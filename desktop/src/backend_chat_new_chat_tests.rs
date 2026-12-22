// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A made chat's announcement order (NEW_CHAT_MADE_ORDER, TASK-0946): what
//! waits for a new chat (a call) is bound to new_chat_answered, which comes
//! after the chat opens and before the chat list has its row. The QML
//! tests' fake backend must follow the same order, or they'd pass against a
//! backend that doesn't exist (as they once did, with the row there at once).

use super::{NEW_CHAT_MADE, NEW_CHAT_MADE_ORDER, NewChatStep};

/// Each step's name in the QML fake (desktop/tests/tst_call_in_one_on_one.qml).
fn qml_name(step: NewChatStep) -> &'static str {
    match step {
        NewChatStep::Select => "select",
        NewChatStep::Created => "groupChatCreated",
        NewChatStep::Answered => "newChatAnswered",
        NewChatStep::Reload => "reloadChats",
    }
}

fn at(step: NewChatStep) -> usize {
    NEW_CHAT_MADE_ORDER
        .iter()
        .position(|s| *s == step)
        .expect("every step is announced")
}

#[test]
fn a_made_chat_is_open_before_its_answer_and_listed_after() {
    assert!(at(NewChatStep::Select) < at(NewChatStep::Answered));
    assert!(at(NewChatStep::Created) < at(NewChatStep::Answered));
    assert!(at(NewChatStep::Answered) < at(NewChatStep::Reload));
    assert_eq!(NEW_CHAT_MADE, "made");
}

#[test]
fn the_qml_fake_backend_announces_in_the_same_order() {
    let fake = include_str!("../tests/tst_call_in_one_on_one.qml");
    let names: Vec<String> = NEW_CHAT_MADE_ORDER
        .iter()
        .map(|s| format!("\"{}\"", qml_name(*s)))
        .collect();
    let line = format!("readonly property var madeOrder: [{}]", names.join(", "));
    assert!(
        fake.contains(&line),
        "tst_call_in_one_on_one.qml's fake must announce a made chat as ChatBackend does: {line}"
    );
}
