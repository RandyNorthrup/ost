// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The stored transcript's request against the local HTTPS test server,
//! and the parsers' remaining shapes.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const LINK: &str = "https://rtaf.teams.microsoft.com/v1/meetings/m1/getArtifacts";

#[tokio::test]
async fn the_history_is_asked_for_with_the_calling_token_and_read() {
    let server = MockServer::start();
    server.sign_in();
    let content = json!({ "entryId": "t/1", "text": "Hello.", "speakerId": "1@local",
                          "displayName": "@2", "startTime": "2026-11-08T23:39:59.5Z" });
    server.json(
        "POST",
        LINK,
        200,
        json!({ "artifacts": [
            { "artifactType": "Transcript", "artifactEntries": [
                { "entryId": "x", "createdTimeUtc": "2026-11-08T23:40:00Z", "jsonContent": content.to_string() },
                { "entryId": "nameless", "jsonContent": "{\"text\":\"\"}" },
            ] },
            { "artifactType": "Other", "artifactEntries": [] },
        ] }),
    );
    let rows = history(
        &crate::auth::token_hosts::http_client(),
        &crate::calling::call_account::CallKey::for_tests("test-skype"),
        LINK,
        "chain-1",
    )
    .await
    .unwrap();
    let sent = &server.requests_to(LINK)[0];
    assert_eq!(sent.header("authorization"), Some("Bearer test-ic3"));
    assert_eq!(sent.header("x-microsoft-skype-chain-id"), Some("chain-1"));
    assert_eq!(sent.header("accept"), Some("application/json"));
    // One session id names the request and its correlation.
    assert!(sent.header("x-ms-session-id").is_some());
    assert_eq!(
        sent.header("x-ms-session-id"),
        sent.header("x-ms-correlation-id")
    );
    assert_eq!(
        sent.json(),
        json!({ "artifactTypes": ["Transcript", "CallEvents"], "maxResults": -1 })
    );
    assert_eq!(rows.len(), 2);
    // A room's anonymous speaker, as Teams names them.
    assert_eq!(rows[1].user_id, "1@local");
    assert_eq!(rows[1].name, "Speaker 2");
    assert_eq!(rows[1].id, "t/1");
    assert_eq!(rows[0].id, "nameless");
    assert_eq!(rows[0].at_ms, 0);
}

#[tokio::test]
async fn history_errors_say_why() {
    let server = MockServer::start();
    server.sign_in();
    let http = crate::auth::token_hosts::http_client();
    // Only a Teams service gets the token.
    let e = history(
        &http,
        &crate::calling::call_account::CallKey::for_tests("test-skype"),
        "https://evil.example/getArtifacts",
        "c",
    )
    .await
    .unwrap_err();
    assert!(e.to_string().contains("evil.example"), "{e}");
    server.on("POST", LINK, |_| Reply::text(403, "denied by policy"));
    let e = history(
        &http,
        &crate::calling::call_account::CallKey::for_tests("test-skype"),
        LINK,
        "c",
    )
    .await
    .unwrap_err();
    assert_eq!(
        e.to_string(),
        "Transcript history failed (403 Forbidden): denied by policy"
    );
    server.on("POST", LINK, |_| Reply::text(200, "not json"));
    let e = history(
        &http,
        &crate::calling::call_account::CallKey::for_tests("test-skype"),
        LINK,
        "c",
    )
    .await
    .unwrap_err();
    assert_eq!(e.to_string(), "Transcript history reply");
    assert!(server.requests_to("https://evil.example").is_empty());
}

