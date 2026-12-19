// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The call test's parsers, its Trouter wait and its requests (the call
//! itself needs Trouter, ICE and real media: see docs/testing/coverage.md).

use super::*;
use crate::test_support::{MockServer, Reply};
use crate::trouter::websocket::tests::{connect_local, local_server};
use futures::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

#[test]
fn a_failed_result_was_placed_but_carried_nothing() {
    let r = CallTestResult::failed(Some("busy".into()));
    assert!(r.call_placed);
    assert!(!r.call_accepted);
    assert_eq!(r.rejection_reason.as_deref(), Some("busy"));
    assert_eq!(r.packets_sent + r.packets_received, 0);
    assert_eq!(r.video_packets_sent + r.video_packets_received, 0);
    assert!(!r.echo_detected);
    assert!(!r.callee_never_joined);
    assert!(CallTestResult::failed(None).rejection_reason.is_none());
}

#[test]
fn the_conversation_service_comes_from_the_region() {
    assert_eq!(
        derive_epconv_url(&json!({
            "calling_conversationServiceUrl": "https://api.flightproxy.teams.microsoft.com/api/v2/epconv",
            "calling_potentialCallRequestUrl": "https://ignored"
        }))
        .as_deref(),
        Some("https://api.flightproxy.teams.microsoft.com/api/v2/epconv")
    );
    assert_eq!(
        derive_epconv_url(&json!({
            "calling_potentialCallRequestUrl": "https://cc.skype.com/api/v2/cc/potentialcall"
        }))
        .as_deref(),
        Some("https://cc.skype.com/api/v2/epconv")
    );
    assert_eq!(
        derive_epconv_url(&json!({
            "calling_potentialCallRequestUrl": "https://cc.skype.com/cc/v1/potentialcall"
        }))
        .as_deref(),
        Some("https://cc.skype.com/epconv")
    );
    assert_eq!(derive_epconv_url(&json!({})), None);
}

#[test]
fn a_call_end_is_described() {
    let v = json!({ "callEnd": { "code": 480, "subCode": 10037, "phrase": "Unavailable",
        "reason": "callNotAnswered", "resultCategories": ["Expected", "Success"] } });
    assert_eq!(
        check_call_end(&v).as_deref(),
        Some(
            "Call ended: Unavailable (code=480, subCode=10037, reason=callNotAnswered, categories=Expected,Success)"
        )
    );
    // Categories as one string; nothing else.
    let v = json!({ "callEnd": { "resultCategories": "Failure" } });
    assert_eq!(
        check_call_end(&v).as_deref(),
        Some("Call ended: unknown (code=0, subCode=0, reason=, categories=Failure)")
    );
    let v = json!({ "callEnd": {} });
    assert!(check_call_end(&v).unwrap().ends_with("categories=)"));
    assert_eq!(check_call_end(&json!({ "callAcceptance": {} })), None);
}

#[test]
fn a_session_rejection_is_described() {
    let v = json!({ "sessionRejection": { "code": 403, "subCode": 10500, "phrase": "Forbidden",
        "resultCategories": "Failure", "diagnosticContext": "abc" } });
    assert_eq!(
        check_session_rejection(&v).as_deref(),
        Some(
            "Call rejected: Forbidden (code=403, subCode=10500) resultCategories=Failure diag=abc"
        )
    );
    let v = json!({ "sessionRejection": {} });
    assert_eq!(
        check_session_rejection(&v).as_deref(),
        Some("Call rejected: unknown (code=0, subCode=0)")
    );
    assert_eq!(check_session_rejection(&json!({})), None);
}

fn gzip_base64(text: &str) -> String {
    use std::io::Write as _;
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(text.as_bytes()).unwrap();
    base64::engine::general_purpose::STANDARD.encode(enc.finish().unwrap())
}

