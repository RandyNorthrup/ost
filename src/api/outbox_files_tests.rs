// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A channel post with files (TASK-1030): its body, and its one POST.

use super::*;
use crate::test_support::MockServer;
use serde_json::json;

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";

/// A channel post with files is the outbox's body with the files' records
/// in it, and nothing else changed.
#[test]
fn a_post_carries_its_files_beside_its_fields() {
    let mut o = super::body_tests::chat_message();
    o.conversation_id = "19:0123456789abcdef0123456789abcdef@thread.tacv2".into();
    o.subject = "Plans".into();
    o.ams_references = vec!["0-wus-d1-pasted".into()];
    let mut without = post_body(&o);
    o.files = vec![
        json!({ "fileName": "p.png",
            "filePreview": { "previewUrl": "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" } }),
        json!({ "fileName": "a.txt" }),
    ];
    let with = post_body(&o);
    assert_eq!(
        with["properties"]["files"],
        serde_json::to_string(&o.files).unwrap()
    );
    without["properties"]["files"] = with["properties"]["files"].clone();
    without["amsreferences"] = json!(["0-wus-d1-pasted", "0-wus-d1-abc"]);
    assert_eq!(with, without);
}

/// Posted once: a refusal is an error with its status, never retried; an
/// account that didn't write it sends nothing.
#[tokio::test]
async fn a_post_with_files_goes_once() {
    use crate::api::client::HttpError;
    const CSA: &str = "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/crossposts";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let mut o = super::body_tests::chat_message();
    o.conversation_id = "19:0123456789abcdef0123456789abcdef@thread.tacv2".into();
    o.sender_mri = String::new();
    let messages = format!("{CHAT}/v1/users/ME/conversations/");
    let status = |e: anyhow::Error| {
        e.chain()
            .find_map(|c| c.downcast_ref::<HttpError>())
            .map(|h| h.status)
    };
    for code in [429, 503] {
        server.json("POST", &messages, code, json!({}));
        assert_eq!(
            status(post_once(&client, &o).await.unwrap_err()),
            Some(code)
        );
        server.json("POST", CSA, code, json!({}));
        let mut c = o.clone();
        c.cross_post_channels = vec!["19:other@thread.tacv2".into()];
        assert_eq!(
            status(post_once(&client, &c).await.unwrap_err()),
            Some(code)
        );
    }
    assert_eq!(server.requests_to(&messages).len(), 2);
    assert_eq!(server.requests_to(CSA).len(), 2);
    o.sender_mri = "8:orgid:00000000-0000-0000-0000-00000000000b".into();
    assert!(post_once(&client, &o).await.is_err());
    assert_eq!(server.requests_to(&messages).len(), 2, "not the writer's");
}
