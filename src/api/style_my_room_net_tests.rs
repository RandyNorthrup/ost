// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Style my room's call against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};
use serde_json::json;

const MT: &str = "https://teams.microsoft.com/api/mt/part/amer-03";
const THEME: &str = "9a8a22c4-504b-4b87-ba18-6f3ebfdfb566";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

fn sign_in(server: &MockServer) -> TeamsClient {
    let mut c = signed_in_config();
    c.set_region_gtms(json!({ "middleTier": MT }));
    server.mint_tokens();
    server.sign_in_with(c)
}

#[tokio::test]
async fn a_generation_posts_teams_three_fields_with_both_tokens() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}{SCORE_PATH}");
    let reply = Reply::bytes(200, "image/png", PNG.to_vec());
    server.on("POST", &url, move |_| reply.clone());
    let png = score(&client, SCORE_PATH, b"JPEGDATA", THEME, false)
        .await
        .unwrap();
    assert_eq!(png, PNG);
    let sent = &server.requests_to(&url)[0];
    assert!(
        sent.header("authorization")
            .is_some_and(|h| h.starts_with("Bearer ") && h.len() > 7)
    );
    assert_eq!(sent.header("x-skypetoken"), Some("test-skype"));
    let ct = sent.header("content-type").unwrap();
    assert!(ct.starts_with("multipart/form-data; boundary="), "{ct}");
    let body = sent.text();
    assert!(body.contains(
        "name=\"image\"; filename=\"blob\"\r\nContent-Type: image/jpeg\r\n\r\nJPEGDATA\r\n"
    ));
    assert!(body.contains(&format!("\r\n\r\n{{\"theme_id\": \"{THEME}\"}}\r\n")));
    assert!(body.contains("name=\"enableVisibleWatermark\"\r\n\r\nfalse\r\n"));
}

#[tokio::test]
async fn a_failed_or_odd_answer_is_an_error() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}{SCORE_PATH}");
    server.sequence(
        "POST",
        &url,
        vec![
            Reply::json(500, json!({ "error": "x" })),
            Reply::bytes(200, "text/html", b"<html>".to_vec()),
        ],
    );
    let e = score(&client, "", b"J", THEME, false).await.unwrap_err();
    assert!(e.to_string().contains("HTTP 500"), "{e}");
    let e = score(&client, "", b"J", THEME, false).await.unwrap_err();
    assert!(e.to_string().contains("not a picture"), "{e}");
    // Not a theme: nothing is sent.
    assert!(score(&client, "", b"J", "x", false).await.is_err());
    assert_eq!(server.requests_to(&url).len(), 2);
}
