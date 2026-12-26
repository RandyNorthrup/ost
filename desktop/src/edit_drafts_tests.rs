// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An edit that isn't saved is kept as that message's edit draft, against
//! the engine's local test server (TASK-1012). The store is the process's,
//! so each test uses its own chats.

use super::*;
use serde_json::json;
use teams_cli::api;
use teams_cli::test_support::{MockServer, Reply};

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";

/// The kept edit of the scheduled message `row`, wherever it goes, read
/// as the app finds it: its conversation by `scheduled_chat`, then `draft`.
fn kept_edit(row: &str) -> Option<EditBack> {
    draft(&scheduled_chat(row)?, row)
}

fn back(html: &str) -> EditBack {
    EditBack {
        html: html.into(),
        quote: r#"{"id":"1797000000000"}"#.into(),
        media: "[]".into(),
        importance: "high".into(),
        extras: r#"{"importance":"high","clipBox":{"id":"0-wus-d1-clip","url":"https://us-api.asm.skype.com/v1/objects/0-wus-d1-clip"}}"#.into(),
        session: teams_cli::auth::session(),
        was_at_ms: 0,
    }
}

/// The chat service for `chat`'s messages: the message as it is, and an
/// edit answered `status`.
fn serve_edit(server: &MockServer, status: u16) {
    let at = format!("{CHAT_SVC}/v1/users/ME/conversations/");
    server.on("GET", &at, |_| {
        Reply::json(
            200,
            json!({"id": "1797000000001", "messagetype": "RichText/Html",
                "content": "<p>before</p>", "properties": {}}),
        )
    });
    server.on("PUT", &at, move |_| {
        Reply::json(status, json!({})).header("retry-after", "0")
    });
}

async fn edit(
    client: &teams_cli::api::client::TeamsClient,
    chat: &str,
    id: &str,
) -> anyhow::Result<()> {
    api::messages::edit_message_html(client, chat, id, "<p>after</p>", None, None).await
}

// (One test: a sign-out empties the whole store, which another test running
// beside it would see.)
#[tokio::test]
async fn an_edit_not_saved_is_kept_until_saved_cancelled_or_signed_out() {
    let (chat, id) = ("19:edit-1012-a@thread.v2", "1797000000001");
    // Throttled: the service answers 429.
    let server = MockServer::start();
    let client = server.sign_in();
    serve_edit(&server, 429);
    let r = edit(&client, chat, id).await;
    assert!(format!("{:#}", r.as_ref().unwrap_err()).contains("HTTP 429"));
    assert!(settle(chat, id, back("<p>after</p>"), &r));
    assert_eq!(draft(chat, id), Some(back("<p>after</p>")));
    // Never for another chat or another message.
    assert_eq!(draft("19:edit-1012-other@thread.v2", id), None);
    assert_eq!(draft(chat, "1797000000002"), None);

    // No network: the service can't be reached. The newer text is kept.
    let server = MockServer::start();
    let client = server.sign_in();
    drop(server);
    let r = edit(&client, chat, id).await;
    assert!(!format!("{:#}", r.as_ref().unwrap_err()).contains("HTTP "));
    assert!(settle(chat, id, back("<p>after, again</p>"), &r));
    assert_eq!(draft(chat, id), Some(back("<p>after, again</p>")));

    // Saved at last: the draft goes, and no one is told.
    let server = MockServer::start();
    let client = server.sign_in();
    serve_edit(&server, 200);
    let r = edit(&client, chat, id).await;
    assert!(r.is_ok(), "{r:?}");
    assert!(!settle(chat, id, back("<p>after, again</p>"), &r));
    assert_eq!(draft(chat, id), None);

    // A scheduled message's edit (TASK-1001), refused (429) and offline:
    // kept by its row's id alone, with where it goes, found from any chat
    // or window, its time with it; saved, it goes.
    let (conv, row) = ("19:edit-1001-a@thread.v2", "scheduled:1797000000077");
    let sched = |html: &str| {
        scheduled_back(
            html.into(),
            "".into(),
            "[]".into(),
            r#"{"importance":""}"#,
            1_797_000_600_000,
            1_797_000_000_000,
            "urgent".into(),
        )
    };
    let server = MockServer::start();
    let client = server.sign_in();
    serve_edit(&server, 429);
    let r = edit(&client, chat, id).await;
    assert!(settle(conv, row, sched("<p>later</p>"), &r));
    let kept = kept_edit(row).expect("kept");
    assert_eq!(scheduled_chat(row).as_deref(), Some(conv), "where it goes");
    assert_eq!(kept.html, "<p>later</p>");
    let x: serde_json::Value = serde_json::from_str(&kept.extras).unwrap();
    assert_eq!(x["scheduleAt"], json!(1_797_000_600_000_i64));
    assert_eq!(draft(conv, row), Some(kept));
    assert_eq!(kept_edit("scheduled:1797000000078"), None);
    drop(server);
    let r = edit(&client, chat, id).await;
    assert!(settle(conv, row, sched("<p>later, again</p>"), &r));
    assert_eq!(kept_edit(row).unwrap().html, "<p>later, again</p>");
    // Still scheduled: kept. Gone from the list (emptied there, or its
    // time passed and a whole list doesn't have it): taken out with where
    // it goes, once.
    let still =
        json!({"drafts": [{"id": "1797000000077", "content": "<p>before</p>", "properties": {}}]});
    assert!(take_gone_scheduled(&still, 1_797_000_100_000).is_empty());
    assert!(kept_edit(row).is_some());
    let gone = take_gone_scheduled(&json!({"drafts": []}), 1_797_000_100_000);
    assert!(
        gone.iter()
            .any(|(c, b)| c == conv && b.html == "<p>later, again</p>")
    );
    assert_eq!(kept_edit(row), None);
    assert!(
        take_gone_scheduled(&json!({"drafts": []}), 1_797_000_100_000).is_empty(),
        "once"
    );
    // Cancelled: gone.
    keep(conv, row, sched("<p>x</p>"));
    drop_scheduled(row);
    assert_eq!(kept_edit(row), None);

    // A cancelled edit leaves no draft.
    keep(chat, id, back("<p>mine</p>"));
    drop_draft(chat, id);
    assert_eq!(draft(chat, id), None);
    // Signed out, the next account (signed in here, or in this process
    // after it) never sees the last one's text.
    {
        // (Not while another test holds a kept edit: TEST_LOCK.)
        let _one = super::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        keep(chat, id, back("<p>mine</p>"));
        clear();
        assert_eq!(draft(chat, id), None);
    }
    // An edit begun before that sign-out and failing after it is the last
    // account's: nothing kept, and no one told.
    let late = EditBack {
        session: teams_cli::auth::session().wrapping_add(1),
        ..back("<p>the last account's</p>")
    };
    let server = MockServer::start();
    let client = server.sign_in();
    serve_edit(&server, 429);
    let r = edit(&client, chat, id).await;
    assert!(r.is_err());
    assert!(!settle(chat, id, late, &r));
    assert_eq!(draft(chat, id), None);
    // (Nothing is kept without a chat or a message to keep it for.)
    keep("", id, back("<p>x</p>"));
    keep(chat, "", back("<p>x</p>"));
    assert_eq!(draft("", id), None);
    assert_eq!(draft(chat, ""), None);
}

