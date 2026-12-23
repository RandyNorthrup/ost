// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A rename that fails, against the engine's local test server (TASK-1013):
//! throttled (429) and with no network.

use super::*;
use serde_json::json;
use teams_cli::api;
use teams_cli::test_support::{MockServer, Reply};

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";
const CHAT: &str = "19:rename-1013@thread.v2";

/// The chat service's rename (`PUT /v1/threads/<chat>/properties?name=topic`)
/// answered `status`.
fn serve_rename(server: &MockServer, status: u16) {
    server.on("PUT", &format!("{CHAT_SVC}/v1/threads/"), move |_| {
        Reply::json(status, json!({})).header("retry-after", "0")
    });
}

fn cause(e: &anyhow::Error) -> String {
    api::client::display_error(e, 200)
}

async fn rename(client: &api::client::TeamsClient) -> anyhow::Result<()> {
    api::msgactions::set_chat_topic(client, CHAT, "New name").await
}

#[tokio::test]
async fn a_rename_that_fails_puts_the_name_back_and_the_typed_one_in_the_box() {
    // Throttled: the old name shows again, the typed one goes back in the
    // box, and the notice names the rename.
    let server = MockServer::start();
    let client = server.sign_in();
    serve_rename(&server, 429);
    let r = rename(&client).await;
    assert!(r.is_err());
    let after = after_rename(CHAT, "Old name", "New name", CHAT, "New name", &r, &cause);
    let RenameAfter::BackInBox { name, typed, why } = after else {
        panic!("{after:?}");
    };
    assert_eq!(
        (name.as_deref(), typed.as_str()),
        (Some("Old name"), "New name")
    );
    assert!(why.starts_with("Couldn't rename the chat: "), "{why}");
    assert!(why.len() > "Couldn't rename the chat: ".len(), "{why}");
    assert!(!why.contains("http") && !why.contains(CHAT), "{why}");

    // No network: the same.
    let server = MockServer::start();
    let client = server.sign_in();
    drop(server);
    let r = rename(&client).await;
    assert!(r.is_err());
    assert!(matches!(
        after_rename(CHAT, "Old name", "New name", CHAT, "New name", &r, &cause),
        RenameAfter::BackInBox { name: Some(ref n), ref typed, .. } if n == "Old name" && typed == "New name"
    ));

    // The header renamed since by someone else (a reload): it stays.
    assert!(matches!(
        after_rename(CHAT, "Old name", "New name", CHAT, "Theirs", &r, &cause),
        RenameAfter::BackInBox { name: None, .. }
    ));

    // Another chat open by now: nothing there changes; told by name.
    let after = after_rename(
        CHAT,
        "Old name",
        "New name",
        "19:other@thread.v2",
        "Other",
        &r,
        &cause,
    );
    let RenameAfter::Told { line } = after else {
        panic!("{after:?}");
    };
    assert!(
        line.starts_with("Couldn't rename the chat to \u{201c}New name\u{201d}: "),
        "{line}"
    );

    // Saved: nothing comes back.
    let server = MockServer::start();
    let client = server.sign_in();
    serve_rename(&server, 200);
    let r = rename(&client).await;
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(
        after_rename(CHAT, "Old name", "New name", CHAT, "New name", &r, &cause),
        RenameAfter::Saved
    );
}

/// Every request to the chat service's `<path>` (a prefix) by `method`
/// answered `status`.
fn serve(server: &MockServer, method: &str, path: &str, status: u16) {
    server.on(method, &format!("{CHAT_SVC}{path}"), move |_| {
        Reply::json(status, json!({})).header("retry-after", "0")
    });
}

