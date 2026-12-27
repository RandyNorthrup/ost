// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A scheduled message's files through its edit, each form with its own
//! assert (TASK-1165): held as an array, none at all, and OST's own, as it
//! schedules them (TASK-1075).

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const DRAFTS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/drafts";
const ID: &str = "1794321304556";
const AT: i64 = 1_794_326_400_000;

/// The `properties.files` of the PUT an edit of `draft` sends.
async fn files_after_an_edit(draft: serde_json::Value) -> serde_json::Value {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/{ID}");
    server.on("PUT", &url, |_| Reply::status(200));
    let mut o = super::tests::outgoing();
    let kept = onto_draft(&mut o, &draft, true, true);
    edit(&client, ID, &o, AT, &kept).await.unwrap();
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    sent[0].json()["message"]["properties"]["files"].clone()
}

#[tokio::test]
async fn an_edit_keeps_files_held_as_an_array() {
    let held = json!([{"title": "plan.txt", "objectUrl": "https://contoso.sharepoint.com/plan.txt", "fileInfo": {"itemId": null}}]);
    let draft = json!({"id": ID, "content": "<p>x</p>", "properties": {"files": held}});
    assert_eq!(
        files_after_an_edit(draft).await,
        held,
        "files held as an array"
    );
}

#[tokio::test]
async fn an_edit_of_a_draft_without_files_sends_none() {
    for properties in [json!({}), json!({"files": null})] {
        let draft = json!({"id": ID, "content": "<p>x</p>", "properties": properties});
        assert_eq!(
            files_after_an_edit(draft).await,
            "[]",
            "an edit without files"
        );
    }
}

/// Scheduled by OST with files, then edited: the files' string is the very
/// one that was scheduled.
#[tokio::test]
async fn an_edit_keeps_the_files_ost_scheduled() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("POST", DRAFTS, |_| Reply::json(201, json!({"id": ID})));
    let mut o = super::tests::outgoing();
    o.files = vec![
        json!({"fileName": "a \"b\".txt", "sharepointIds": {"z": 1, "a": null}}),
        json!({"fileName": "ü.docx"}),
    ];
    schedule(&client, &o, AT).await.unwrap();
    let body = server.requests_to(DRAFTS)[0].json();
    assert_eq!(body["draftType"], "ScheduledDraft");
    assert_eq!(body["draftDetails"]["sendAt"], AT.to_string());
    assert_eq!(body["innerThreadId"], o.conversation_id);
    let scheduled = body["message"]["properties"]["files"].clone();
    assert_eq!(scheduled, serde_json::to_string(&o.files).unwrap());
    assert_eq!(
        files_after_an_edit(body["message"].clone()).await,
        scheduled
    );
}
