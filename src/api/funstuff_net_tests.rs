// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The fun picker's requests against the local test server (test_support).

use serde_json::json;

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};

const EXEC: &str =
    "https://teams.microsoft.com/api/mt/amer/beta/commands/com.microsoft.teamspace.inputextension.";

#[tokio::test]
async fn gifs_and_stickers_run_their_input_extension_command() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let result = json!([{"result": [{"composeValue": "https://media.giphy.com/a.gif", "fieldValues": [
        {"fieldName": "previewImage", "fieldValue": "https://media.giphy.com/a_s.gif"},
        {"fieldName": "width", "fieldValue": "x"}
    ]}]}]);
    server.json(
        "POST",
        &format!("{EXEC}giphy/"),
        200,
        json!({"result": result}),
    );
    // Stickers answer with the list itself.
    server.json(
        "POST",
        &format!("{EXEC}tenorstickers/"),
        200,
        json!([{"result": [{"fieldValues": [{"fieldName": "image", "fieldValue": "https://t/s.gif"}]}]}]),
    );

    let gifs = search_raw(&client, FunKind::Gifs, "cats", "g", "en-US")
        .await
        .unwrap();
    assert_eq!(gifs, result);
    let got = items(&gifs);
    assert_eq!(
        (got[0].preview.as_str(), got[0].width, got[0].title.as_str()),
        ("https://media.giphy.com/a_s.gif", 0, "")
    );
    let stickers = search_raw(&client, FunKind::Stickers, "", "pg-13", "de")
        .await
        .unwrap();
    let got = items(&stickers);
    // No composed value: the image field; no preview: the image itself.
    assert_eq!(
        (got[0].url.as_str(), got[0].preview.as_str()),
        ("https://t/s.gif", "https://t/s.gif")
    );

    let sent = server.requests_to(EXEC);
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[0].path(),
        "/api/mt/amer/beta/commands/com.microsoft.teamspace.inputextension.giphy/execute"
    );
    assert_eq!(sent[0].query("version").as_deref(), Some("1.0"));
    assert_eq!(
        sent[0].json(),
        json!([
            {"name": "query", "value": "cats"},
            {"name": "rating", "value": "g"},
            {"name": "limit", "value": "27"},
            {"name": "lang", "value": "en-US"}
        ])
    );
    assert!(sent[1].path().contains(".tenorstickers/execute"));
    assert_eq!(sent[1].json()[1]["value"], "pg-13");
    assert!(
        sent[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
}

#[tokio::test]
async fn a_refused_or_unreadable_answer_is_an_error() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json("POST", EXEC, 429, json!({"error": "busy"}));
    let err = search_raw(&client, FunKind::Gifs, "q", "g", "en")
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "HTTP 429 from the fun picker");
    server.on("POST", EXEC, |_| Reply::text(200, "<html>"));
    let err = search_raw(&client, FunKind::Stickers, "q", "g", "en")
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "fun picker reply");

    // No middle tier: nothing is asked.
    let mut cfg = signed_in_config();
    cfg.set_region_gtms(json!({}));
    let client = server.sign_in_with(cfg);
    let before = server.requests().len();
    let err = search_raw(&client, FunKind::Stickers, "q", "g", "en")
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "No middle-tier address for this account");
    assert_eq!(server.requests().len(), before);
}

#[test]
fn results_without_an_image_are_skipped() {
    let r = json!([{"fieldValues": [{"fieldName": "title", "fieldValue": "t"}]}, {"composeValue": "https://u"}]);
    assert!(items(&r).is_empty());
    assert_eq!(FunKind::Gifs.extension(), "giphy");
}
