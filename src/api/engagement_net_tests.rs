// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Engagement surfaces against the local test server (test_support).

use super::*;
use crate::test_support::{MockServer, signed_in_config};

const SURFACES: &str = "https://teams.microsoft.com/api/mt/amer/beta/me/engagementSurfaces";

#[tokio::test]
async fn done_actions_are_read_and_new_ones_reported() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json(
        "GET",
        SURFACES,
        200,
        json!({"userState": {"completedActions": [{"action": "ShareFile"}, {"other": 1}]}}),
    );
    server.json("PUT", &format!("{SURFACES}/actions"), 200, json!({}));
    assert_eq!(
        load_completed_actions(&client).await.unwrap(),
        ["ShareFile"]
    );
    record_action(&client, THREADED_CHANNEL_INTERACTION)
        .await
        .unwrap();
    let put = server.requests_to(&format!("{SURFACES}/actions"));
    assert_eq!(put[0].method, "PUT");
    assert_eq!(
        put[0].json(),
        json!({"items": [{"action": "ThreadedChannelInteraction"}]})
    );
    assert!(
        put[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );

    server.json("GET", SURFACES, 500, json!({}));
    server.json("PUT", &format!("{SURFACES}/actions"), 401, json!({}));
    assert_eq!(
        load_completed_actions(&client)
            .await
            .unwrap_err()
            .to_string(),
        "Engagement surfaces"
    );
    assert_eq!(
        record_action(&client, "X").await.unwrap_err().to_string(),
        "Engagement action"
    );

    let mut cfg = signed_in_config();
    cfg.set_region_gtms(json!({}));
    let client = server.sign_in_with(cfg);
    assert_eq!(
        load_completed_actions(&client)
            .await
            .unwrap_err()
            .to_string(),
        "No Teams middle-tier endpoint"
    );
    assert!(record_action(&client, "X").await.is_err());
}
