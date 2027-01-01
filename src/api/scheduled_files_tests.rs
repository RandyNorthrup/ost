// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A scheduled message's files through its edit, each form with its own
//! assert (TASK-1165): held as an array, none at all, and OST's own, as it
//! schedules them (TASK-1075). And a scheduled message of files alone in the
//! drafts list, beside the drafts that have gone.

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
    schedule(&client, TeamsClient::new, &o, AT).await.unwrap();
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

/// Files without a word have no content, as a draft that has gone: they
/// wait in the list all the same until their time. After it nobody can say
/// whether they went: not listed, and not edited.
#[test]
fn a_message_of_files_alone_waits_until_its_time() {
    let now = crate::clock::now_ms();
    let (later, past) = (now + 3_600_000, now - 1);
    let files = json!([{"fileName": "plan.txt"}]);
    let draft = |at: i64, properties: serde_json::Value| {
        json!({"id": ID, "draftType": "ScheduledDraft", "innerThreadId": "19:c@thread.v2",
               "draftDetails": {"sendAt": at.to_string()}, "messagetype": "RichText/Html",
               "content": "", "from": "https://x/contacts/8:orgid:me", "properties": properties})
    };
    let listed = |d: &serde_json::Value| {
        let l = scheduled_from(&json!({"drafts": [d]}), "8:orgid:me", "Me");
        l.iter()
            .flat_map(|s| s.message.files.iter().map(|f| f.name.clone()))
            .collect::<Vec<_>>()
    };
    // (As an array, and as the JSON text OST and Teams send.)
    for held in [files.clone(), files.to_string().into()] {
        let d = draft(later, json!({"files": held}));
        assert_eq!(listed(&d), ["plan.txt"], "{held}");
        let page = json!({"drafts": [d]});
        assert_eq!(
            edit_onto(&page, ID, later, now),
            EditOnto::Draft(&page["drafts"][0]),
            "{held}"
        );
        let d = draft(past, json!({"files": held}));
        assert!(listed(&d).is_empty(), "{held}");
        let page = json!({"drafts": [d]});
        assert_eq!(edit_onto(&page, ID, past, now), EditOnto::Unknown, "{held}");
    }
    for gone in [
        json!({"files": files, "deletetime": "1794321399999"}),
        json!({"files": "[]"}),
        json!({"files": []}),
        json!({}),
    ] {
        let d = draft(later, gone);
        assert!(listed(&d).is_empty(), "{d}");
        let page = json!({"drafts": [d]});
        assert_eq!(edit_onto(&page, ID, later, now), EditOnto::Gone);
    }
}