/// A shown change's request throttled, then with no network: each time its
/// change goes back and, where `told`, the line starts with `told`; saved,
/// nothing comes back. `request` makes the request against a client.
async fn fails_as<F, Fut>(what: Shown, method: &str, path: &str, told: Option<&str>, request: F)
where
    F: Fn(api::client::TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<()>>,
{
    let conversation = || {
        Reply::json(
            200,
            json!({ "id": CHAT, "lastMessage": { "id": "1700000000000", "clientmessageid": "8811" } }),
        )
    };
    let throttled = MockServer::start();
    serve(&throttled, method, path, 429);
    throttled.on(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations/"),
        move |_| conversation(),
    );
    let offline = MockServer::start();
    let offline_client = offline.sign_in();
    drop(offline);
    for (how, r) in [
        ("429", request(throttled.sign_in()).await),
        ("no network", request(offline_client).await),
    ] {
        assert!(r.is_err(), "{how}: {r:?}");
        let undo = after_shown(what, true, &r, &cause).unwrap_or_else(|| panic!("{how}"));
        assert!(undo.put_back, "{how}: {undo:?}");
        match (told, &undo.line) {
            (Some(told), Some(line)) => {
                assert!(line.starts_with(&format!("{told}: ")), "{how}: {line}");
                assert!(line.len() > told.len() + 2, "{how}: {line}");
                assert!(
                    !line.contains("http") && !line.contains(CHAT),
                    "{how}: {line}"
                );
            }
            (None, None) => {}
            _ => panic!("{how}: {undo:?}"),
        }
        // Changed again since: that stands; the line still says it.
        let later = after_shown(what, false, &r, &cause).unwrap();
        assert_eq!((later.put_back, later.line), (false, undo.line));
    }
    let saved = MockServer::start();
    serve(&saved, method, path, 200);
    saved.on(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations/"),
        move |_| conversation(),
    );
    let r = request(saved.sign_in()).await;
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(after_shown(what, true, &r, &cause), None);
}

#[tokio::test]
async fn read_receipts_not_saved_go_back_as_teams_puts_its_toggle_back() {
    for on in [true, false] {
        fails_as(
            Shown::ReadReceipts(on),
            "PUT",
            "/v1/users/ME/properties",
            None,
            move |c| async move { api::messages::set_read_receipts_enabled(&c, on).await },
        )
        .await;
    }
}

#[tokio::test]
async fn a_chat_or_message_not_marked_read_or_unread_shows_as_it_was_and_says_so() {
    fails_as(
        Shown::ChatUnread(true),
        "PUT",
        "/v1/users/ME/conversations/",
        Some("Couldn't mark the chat as unread"),
        |c| async move { api::messages::mark_chat_unread_from_latest(&c, CHAT).await },
    )
    .await;
    fails_as(
        Shown::ChatUnread(false),
        "PUT",
        "/v1/users/ME/conversations/",
        Some("Couldn't mark the chat as read"),
        |c| async move { api::messages::mark_chat_read_to_latest(&c, CHAT).await },
    )
    .await;
    fails_as(
        Shown::MessageUnread,
        "PUT",
        "/v1/users/ME/conversations/",
        Some("Couldn't mark the message as unread"),
        |c| async move { api::msgactions::mark_unread(&c, CHAT, 1_700_000_000_000, "8811").await },
    )
    .await;
}

#[tokio::test]
async fn a_chat_not_hidden_or_unhidden_shows_as_it_was_and_says_so() {
    for (hidden, told) in [
        (true, "Couldn't hide the chat"),
        (false, "Couldn't unhide the chat"),
    ] {
        fails_as(
            Shown::ChatHidden(hidden),
            "PUT",
            "/v1/users/ME/conversations/",
            Some(told),
            move |c| async move { api::msgactions::set_chat_hidden(&c, CHAT, hidden).await },
        )
        .await;
    }
}

#[tokio::test]
async fn a_reaction_not_sent_says_whether_it_was_added_or_taken_off() {
    let react = |c: api::client::TeamsClient, on: bool| async move {
        api::messages::set_reaction(&c, CHAT, "1700000000000", "like", on).await
    };
    for status in [429, 503] {
        let server = MockServer::start();
        serve(&server, "PUT", "/v1/users/ME/conversations/", status);
        serve(&server, "DELETE", "/v1/users/ME/conversations/", status);
        for (on, action) in [
            (true, "Couldn't add your reaction: "),
            (false, "Couldn't remove your reaction: "),
        ] {
            let e = react(server.sign_in(), on).await.unwrap_err();
            let line = reaction_not_sent(on, &e, &cause);
            assert!(line.starts_with(action), "{status}: {line}");
            assert!(line.len() > action.len(), "{status}: {line}");
            assert!(!line.contains("http") && !line.contains(CHAT), "{line}");
        }
    }
    // No network: the same.
    let server = MockServer::start();
    let client = server.sign_in();
    drop(server);
    let e = react(client, true).await.unwrap_err();
    assert!(
        reaction_not_sent(true, &e, &cause).starts_with("Couldn't add your reaction: "),
        "{e:#}"
    );
    // At the message's size limit: Teams' words.
    let server = MockServer::start();
    serve(&server, "PUT", "/v1/users/ME/conversations/", 413);
    let e = react(server.sign_in(), true).await.unwrap_err();
    assert_eq!(
        reaction_not_sent(true, &e, &cause),
        "Current message size limit reached. We can't add any more reactions."
    );
}

#[tokio::test]
async fn the_busy_notice_says_which_action_it_refused() {
    let every = [
        Refused::Contact("add", true),
        Refused::Contact("edit", true),
        Refused::Contact("delete", true),
        Refused::Contact("favorite", true),
        Refused::Contact("favorite", false),
        Refused::Contact("speedDial", true),
        Refused::Contact("speedDial", false),
        Refused::Contact("tflBlock", true),
        Refused::Contact("tflBlock", false),
        Refused::Contact("tflDelete", true),
        Refused::Contact("tflForget", true),
        Refused::Contact("tflAdd", true),
        Refused::Contact("category", true),
        Refused::Contact("category", false),
        Refused::ChatMute(true),
        Refused::ChatMute(false),
        Refused::ChatRequest("accept"),
        Refused::ChatRequest("block"),
        Refused::CancelScheduled,
        Refused::SendFiles,
        Refused::ChannelFiles("upload"),
        Refused::ChannelFiles("folder"),
        Refused::ChannelFiles("delete"),
        Refused::DriveFavorite(true),
        Refused::DriveFavorite(false),
        Refused::DriveRestore,
        Refused::DrivePurge,
        Refused::DriveNewFolder,
        Refused::DriveDelete,
    ];
    // Each named op has its own words (not the catch-all's), and an action
    // and its undoing differ.
    for r in every {
        let a = r.action();
        assert!(a.starts_with("Couldn't ") && a.len() > 12, "{r:?}: {a}");
        assert!(
            !matches!(
                a,
                "Couldn't change the contact" | "Couldn't change the files"
            ),
            "{r:?}"
        );
    }
    for (on, off) in [
        (Refused::ChatMute(true), Refused::ChatMute(false)),
        (
            Refused::ChatRequest("accept"),
            Refused::ChatRequest("block"),
        ),
        (Refused::DriveFavorite(true), Refused::DriveFavorite(false)),
        (
            Refused::Contact("tflBlock", true),
            Refused::Contact("tflBlock", false),
        ),
    ] {
        assert_ne!(on.action(), off.action());
    }

    // Throttled (the busy notice itself) and with no network: the line is
    // the action, then the cause.
    let mute = |c: api::client::TeamsClient| async move {
        api::msgactions::set_chat_muted(&c, CHAT, true).await
    };
    let server = MockServer::start();
    serve(&server, "PUT", "/v1/users/ME/conversations/", 429);
    let busy = mute(server.sign_in()).await.unwrap_err();
    let offline = MockServer::start();
    let client = offline.sign_in();
    drop(offline);
    let gone = mute(client).await.unwrap_err();
    for e in [&busy, &gone] {
        for r in every {
            let line = r.line(e, &cause);
            assert_eq!(line, format!("{}: {}", r.action(), cause(e)), "{r:?}");
            assert!(!line.contains("http") && !line.contains(CHAT), "{line}");
        }
    }
    assert!(
        cause(&busy).starts_with("The service is busy"),
        "{}",
        cause(&busy)
    );
    assert_ne!(cause(&busy), cause(&gone));
}