/// An edit's kept quote is the one rebuilt from the stored message (its
/// author and text as received), in the box's quote form; none is empty,
/// which the box reads as no quote.
#[test]
fn an_edits_kept_quote_is_the_stored_messages() {
    let q = api::messages::Quote {
        message_id: "1797000000004".into(),
        sender_mri: "8:orgid:00000000-0000-0000-0000-0000000000a1".into(),
        sender_name: "Ann Lee".into(),
        preview: "the plan".into(),
    };
    let kept: serde_json::Value = serde_json::from_str(&kept_quote(&Some(q.clone()))).unwrap();
    assert_eq!(
        kept,
        json!({ "message_id": "1797000000004",
            "sender_mri": "8:orgid:00000000-0000-0000-0000-0000000000a1",
            "sender_name": "Ann Lee", "preview": "the plan" })
    );
    let back: api::messages::Quote = serde_json::from_value(kept).unwrap();
    assert_eq!(back, q);
    assert_eq!(kept_quote(&None), "");
}

#[test]
fn a_scheduled_edits_time_goes_with_what_done_sent() {
    let b = scheduled_back(
        "<p>a</p>".into(),
        r#"{"id":"1"}"#.into(),
        r#"[{"path":"x"}]"#.into(),
        r#"{"importance":"","removedClips":["c"]}"#,
        1_797_000_000_000,
        1_796_000_000_000,
        "urgent".into(),
    );
    let x: serde_json::Value = serde_json::from_str(&b.extras).unwrap();
    assert_eq!(x["scheduleAt"], json!(1_797_000_000_000_i64));
    assert_eq!(x["removedClips"], json!(["c"]), "the rest stays");
    assert_eq!(
        (
            b.html.as_str(),
            b.quote.as_str(),
            b.media.as_str(),
            b.importance.as_str(),
            b.was_at_ms
        ),
        (
            "<p>a</p>",
            r#"{"id":"1"}"#,
            r#"[{"path":"x"}]"#,
            "urgent",
            1_796_000_000_000
        )
    );
    // (Extras it can't read: the time alone.)
    let b = scheduled_back(
        "<p>a</p>".into(),
        "".into(),
        "[]".into(),
        "nonsense",
        5,
        0,
        "".into(),
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&b.extras).unwrap(),
        json!({"scheduleAt": 5})
    );
}

