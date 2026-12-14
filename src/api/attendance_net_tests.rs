// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Attendance reports' requests against the local test server.

use super::*;
use crate::test_support::{ME_OID, MINTED_TOKEN, MockServer, Reply};
use serde_json::json;

const THREAD: &str = "19:meeting_ATT@thread.v2";
const CALL: &str = "5ad9ff0e-405b-4ad7-975f-22fbef6cc491";

fn bearer() -> String {
    format!("Bearer {MINTED_TOKEN}")
}

#[tokio::test]
async fn history_lists_the_reports() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{BASE}/history");
    server.json(
        "GET",
        &url,
        200,
        json!({"reports": [{"callId": CALL, "attendeeCount": 3}]}),
    );
    let got = history(&client, THREAD, ME_OID, Some("1794372973956"))
        .await
        .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0]["attendeeCount"], 3);
    let sent = &server.requests_to(&url)[0];
    assert_eq!(sent.query("threadId").as_deref(), Some(THREAD));
    assert_eq!(sent.query("organizerObjectId").as_deref(), Some(ME_OID));
    assert_eq!(sent.query("messageId").as_deref(), Some("1794372973956"));
    assert_eq!(sent.query("uiSource").as_deref(), Some("channelChiclet"));
    assert_eq!(sent.header("authorization"), Some(bearer().as_str()));

    server.json("GET", &url, 200, json!({}));
    assert!(
        history(&client, THREAD, ME_OID, None)
            .await
            .unwrap()
            .is_empty()
    );
    server.on("GET", &url, |_| Reply::status(403));
    let e = history(&client, THREAD, ME_OID, None).await.unwrap_err();
    assert!(format!("{e:#}").contains("Attendance report"));
    let before = server.requests().len();
    assert!(
        history(&client, "19:x&y@thread.v2", ME_OID, None)
            .await
            .is_err()
    );
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn a_report_reads_every_page() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.on("GET", &format!("{BASE}?"), |req| {
        let page: u32 = req.query("pageIndex").unwrap().parse().unwrap();
        Reply::json(
            200,
            json!({
                "summary": {"attendeeCount": 3},
                "participants": [{"displayName": format!("P{page}")}],
                "pageIndex": page,
                "totalPages": 3,
            }),
        )
    });
    let got = report(&client, THREAD, CALL, ME_OID, None).await.unwrap();
    let names: Vec<_> = got["participants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["displayName"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names, ["P0", "P1", "P2"]);
    assert_eq!(got["summary"]["attendeeCount"], 3);
    let sent = server.requests_to(&format!("{BASE}?"));
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].query("callId").as_deref(), Some(CALL));
    assert_eq!(sent[0].query("uiSource").as_deref(), Some("meetingchat"));
    assert_eq!(sent[2].query("pageIndex").as_deref(), Some("2"));

    // Not a call: nothing asked; a failed later page fails the report.
    assert!(report(&client, THREAD, "call", ME_OID, None).await.is_err());
    assert_eq!(server.requests_to(&format!("{BASE}?")).len(), 3);
    server.on("GET", &format!("{BASE}?"), |req| {
        if req.query("pageIndex").as_deref() == Some("0") {
            Reply::json(200, json!({"participants": [], "totalPages": 2}))
        } else {
            Reply::status(500)
        }
    });
    assert!(report(&client, THREAD, CALL, ME_OID, None).await.is_err());
}

#[tokio::test]
async fn the_report_file_with_its_name() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{BASE}/file");
    server.on("GET", &url, |_| {
        Reply::bytes(200, "text/csv", b"Summary\t1".to_vec()).header(
            "content-disposition",
            "attachment; filename*=UTF-8''Attendance%20report.csv",
        )
    });
    let (name, bytes) = file(&client, THREAD, CALL, ME_OID).await.unwrap();
    assert_eq!(name.as_deref(), Some("Attendance report.csv"));
    assert_eq!(bytes, b"Summary\t1");
    let sent = &server.requests_to(&url)[0];
    assert_eq!(sent.query("locale").as_deref(), Some("en"));
    assert!(sent.query("timeZoneId").is_some_and(|z| !z.is_empty()));
    assert_eq!(sent.header("authorization"), Some(bearer().as_str()));

    // No name; a refusal; bad ids.
    server.on("GET", &url, |_| Reply::bytes(200, "text/csv", vec![1]));
    assert_eq!(file(&client, THREAD, CALL, ME_OID).await.unwrap().0, None);
    server.on("GET", &url, |_| Reply::status(404));
    assert!(file(&client, THREAD, CALL, ME_OID).await.is_err());
    assert!(file(&client, THREAD, "x", ME_OID).await.is_err());
    assert!(file(&client, THREAD, CALL, "x").await.is_err());
}

#[test]
fn odd_disposition_names() {
    assert_eq!(file_name("attachment; filename=\"..\""), None);
    assert_eq!(
        file_name("attachment; filename*=\"a.csv\""),
        Some("a.csv".into())
    );
    assert!(check("19:a@thread.skype", ME_OID, None).is_ok());
    assert!(check("19:a@thread.v2", ME_OID, Some("")).is_err());
}
