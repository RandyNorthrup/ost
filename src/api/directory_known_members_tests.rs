// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A group chat's picture is made from its members as read moments ago,
//! without reading the chat's thread again (TASK-1087); later its thread is
//! read again, which names the picture someone else may have given it.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

#[tokio::test]
async fn a_group_chats_picture_reads_its_thread_only_when_its_members_arent_known() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let thread = "19:picture1087@thread.v2";
    let threads = "https://amer.ng.msg.teams.microsoft.com/v1/threads/";
    server.json(
        "GET",
        threads,
        200,
        json!({"members": [{"id": client.self_mri()}, {"id": "8:orgid:b1087"}]}),
    );
    server.json(
        "POST",
        "https://teams.microsoft.com/api/mt/amer/beta/users/fetchShortProfile",
        200,
        json!({"value": [{"mri": "8:orgid:b1087", "displayName": "Bea"}]}),
    );
    let pictures = "https://teams.microsoft.com/api/mt/amer/beta/users/";
    server.on("GET", pictures, |_| Reply::bytes(200, "image/png", vec![5]));
    let reads = || server.requests_to(threads).len();
    // Its name's read, then its picture.
    super::super::chat::thread_member_ids(&client, thread)
        .await
        .unwrap();
    let picture = photo(&client, PhotoOwner::Chat, thread, "").await;
    assert_eq!(picture.unwrap(), Some(vec![5]));
    assert_eq!(reads(), 1, "the members read for the name");
    // Someone added or removed: read again.
    super::super::chat::forget_members(thread);
    let picture = photo(&client, PhotoOwner::Chat, thread, "").await;
    assert_eq!(picture.unwrap(), Some(vec![5]));
    assert_eq!(reads(), 2);
}

#[tokio::test]
async fn a_picture_someone_else_changed_is_asked_for_by_its_new_address() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let thread = "19:repainted1087@thread.v2";
    let threads = "https://amer.ng.msg.teams.microsoft.com/v1/threads/";
    let me = client.self_mri();
    let with = |picture: &str| {
        let picture = format!("URL@https://example.test/{picture}");
        Reply::json(
            200,
            json!({"members": [{"id": me}, {"id": "8:orgid:b1087"}], "properties": {"picture": picture}}),
        )
    };
    server.sequence("GET", threads, vec![with("old"), with("new")]);
    server.json(
        "POST",
        "https://teams.microsoft.com/api/mt/amer/beta/users/fetchShortProfile",
        200,
        json!({"value": [{"mri": "8:orgid:b1087", "displayName": "Bea"}]}),
    );
    let pictures = "https://teams.microsoft.com/api/mt/amer/beta/users/";
    server.on("GET", pictures, |_| Reply::bytes(200, "image/png", vec![5]));
    // (The address asked for, and how often the thread was read.)
    let asked = async || {
        photo(&client, PhotoOwner::Chat, thread, "").await.unwrap();
        let sent = server.requests_to(pictures);
        let sent = sent.iter().rfind(|r| r.method == "GET").unwrap();
        let address = url::Url::parse(&sent.url).unwrap();
        let address = address.query_pairs().find(|(k, _)| k == "documentUrl");
        let address = address.map(|(_, v)| v.into_owned()).unwrap_or_default();
        (address, server.requests_to(threads).len())
    };
    let old = || "https://example.test/old".to_string();
    assert_eq!(asked().await, (old(), 1));
    assert_eq!(asked().await, (old(), 1), "read moments ago");
    let minute = std::time::Duration::from_secs(61);
    super::super::chat::picture_read_ago(thread, minute);
    let new = "https://example.test/new".to_string();
    assert_eq!(asked().await, (new, 2), "read again");
}