/// A drafts list of `n` roamed drafts, with `with` among them.
fn page_of(n: usize, with: Option<serde_json::Value>) -> serde_json::Value {
    let mut d: Vec<_> = (0..n)
        .map(|i| json!({"id": format!("1797000009{i:03}"), "content": "<p>a roamed draft</p>", "properties": {}}))
        .collect();
    if let Some(m) = with {
        d.pop();
        d.push(m);
    }
    json!({ "drafts": d })
}

#[test]
fn a_scheduled_message_is_gone_only_when_the_list_says_so() {
    let (id, at, now) = ("1797000000090", 1_797_000_000_000, 1_797_000_100_000);
    let emptied = json!({"id": id, "content": "", "properties": {}});
    let deleted =
        json!({"id": id, "content": "<p>x</p>", "properties": {"deletetime": "1797000050000"}});
    let waiting = json!({"id": id, "content": "<p>x</p>", "properties": {}});
    // A full list (a long history) with it emptied or deleted: gone.
    assert!(scheduled_gone(&page_of(200, Some(emptied)), id, at, now));
    assert!(scheduled_gone(&page_of(200, Some(deleted)), id, at, now));
    // A full list without it: it may be past the page, kept.
    assert!(!scheduled_gone(&page_of(200, None), id, at, now));
    // The service's 404 (no list): kept.
    assert!(!scheduled_gone(
        &json!({"drafts": [], "missing": true}),
        id,
        at,
        now
    ));
    // A whole list without it: gone once its time has passed, not before.
    assert!(scheduled_gone(&page_of(3, None), id, at, now));
    assert!(!scheduled_gone(&page_of(3, None), id, now + 60_000, now));
    assert!(
        !scheduled_gone(&page_of(3, None), id, 0, now),
        "its time not known"
    );
    // Still waiting in it: kept.
    assert!(!scheduled_gone(&page_of(3, Some(waiting)), id, at, now));
    assert!(!scheduled_gone(&json!({}), id, at, now));
}

#[test]
fn only_gone_scheduled_messages_edits_are_taken() {
    let mut kept = HashMap::new();
    let b = |h: &str| EditBack {
        html: h.into(),
        was_at_ms: 1_797_000_000_000,
        ..Default::default()
    };
    kept.insert(
        ("19:c@thread.v2".to_string(), "scheduled:1".to_string()),
        b("gone"),
    );
    kept.insert(
        ("19:c@thread.v2".to_string(), "scheduled:2".to_string()),
        b("still"),
    );
    kept.insert(
        ("19:c@thread.v2".to_string(), "1797".to_string()),
        b("a sent message's"),
    );
    let page = json!({"drafts": [{"id": "1", "content": ""}, {"id": "2", "content": "<p>x</p>"}]});
    let gone = gone_scheduled(&mut kept, &page, 1_797_000_100_000);
    assert_eq!(gone, vec![("19:c@thread.v2".to_string(), b("gone"))]);
    assert_eq!(kept.len(), 2);
    assert!(
        gone_scheduled(&mut kept, &page, 1_797_000_100_000).is_empty(),
        "once"
    );
}

#[test]
fn a_gone_scheduled_messages_edit_comes_back_as_a_draft_with_no_time() {
    let b = EditBack {
        html: "<p>Moved to <b>3pm</b></p>".into(),
        quote: r#"{"id":"1797","text":"q"}"#.into(),
        media: r#"[{"path":"file:///p.png"}]"#.into(),
        importance: "urgent".into(),
        extras: r#"{"scheduleAt":1797000000000}"#.into(),
        ..Default::default()
    };
    let d = as_box_draft(&b);
    assert_eq!(d["text"], json!("Moved to 3pm"));
    assert_eq!(d["html"], json!("<p>Moved to <b>3pm</b></p>"));
    assert_eq!(d["media"], json!([{"path": "file:///p.png"}]));
    assert_eq!(d["quote"]["id"], json!("1797"));
    assert_eq!(d["importance"], json!("urgent"), "as it was scheduled");
    assert_eq!(
        d["scheduleAt"],
        json!(0),
        "its time has passed: nothing goes by itself"
    );
    assert_eq!(
        d["richExport"],
        json!(true),
        "the edit box's RichText export, read back as such"
    );
    let bare = as_box_draft(&EditBack {
        html: "<p>x</p>".into(),
        importance: "bogus".into(),
        ..Default::default()
    });
    assert_eq!(
        (
            bare["media"].clone(),
            bare["quote"].clone(),
            bare["importance"].clone()
        ),
        (json!([]), serde_json::Value::Null, json!(""))
    );
}
