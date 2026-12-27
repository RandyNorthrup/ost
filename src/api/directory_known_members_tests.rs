// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A group chat's picture is made from its members as read before, without
//! reading the chat's thread again (TASK-1087).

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
