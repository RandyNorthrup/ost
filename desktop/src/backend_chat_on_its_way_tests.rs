// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A message on its way to Teams' scheduled ones: its row, and a quit
//! while it waits (TASK-1002).

use super::super::{back_draft, new_outgoing};
use super::*;
use crate::backend::{chat_logic, parse_drafts};
use crate::scheduled_cancels as cancels;
use cxx_qt_lib::QString;
use serde_json::json;

/// The tests that use the app's one list, one at a time (its rows are
/// decorated with the cancels').
fn alone() -> tokio::sync::MutexGuard<'static, ()> {
    let one = crate::user_actions::TEST_LOCK.blocking_lock();
    cancels::reset_for_test(None);
    one
}

const AT: i64 = 1_900_000_000_000;

fn outgoing(chat: &str, html: &str) -> outbox::Outgoing {
    let (chat_id, html) = (chat.to_string(), html.to_string());
    let none = String::new;
    new_outgoing(
        &QString::default(),
        chat,
        chat_id,
        html,
        none(),
        None,
        none(),
    )
}

/// `rows` as scheduledJson of `chat` has them again now.
fn again(chat: &str, rows: &[Value], stale: bool) -> Vec<Value> {
    let json = serde_json::to_string(rows).unwrap();
    serde_json::from_str(&chat_logic::redecorated(&json, Some(chat), &[], stale)).unwrap()
}

/// The same: each one's id, its words and its state.
fn shown(chat: &str, rows: Vec<Value>) -> Vec<(String, String, String)> {
    let rows = again(chat, &rows, false);
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    rows.iter()
        .map(|r| (row_id(r), text(&r["message"]["text"]), text(&r["cancel"])))
        .collect()
}

fn listed_row(id: &str, at: i64, words: &str) -> Value {
    json!({ "id": id, "conversation": "c", "send_at_ms": at, "message": { "text": words } })
}

fn message(chat: &str, text: &str, session: u64) -> RichBack {
    RichBack {
        chat: chat.into(),
        open: true,
        own_window: false,
        session,
        clip: serde_json::Value::Null,
        clip_files: Vec::new(),
        draft: back_draft(text, json!([]), json!(null), 1_900_000_000_000, "", None),
        loop_as_link: false,
    }
}

