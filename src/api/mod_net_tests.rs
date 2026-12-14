// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The CLI's commands (`teams-cli chats`, `teams`, …) against the test server.

use crate::test_support::MockServer;
use serde_json::json;

#[tokio::test]
async fn listing_teams_prints_each_with_its_channels() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/joinedTeams",
        200,
        json!({"value": [{"id": "t1", "displayName": "Team A"}]}),
    );
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/teams/t1/channels",
        200,
        json!({"value": [{"id": "19:c1@thread.tacv2", "displayName": "General"}]}),
    );
    super::list_teams().await.unwrap();
    assert_eq!(
        server
            .requests_to("https://graph.microsoft.com/v1.0/teams/t1/channels")
            .len(),
        1
    );
    // No teams: still fine.
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/joinedTeams",
        200,
        json!({"value": []}),
    );
    super::list_teams().await.unwrap();
    // A refusal is the command's error.
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/joinedTeams",
        403,
        json!({}),
    );
    assert!(super::list_teams().await.is_err());
}

#[tokio::test]
async fn chat_commands_reach_the_chat_service_and_report_its_refusals() {
    let server = MockServer::start();
    server.sign_in();
    // Nothing is mocked: every service answers 404.
    assert!(super::read_messages("19:x@thread.v2", 5).await.is_err());
    assert!(super::send_message("19:x@thread.v2", "hi").await.is_err());
    let chat = server.requests_to("https://amer.ng.msg.teams.microsoft.com/v1/users/ME/");
    assert!(chat.iter().any(|r| r.method == "GET"), "{chat:?}");
    assert!(chat.iter().any(|r| r.method == "POST"), "{chat:?}");
    assert!(
        chat.iter()
            .all(|r| r.header("authentication") == Some("skypetoken=test-skype"))
    );
    let _ = super::list_chats(5).await;
    assert!(
        server
            .requests()
            .iter()
            .any(|r| r.url.contains("/conversations")),
        "the chat list was asked for"
    );
}