#[test]
fn the_artifacts_link_comes_from_the_joins_meeting_details() {
    let at = |p: &str| {
        let mut v = json!({});
        let mut cur = &mut v;
        for k in p.split('/').filter(|k| !k.is_empty()) {
            cur = cur
                .as_object_mut()
                .unwrap()
                .entry(k)
                .or_insert_with(|| json!({}));
        }
        cur["realTimeActivityFeedDetails"] = json!({ "links": { "getArtifacts": LINK } });
        v
    };
    for p in [
        "/meetingDetails",
        "/conversationResponse/meetingDetails",
        "/conversation/meetingDetails",
    ] {
        assert_eq!(artifacts_link(&at(p)).as_deref(), Some(LINK), "{p}");
    }
    let mut plain = at("/meetingDetails");
    plain["meetingDetails"]["realTimeActivityFeedDetails"]["links"]["getArtifacts"] =
        "ftp://x/a".into();
    assert_eq!(artifacts_link(&plain), None);
    assert_eq!(artifacts_link(&json!({})), None);
}

#[test]
fn stored_ids_times_and_events_in_their_other_shapes() {
    // An old MRI joins the tenant and oid without dashes; a prefixed id
    // stays; a bare one gains "8:".
    assert_eq!(speaker_mri("ab-cd@te-n", true), "8:orgid:ten_abcd");
    assert_eq!(speaker_mri("28:bot", false), "28:bot");
    assert_eq!(speaker_mri("live:x", false), "8:live:x");
    assert_eq!(speaker_mri("", false), "");
    assert_eq!(speaker_name("8:orgid:a", "@3"), "@3");
    assert_eq!(stored_ms(Some(&json!(true))), None);
    assert_eq!(stored_ms(None), None);
    assert_eq!(stored_ms(Some(&json!(22_089_888_000_010_000i64))), Some(1));
    // A live transcript event, and a stored event that names only its entry.
    let live = json!({ "events": [
        { "type": "TranscriptStarted", "id": "e/1", "userId": "a@t", "displayName": "A",
          "timestamp": "2026-11-08T23:37:18Z" }
    ] });
    let rows = from_live(&live);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, Kind::Started);
    assert_eq!(rows[0].user_id, "8:orgid:a");
    assert!(rows[0].at_ms > 0);
    let stored = json!({ "artifacts": [{ "artifactType": "CallEvents", "artifactEntries": [
        { "entryId": "b/9", "createdTimeUtc": "2026-11-08T23:41:29Z",
          "jsonContent": "{\"eventType\":\"TranscriptStopped\",\"userId\":\"u\",\"isOldMri\":false}" }
    ] }] });
    let rows = from_artifacts(&stored);
    assert_eq!(rows[0].id, "b/9");
    assert_eq!(rows[0].kind, Kind::Stopped);
    assert_eq!(rows[0].user_id, "8:u");
    assert_eq!(rows[0].at_ms, iso_ms("2026-11-08T23:41:29Z"));
    assert_eq!(iso_ms("not a time"), 0);
}

#[test]
fn the_captions_window_keeps_the_newest_hundred() {
    let row = |i: i64| Entry {
        id: format!("c/{i}"),
        kind: Kind::Speech,
        user_id: "8:orgid:a".into(),
        name: "A".into(),
        text: format!("line {i}"),
        raw_text: None,
        is_final: true,
        at_ms: i,
        updated_ms: 0,
    };
    let mut rows = Vec::new();
    merge_captions(&mut rows, (0..120).map(row).collect(), 0);
    assert_eq!(rows.len(), MAX_CAPTIONS);
    assert_eq!(rows[0].id, "c/20");
    assert_eq!(rows[99].id, "c/119");
    // A repeat is dropped; an unnamed row in time order.
    merge(&mut rows, vec![row(50)]);
    assert_eq!(rows.len(), MAX_CAPTIONS);
    let mut anon = row(55);
    anon.id.clear();
    merge(&mut rows, vec![anon]);
    assert_eq!(rows.len(), MAX_CAPTIONS + 1);
    assert_eq!(rows[36].text, "line 55");
    // Results without text are no rows.
    assert!(
        results_from_live(&json!({ "recognitionResults": [{ "id": "x", "text": "" }] })).is_empty()
    );
}
