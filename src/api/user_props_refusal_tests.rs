// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Only "UserProperties not found" (404) is kept as an answer of the user
//! properties; another refusal isn't (TASK-0883).

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const PROPS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/properties";

#[tokio::test]
async fn a_refusal_other_than_not_found_isnt_kept() {
    keep_in_this_test();
    for status in [400, 403] {
        let server = MockServer::start();
        let client = server.sign_in();
        server.sequence(
            "GET",
            PROPS,
            vec![
                Reply::json(status, json!({"message": "no"})),
                Reply::json(200, json!({"readReceiptsEnabled": "false"})),
            ],
        );
        assert!(user_properties(&client).await.is_err());
        let next = user_properties(&client).await;
        assert!(next.is_ok(), "HTTP {status} was kept: {:?}", next.err());
        assert_eq!(server.requests_to(PROPS).len(), 2);
    }
    // The 404 is.
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        PROPS,
        404,
        json!({"message": "UserProperties not found"}),
    );
    assert!(user_properties(&client).await.is_err());
    assert!(user_properties(&client).await.is_err());
    assert_eq!(server.requests_to(PROPS).len(), 1);
}

/// Start-up's readers waiting for one read share its refusal: not a request
/// each.
#[tokio::test]
async fn readers_that_waited_share_a_refusal() {
    keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", PROPS, 403, json!({"message": "no"}));
    let reads = futures::future::join_all((0..5).map(|_| user_properties(&client))).await;
    assert!(reads.iter().all(|r| r.is_err()));
    assert_eq!(server.requests_to(PROPS).len(), 1);
}