#[test]
fn call_payloads_come_out_of_each_frame_shape() {
    // A Trouter delivery: the body is stringified JSON.
    let inner = json!({ "callEnd": { "code": 0 } });
    let frame = format!("3:::{}", json!({ "id": 1, "body": inner.to_string() }));
    assert_eq!(extract_call_payload(&frame), Some(inner.clone()));
    // An older delivery: under data.
    let frame = format!("3:::{}", json!({ "data": { "body": inner.to_string() } }));
    assert_eq!(extract_call_payload(&frame), Some(inner.clone()));
    // A body that is an object already.
    let frame = format!("3:::{}", json!({ "body": inner }));
    assert_eq!(extract_call_payload(&frame), Some(inner.clone()));
    // Gzipped and base64'd.
    let frame = format!(
        "3:::{}",
        json!({ "headers": { "X-Microsoft-Skype-Content-Encoding": "gzip" },
                "body": gzip_base64(&inner.to_string()) })
    );
    assert_eq!(extract_call_payload(&frame), Some(inner.clone()));
    // A body that isn't JSON: the frame's own JSON.
    let frame = format!("3:::{}", json!({ "body": "plain text" }));
    assert_eq!(
        extract_call_payload(&frame),
        Some(json!({ "body": "plain text" }))
    );
    // Socket.IO events carry their JSON directly.
    assert_eq!(
        extract_call_payload(r#"5:::{"name":"x"}"#),
        Some(json!({ "name": "x" }))
    );
    assert_eq!(
        extract_call_payload(r#"5::{"name":"y"}"#),
        Some(json!({ "name": "y" }))
    );
    // Heartbeats and broken frames carry nothing.
    assert_eq!(extract_call_payload("2::"), None);
    assert_eq!(extract_call_payload("3:::{not json"), None);
    assert_eq!(extract_json_from_frame("1::"), None);
    assert_eq!(extract_json_from_frame("3::{}"), Some("{}"));
}

#[test]
fn gzip_that_isnt_falls_back() {
    assert_eq!(decompress_gzip_base64("not base64!"), None);
    // Base64, but not gzip.
    assert_eq!(decompress_gzip_base64("aGVsbG8="), None);
    assert_eq!(
        decompress_gzip_base64(&gzip_base64("hello")).as_deref(),
        Some("hello")
    );
    // Claimed gzip that isn't: the plain body is used.
    let frame = format!(
        "3:::{}",
        json!({ "headers": { "X-Microsoft-Skype-Content-Encoding": "GZIP" },
                "body": "{\"a\":1}" })
    );
    assert_eq!(extract_call_payload(&frame), Some(json!({ "a": 1 })));
}

#[test]
fn the_callee_is_the_other_id_in_a_one_to_one_thread() {
    let t = "19:aaa_bbb@unq.gbl.spaces";
    assert_eq!(
        extract_callee_oid_from_thread(t, "aaa").as_deref(),
        Some("bbb")
    );
    assert_eq!(
        extract_callee_oid_from_thread(t, "bbb").as_deref(),
        Some("aaa")
    );
    // Neither is us: the second.
    assert_eq!(
        extract_callee_oid_from_thread(t, "ccc").as_deref(),
        Some("bbb")
    );
    assert_eq!(
        extract_callee_oid_from_thread("19:a_b_c@unq.gbl.spaces", "a"),
        None
    );
    assert_eq!(
        extract_callee_oid_from_thread("19:meeting_x@thread.v2", "a"),
        None
    );
    assert_eq!(extract_callee_oid_from_thread("aaa_bbb", "aaa"), None);
}

#[tokio::test]
async fn ending_by_url_posts_the_skype_token_and_ignores_the_answer() {
    let server = MockServer::start();
    let end = "https://cc-uswe-01.cc.skype.com/cc/v1/end/1";
    server.on("POST", end, |_| Reply::text(404, "already ended"));
    let http = crate::auth::token_hosts::http_client();
    end_call_by_url(&http, "test-skype", end).await.unwrap();
    let req = &server.requests_to(end)[0];
    assert_eq!(req.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(req.json(), json!({}));
}

#[tokio::test]
async fn me_is_read_from_graph() {
    let server = MockServer::start();
    let http = crate::auth::token_hosts::http_client();
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me",
        200,
        json!({ "displayName": "Test User", "mail": "t@example.test", "id": "x" }),
    );
    let me = fetch_me(&http, "test-graph").await.unwrap();
    assert_eq!(me.display_name.as_deref(), Some("Test User"));
    assert_eq!(me.mail.as_deref(), Some("t@example.test"));
    assert_eq!(
        server.requests()[0].header("authorization"),
        Some("Bearer test-graph")
    );
    server.on("GET", "https://graph.microsoft.com/v1.0/me", |_| {
        Reply::text(401, "expired")
    });
    let err = fetch_me(&http, "test-graph").await.unwrap_err();
    assert!(err.to_string().contains("401"), "{err:#}");
    assert!(err.to_string().contains("expired"), "{err:#}");
    server.on("GET", "https://graph.microsoft.com/v1.0/me", |_| {
        Reply::text(200, "not json")
    });
    let err = fetch_me(&http, "test-graph").await.unwrap_err();
    assert!(err.to_string().contains("Failed to parse"), "{err:#}");
}

/// A Trouter socket whose server sends `frames`, then reports every text
/// frame it got back.
async fn trouter_sending(
    frames: Vec<String>,
    close: bool,
) -> (
    crate::trouter::websocket::TrouterSocket,
    tokio::sync::mpsc::UnboundedReceiver<String>,
) {
    let (tx, got) = tokio::sync::mpsc::unbounded_channel::<String>();
    let url = local_server(move |mut ws| async move {
        for f in frames {
            let _ = ws.send(Message::text(f)).await;
        }
        if close {
            let _ = ws.close(None).await;
            return;
        }
        while let Some(Ok(m)) = ws.next().await {
            if let Message::Text(t) = m {
                let _ = tx.send(t.to_string());
            }
        }
    })
    .await;
    (connect_local(&url).await, got)
}

fn delivery(body: serde_json::Value) -> String {
    format!("3:::{}", json!({ "body": body.to_string() }))
}

#[tokio::test]
async fn the_acceptance_brings_the_answer_and_the_call_links() {
    let acceptance = json!({ "callAcceptance": {
        "mediaContent": { "blob": "v=0 answer" },
        "links": { "end": "https://cc/end", "acknowledgement": "https://cc/ack",
                   "callLeg": "https://cc/leg", "applyChannelParameters": "https://cc/apply" }
    } });
    let (mut ws, mut got) = trouter_sending(
        vec![
            "2::".into(),
            "1::".into(),
            delivery(json!({ "callProgress": {} })),
            delivery(acceptance),
        ],
        false,
    )
    .await;
    let r = wait_for_call_acceptance(&mut ws, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(r.sdp_blob.as_deref(), Some("v=0 answer"));
    assert_eq!(r.end_url.as_deref(), Some("https://cc/end"));
    assert_eq!(r.acknowledgement_url.as_deref(), Some("https://cc/ack"));
    assert_eq!(r.call_leg_url.as_deref(), Some("https://cc/leg"));
    assert_eq!(
        r.apply_channel_params_url.as_deref(),
        Some("https://cc/apply")
    );
    assert!(r.rejection_reason.is_none());
    // The heartbeat was answered.
    assert_eq!(got.recv().await.as_deref(), Some("2::"));
}

#[tokio::test]
async fn a_media_answer_has_its_links_at_the_top() {
    let (mut ws, _got) = trouter_sending(
        vec![delivery(json!({
            "mediaContent": { "blob": "v=0 media" },
            "links": { "end": "https://cc/end2" }
        }))],
        false,
    )
    .await;
    let r = wait_for_call_acceptance(&mut ws, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(r.sdp_blob.as_deref(), Some("v=0 media"));
    assert_eq!(r.end_url.as_deref(), Some("https://cc/end2"));
    assert_eq!(r.acknowledgement_url, None);
}

#[tokio::test]
async fn rejections_ends_and_answerless_acceptances_fail_the_wait() {
    let (mut ws, _g) = trouter_sending(
        vec![delivery(
            json!({ "sessionRejection": { "code": 486, "phrase": "Busy" } }),
        )],
        false,
    )
    .await;
    let r = wait_for_call_acceptance(&mut ws, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(
        r.rejection_reason.as_deref(),
        Some("Call rejected: Busy (code=486, subCode=0)")
    );
    assert!(r.sdp_blob.is_none());

    let (mut ws, _g) = trouter_sending(
        vec![delivery(
            json!({ "callEnd": { "code": 410, "phrase": "Gone" } }),
        )],
        false,
    )
    .await;
    let r = wait_for_call_acceptance(&mut ws, Duration::from_secs(10))
        .await
        .unwrap();
    assert!(
        r.rejection_reason
            .unwrap()
            .starts_with("Call ended: Gone (code=410")
    );

    let (mut ws, _g) = trouter_sending(
        vec![delivery(
            json!({ "callAcceptance": { "links": { "end": "https://cc/e" } } }),
        )],
        false,
    )
    .await;
    let r = wait_for_call_acceptance(&mut ws, Duration::from_secs(10))
        .await
        .unwrap();
    assert!(r.sdp_blob.is_none());
    assert_eq!(r.end_url.as_deref(), Some("https://cc/e"));
    assert!(r.rejection_reason.unwrap().contains("without SDP"));
}

#[tokio::test]
async fn a_closed_socket_or_silence_ends_the_wait() {
    let (mut ws, _g) = trouter_sending(vec!["1::".into()], true).await;
    let err = wait_for_call_acceptance(&mut ws, Duration::from_secs(10))
        .await
        .err()
        .unwrap();
    assert!(err.to_string().contains("WebSocket closed"), "{err:#}");

    let (mut ws, _g) = trouter_sending(Vec::new(), false).await;
    let err = wait_for_call_acceptance(&mut ws, Duration::from_millis(200))
        .await
        .err()
        .unwrap();
    assert!(
        err.to_string()
            .contains("Timeout waiting for call acceptance"),
        "{err:#}"
    );
}

/// A configuration with only what each check needs.
fn config_with(skype: bool, ic3: bool, gtms: bool) -> crate::config::Config {
    let mut c = crate::test_support::signed_in_config();
    if !skype {
        c.skype_token = None;
    }
    if !ic3 {
        c.ic3_token = None;
    }
    if !gtms {
        c.region_gtms = None;
    }
    c
}

async fn run_with(config: crate::config::Config, record: bool, echo: bool) -> String {
    let server = MockServer::start();
    let _client = server.sign_in_with(config);
    let err = run_call_test(1, record, echo, None, false, false, false)
        .await
        .expect_err("the call test needs what it lacks");
    // Nothing reached the network.
    assert!(server.requests().is_empty());
    format!("{err:#}")
}

#[tokio::test]
async fn the_call_test_needs_current_tokens_and_the_region() {
    assert!(
        run_with(config_with(false, true, true), false, true)
            .await
            .contains("No skype token")
    );
    let mut expired = config_with(true, true, true);
    expired.skype_token = Some(crate::auth::StoredToken::new("old".into(), Some(0)));
    assert!(
        run_with(expired, false, true)
            .await
            .contains("Skype token expired")
    );
    assert!(
        run_with(config_with(true, false, true), false, true)
            .await
            .contains("No IC3 token")
    );
    let mut expired = config_with(true, true, true);
    expired.ic3_token = Some(crate::auth::StoredToken::new("old".into(), Some(0)));
    assert!(
        run_with(expired, false, true)
            .await
            .contains("IC3 token expired")
    );
    let mut no_recorder = config_with(true, true, true);
    no_recorder.recorder_token = None;
    assert!(
        run_with(no_recorder, true, true)
            .await
            .contains("No recorder token")
    );
    let mut expired = config_with(true, true, true);
    expired.recorder_token = Some(crate::auth::StoredToken::new("old".into(), Some(0)));
    assert!(
        run_with(expired, true, true)
            .await
            .contains("Recorder token expired")
    );
    assert!(
        run_with(config_with(true, true, false), false, true)
            .await
            .contains("No region_gtms")
    );
}

#[tokio::test]
async fn the_call_test_needs_to_know_who_calls_and_where() {
    // No identity, and a Skype token that names nobody.
    let mut c = crate::config::Config {
        skype_token: Some(crate::auth::StoredToken::new("opaque".into(), Some(3600))),
        ic3_token: Some(crate::auth::StoredToken::new("ic3".into(), Some(3600))),
        ..Default::default()
    };
    c.set_region_gtms(json!({}));
    assert!(
        run_with(c, false, true)
            .await
            .contains("Cannot tell the signed-in user's MRI")
    );
    // The channel test without its channel.
    if std::env::var("TEAMS_AV_TEST_THREAD_ID").is_err() {
        assert!(
            run_with(config_with(true, true, true), false, false)
                .await
                .contains("TEAMS_AV_TEST_THREAD_ID")
        );
    }
}
