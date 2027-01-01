// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What is done to a group chat (its name, its people) goes to the chat
//! its view names, never to the one open in the main window: a chat's own
//! window mostly shows another. The QML side, which names it:
//! desktop/tests/tst_chat_window_own_chat.qml.

use super::{ChatRust, server_timelines};

const OPEN: &str = "19:0123456789abcdef0123456789abcdef@thread.v2";
const OTHER: &str = "19:fedcba9876543210fedcba9876543210@thread.v2";

/// The method `name` in backend_chat.rs, its signature included.
fn method(name: &str) -> &'static str {
    let src = include_str!("backend_chat.rs");
    let at = ["    pub fn ", "    pub(super) fn "]
        .iter()
        .find_map(|p| src.find(&format!("{p}{name}(")))
        .unwrap_or_else(|| panic!("no fn {name} in backend_chat.rs"));
    let b = &src[at..];
    &b[..b.find("\n    }\n").unwrap()]
}

/// Only the open chat is the open one: another chat's new name isn't shown
/// in its header, nor is its roster loaded again for another's. No chat is
/// never "the open one", with none open either.
#[test]
fn another_chat_is_not_the_open_one() {
    let shown = ChatRust::showing_for_tests(OPEN);
    assert!(shown.is_open(OPEN));
    assert!(!shown.is_open(OTHER));
    assert!(!shown.is_open(""));
    let none = ChatRust::showing_for_tests("");
    assert!(!none.is_open(""));
    assert!(!none.is_open(OTHER));
}

/// Each call takes its chat from its caller, does nothing without one, and
/// sends that one to Teams.
#[test]
fn a_chats_name_and_people_are_changed_in_the_chat_named() {
    for (name, sent) in [
        ("rename_chat", "set_chat_topic(&client, chat_id, "),
        ("add_chat_members", "add_chat_members(&client, chat_id, "),
        (
            "remove_chat_member",
            "remove_chat_member(&client, chat_id, ",
        ),
    ] {
        let m = method(name);
        assert!(m.contains("chat_id: &QString"), "{name} is told its chat");
        assert!(
            m.contains("let chat_id = chat_id.to_string();"),
            "{name} uses it"
        );
        assert!(m.contains("chat_id.is_empty()"), "{name} without one");
        // (A rename's answer asks whether its chat is the open one.)
        let (asked, task) = m.split_once("runtime().spawn(").unwrap();
        assert!(!asked.contains("current_chat_id"), "{name}: the open chat");
        // (Each try of it, a hold waited out, borrows that same id.)
        let lent = task.find(" = (&chat_id, &").unwrap();
        assert!(task.find(sent).unwrap() > lent, "{name} sends it");
    }
}

/// What the main window shows of its own chat follows only a change to it.
#[test]
fn only_the_open_chat_shows_the_change() {
    let rename = method("rename_chat");
    let (asked, answered) = rename.split_once("runtime().spawn(").unwrap();
    assert!(asked.contains("let open = self.rust().is_open(&chat_id);"));
    let shown = asked.rfind("        if open {\n").unwrap();
    assert_eq!(asked.matches("set_current_chat_name(").count(), 1);
    assert!(asked.find("set_current_chat_name(").unwrap() > shown);
    // (The answer: a saved one only over its own chat, a failed one as
    // after_rename says, failed_actions_tests.rs.)
    assert_eq!(answered.matches("set_current_chat_name(").count(), 2);
    assert!(answered.contains("back.filter(|_| open == chat_id)"));
    // The name to go back to is that chat's, not the open one's.
    assert!(asked.contains("call_chat_name(&self.rust().chats, &chat_id)"));
    let roster = method("roster_changed");
    let shown = roster.find("if self.rust().is_open(chat_id) {").unwrap();
    assert!(roster.find("load_chat_members()").unwrap() > shown);
    for name in ["add_chat_members", "remove_chat_member"] {
        let m = method(name);
        assert!(m.contains("roster_changed(&chat_id)"), "{name}");
        assert!(!m.contains("load_chat_members()"), "{name}");
    }
}

/// A message's action (its link, who read it, its edit, delete, reaction
/// and pin) goes to the chat that shows the message: a chat's own window's
/// with another chat open, and with none.
#[test]
fn a_message_in_a_chats_own_window_is_its_chats() {
    let view = |id: &str| teams_cli::api::messages::MessageView {
        id: id.into(),
        ..Default::default()
    };
    // (Ids and chats of this test's own: the timelines are the process's.)
    let (open, own) = ("19:own-chat-open@thread.v2", "19:own-chat-own@thread.v2");
    {
        let mut t = server_timelines().lock().unwrap();
        t.insert(open.into(), vec![view("1797900000101")]);
        t.insert(format!("win:{own}"), vec![view("1797900000102")]);
    }
    for shown in [open, ""] {
        let mut c = ChatRust::showing_for_tests(shown);
        c.thread_windows = vec![format!("win:{own}")];
        assert_eq!(c.chat_of("1797900000102"), own, "open: {shown:?}");
    }
    let mut c = ChatRust::showing_for_tests(open);
    c.thread_windows = vec![format!("win:{own}")];
    assert_eq!(c.chat_of("1797900000101"), open);
    // (Shown nowhere: the open chat's, as before.)
    assert_eq!(c.chat_of("1797900000103"), open);
    let mut t = server_timelines().lock().unwrap();
    t.remove(open);
    t.remove(&format!("win:{own}"));
    drop(t);
    for name in ["copy_message_link", "load_message_readers"] {
        let m = method(name);
        assert!(m.contains("self.chat_of(&"), "{name}");
        assert!(!m.contains("current_chat_id"), "{name}: the open chat");
    }
}

/// Each says how it went, for the chat's own window: done, or why not.
#[test]
fn a_chats_own_window_is_told_how_it_went() {
    for (name, change) in [
        ("rename_chat", "\"name\""),
        ("add_chat_members", "\"people\""),
        ("remove_chat_member", "\"people\""),
    ] {
        let m = method(name);
        let told = |end: &str| {
            m.matches(&format!("tell_chat_changed(&chat_id, {change}, {end}"))
                .count()
        };
        let (done, not) = if name == "rename_chat" {
            ("&has.unwrap_or(topic), \"\")", "\"\", &line)")
        } else {
            ("\"\", \"\")", "\"\", &text)")
        };
        assert_eq!(told(done), 1, "{name}, done");
        assert_eq!(told(not), 1, "{name}, not done");
    }
    // A name that wasn't saved is back in the box of the window that sent
    // it, also when that isn't the open chat's (TASK-1013).
    let answered = method("rename_chat")
        .split_once("RenameAfter::Told {")
        .unwrap()
        .1;
    assert!(answered.contains("Some(why) => this.as_mut().rename_failed("));
}
