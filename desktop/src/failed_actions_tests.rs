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
