// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A quit while a message waits to be scheduled (TASK-1002).

use super::super::back_draft;
use super::*;
use crate::backend::parse_drafts;
use serde_json::json;

fn message(chat: &str, text: &str, session: u64) -> RichBack {
    RichBack {
        chat: chat.into(),
        open: true,
        session,
        clip: serde_json::Value::Null,
        clip_files: Vec::new(),
        draft: back_draft(text, json!([]), json!(null), 1_900_000_000_000, "", None),
        loop_as_link: false,
    }
}

/// The message still waiting is its chat's draft after the quit, with its
/// time, ahead of what was typed there since. One Teams took, one back in
/// its box (each ticket dropped) and one of an account signed out since are
/// written nowhere. (One test: the list is the app's.)
#[test]
fn a_quit_puts_the_message_still_waiting_into_its_chats_draft() {
    let dir = std::env::temp_dir().join(format!("ost-on-its-way-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("drafts.json");
    let (waits, since) = ("19:waits-1002@thread.v2", "19:since-1002@thread.v2");
    let typed = json!({ since: { "text": "typed since", "time": 7 } });
    std::fs::write(&path, typed.to_string()).unwrap();

    let _waiting = [
        keep(Some(&message(waits, "<p>at nine</p>", 1))),
        keep(Some(&message(since, "<p>at ten</p>", 1))),
        keep(Some(&message(
            "19:other-1002@thread.v2",
            "<p>theirs</p>",
            2,
        ))),
        keep(None),
    ];
    drop(keep(Some(&message(
        "19:done-1002@thread.v2",
        "<p>done</p>",
        1,
    ))));
    let aside = |session| BackAside {
        dir: Some(dir.clone()),
        profile: None,
        account: None,
        sealed: false,
        same_session: session == 1,
    };
    into_drafts(aside);
    let drafts = parse_drafts(&std::fs::read_to_string(&path).unwrap());
    let mut chats: Vec<&str> = drafts.keys().map(String::as_str).collect();
    chats.sort_unstable();
    assert_eq!(chats, [since, waits]);
    assert_eq!(drafts[waits].text, "at nine");
    assert_eq!(drafts[waits].schedule_ms, 1_900_000_000_000);
    assert_eq!(drafts[since].text, "at ten\ntyped since");

    // Once: a second look finds nothing left.
    std::fs::remove_file(&path).unwrap();
    into_drafts(aside);
    assert!(!path.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The schedule holds its message from before its task until Teams took it
/// or its box has it again, and a quit asks for what's left once the event
/// loop is over (nothing saves a box's draft after that).
#[test]
fn a_schedule_holds_its_message_and_a_quit_asks_for_it() {
    let chat = include_str!("backend_chat.rs");
    let at = chat.find("pub(super) fn schedule_outgoing(").unwrap();
    let body = &chat[at..at + chat[at..].find("\n    }\n").unwrap()];
    let place = |what: &str| body.find(what).unwrap_or_else(|| panic!("{what}"));
    let held = place("let mut on_its_way = Some(on_its_way::keep(back.as_ref()));");
    let task = place("runtime().spawn(async move {");
    let taken = place("on_its_way = None;");
    let done = place("let _on_its_way = on_its_way;");
    let back = place("this.as_mut().give_back(b)");
    assert!(held < task && task < taken && taken < done && done < back);
    assert!(body[..taken].ends_with("outbox().release_files_of(&o);\n                "));

    let main = include_str!("main.rs");
    let quit = main.find("    backend::drafts_at_quit();\n").unwrap();
    let over = main.find("app.exec()").unwrap();
    assert!(over < quit, "after the event loop");
}