/// The message still waiting is its chat's draft after the quit, with its
/// time, ahead of what was typed there since. One Teams took, one back in
/// its box and one of an account signed out since are written nowhere.
#[test]
fn a_quit_puts_the_message_still_waiting_into_its_chats_draft() {
    let _one = alone();
    let dir = std::env::temp_dir().join(format!("ost-on-its-way-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("drafts.json");
    let (waits, since) = ("19:waits-1002@thread.v2", "19:since-1002@thread.v2");
    let typed = json!({ since: { "text": "typed since", "time": 7 } });
    std::fs::write(&path, typed.to_string()).unwrap();

    let send = |chat: &str, text: &str, session| {
        let o = outgoing(chat, text);
        keep(Some(&message(chat, text, session)), &o, AT)
    };
    let _waiting = [
        send(waits, "<p>at nine</p>", 1),
        send(since, "<p>at ten</p>", 1),
        send("19:other-1002@thread.v2", "<p>theirs</p>", 2),
        keep(None, &outgoing(waits, "<p>no box</p>"), AT),
    ];
    let taken = send("19:taken-1002@thread.v2", "<p>taken</p>", 1);
    taken.taken("1794321304556");
    drop(send("19:done-1002@thread.v2", "<p>done</p>", 1));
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

/// A message on its way is in its chat at once, by its time, as a
/// scheduled one looks; late, its row says it isn't scheduled. Back in its
/// box, or in another chat or sign-in, there's no row.
#[test]
fn a_message_on_its_way_has_its_row_at_once() {
    let _one = alone();
    let chat = "19:row-1002@thread.v2";
    let around = || {
        vec![
            listed_row("1", AT - 1, "before"),
            listed_row("2", AT + 1, "after"),
        ]
    };
    let way = keep(None, &outgoing(chat, "<p>at <b>nine</b></p>"), AT);
    let state = |rows: Vec<(String, String, String)>| -> Vec<(String, String)> {
        rows.into_iter().map(|(_, words, st)| (words, st)).collect()
    };
    let is = |st: &str| -> [(String, String); 3] {
        [("before", ""), ("at nine", st), ("after", "")].map(|(w, s)| (w.into(), s.into()))
    };
    assert_eq!(state(shown(chat, around())), is("scheduling"));
    way.late();
    assert_eq!(state(shown(chat, around())), is("waiting"));
    // (Again from what's shown: still once. A list out of date says
    // nothing about it.)
    let rows = again(chat, &around(), true);
    assert_eq!(state(shown(chat, rows.clone())), is("waiting"));
    assert_eq!(rows[1]["send_at_ms"], AT);
    assert_eq!(rows[1]["message"]["send_state"], "", "its clock, no circle");
    let stale: Vec<bool> = rows.iter().map(|r| r["stale"] == true).collect();
    assert_eq!(stale, [true, false, true]);

    assert_eq!(shown("19:elsewhere-1002@thread.v2", around()).len(), 2);
    let server = teams_cli::test_support::MockServer::start();
    server.sign_out();
    assert_eq!(shown(chat, around()).len(), 2, "signed out");
    server.renew_sign_in();
    assert_eq!(shown(chat, around()).len(), 2, "nor after a renewal");
    drop(way);
    let way = keep(None, &outgoing(chat, "<p>again</p>"), AT);
    server.renew_sign_in();
    assert_eq!(shown(chat, around()).len(), 3, "a renewal keeps it");
    drop(way);
    assert_eq!(shown(chat, around()).len(), 2, "back in its box");
}

/// Once Teams has it, its row is the scheduled message's, under its id,
/// until a list read started since is there: never gone in between, never
/// twice.
#[test]
fn a_row_stays_until_the_list_has_its_message() {
    let _one = alone();
    let chat = "19:taken-row-1002@thread.v2";
    let way = keep(None, &outgoing(chat, "<p>at nine</p>"), AT);
    let pictures = way.pictures();
    way.late();
    let before = cancels::tick();
    way.taken("1794321304556");
    drop(way);
    let row = |words: &str| {
        (
            "1794321304556".to_string(),
            words.to_string(),
            String::new(),
        )
    };
    assert_eq!(shown(chat, vec![]), [row("at nine")]);
    pictures.put(&view(&outgoing(chat, "<p>with its picture</p>")));
    assert_eq!(shown(chat, vec![]), [row("with its picture")]);
    let listed_too = vec![listed_row("1794321304556", AT, "as listed")];
    assert_eq!(shown(chat, listed_too), [row("as listed")]);
    // (A read started before Teams had it says nothing about it.)
    listed(before);
    assert_eq!(shown(chat, vec![]).len(), 1);
    listed(cancels::tick());
    assert!(shown(chat, vec![]).is_empty(), "the list says it now");

    // Deleted before a list has it: its row says so, and stays away.
    let way = keep(None, &outgoing(chat, "<p>deleted</p>"), AT);
    way.taken("1794321304557");
    let rows = again(chat, &[], false);
    cancels::add(cancels::Pending {
        id: "1794321304557".into(),
        conversation: chat.into(),
        send_at_ms: AT,
        account: "8:orgid:me".into(),
        row: rows[0].clone(),
        edit: None,
    });
    assert_eq!(again(chat, &rows, false)[0]["cancel"], "cancelling");
    cancels::settle("1794321304557", Some(cancels::cancelled_now()));
    assert!(again(chat, &rows, false).is_empty(), "deleted");
    listed(cancels::tick());
    cancels::reset_for_test(None);

    // Without an id nothing can stand for it: the list alone.
    let way = keep(None, &outgoing(chat, "<p>no id</p>"), AT);
    way.taken("");
    assert!(shown(chat, vec![]).is_empty());
}

/// A scheduled message's row says that an edit of it is on its way, and
/// late, that it isn't saved; what its cancel came to goes first.
#[test]
fn a_row_says_its_edit_is_on_its_way() {
    let _one = alone();
    cancels::add(cancels::Pending {
        id: "1002-b".into(),
        conversation: "c".into(),
        send_at_ms: AT,
        account: "8:orgid:me".into(),
        row: listed_row("1002-b", AT, "b"),
        edit: None,
    });
    let states = || -> Vec<String> {
        let rows = ["1002-a", "1002-b", "1002-c"].map(|id| listed_row(id, AT, id));
        let rows = rows.to_vec();
        shown("c", rows).into_iter().map(|(_, _, st)| st).collect()
    };
    let edits = [keep_edit("1002-a"), keep_edit("1002-b")];
    assert_eq!(states(), ["saving", "cancelling", ""]);
    edits[0].late();
    edits[1].late();
    assert_eq!(states(), ["unsaved", "cancelling", ""]);
    drop(edits);
    assert_eq!(states(), ["", "cancelling", ""]);
    cancels::reset_for_test(None);
}

/// Said once, after five seconds, and only while it isn't done.
#[tokio::test(start_paused = true)]
async fn a_long_way_is_told_once_after_five_seconds() {
    for (secs, told) in [(0, 0), (4, 0), (6, 1), (1200, 1)] {
        let (calls, start) = (std::cell::Cell::new(0), tokio::time::Instant::now());
        let run = async {
            tokio::time::sleep(Duration::from_secs(secs)).await;
            secs
        };
        let late = || {
            assert_eq!(start.elapsed().as_secs(), 5);
            calls.set(calls.get() + 1);
        };
        assert_eq!(told_when_late(run, late).await, secs);
        assert_eq!(calls.get(), told, "{secs} s");
    }
}

/// The schedule holds its message from before its task until Teams took it
/// or its box has it again, its row shown from the start and after each
/// step; an edit is held the same way; a list read takes over the rows
/// Teams has; and a quit asks for what's left once the event loop is over
/// (nothing saves a box's draft after that).
#[test]
fn a_schedule_holds_its_message_and_a_quit_asks_for_it() {
    let chat = include_str!("backend_chat.rs");
    // In the function, each of these after the one before.
    let in_order = |head: &str, steps: &[&str]| {
        let at = chat.find(head).unwrap_or_else(|| panic!("{head}"));
        let body = &chat[at..at + chat[at..].find("\n    }\n").unwrap()];
        let mut from = 0;
        for step in steps {
            let found = body[from..].find(step);
            from += found.unwrap_or_else(|| panic!("{head}: {step}")) + step.len();
        }
    };
    let again = "redecorate_scheduled()";
    in_order(
        "pub(super) fn schedule_outgoing(",
        &[
            "let on_its_way = on_its_way::keep(back.as_ref(), &o, at_ms);",
            again,
            "runtime().spawn(async move {",
            "pictures.put(&view);",
            again,
            "runtime().spawn(async move {",
            "on_its_way.late();",
            again,
            "on_its_way::told_when_late(scheduling, late).await;",
            "if let Ok(id) = &result {",
            "on_its_way.taken(id);",
            "this.as_mut().give_back(b)",
            "drop(on_its_way);",
            again,
        ],
    );
    in_order(
        "pub fn edit_scheduled(",
        &[
            "let on_its_way = on_its_way::keep_edit(&id);",
            again,
            "runtime().spawn(async move {",
            "on_its_way.late();",
            again,
            "on_its_way::told_when_late(saving, late).await;",
            "drop(on_its_way);",
            again,
        ],
    );
    in_order(
        "fn load_scheduled_for(",
        &[
            "let started = crate::scheduled_cancels::tick();",
            again,
            "runtime().spawn(async move {",
            "on_its_way::listed(read.mark);",
            "this.as_mut().show_chat_scheduled(id, &list);",
        ],
    );

    let main = include_str!("main.rs");
    let quit = main.find("    backend::drafts_at_quit();\n").unwrap();
    let over = main.find("app.exec()").unwrap();
    assert!(over < quit, "after the event loop");
}
