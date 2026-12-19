// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The call test's recording flow (recorder bot, call recorder commands),
//! through the local HTTPS test server and a local Trouter socket.

use super::*;
use crate::test_support::{MockServer, Reply};
use crate::trouter::websocket::tests::{connect_local, local_server};
use base64::Engine as _;
use futures::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

const CONTROLLER: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/Y29udg?i=2";
const REC_HOST: &str = "aks-prod-euwe-p01-api.callrecorder.teams.cloud.microsoft:12345";
const SURL: &str = "https://pub-ent-usea-01-t.trouter.teams.microsoft.com/v4/f/abc/";

fn rec_base() -> String {
    format!("https://api.flightproxy.teams.microsoft.com/api/v2/ep/{REC_HOST}")
}

fn request(add: Option<&'static str>) -> RecordingRequest<'static> {
    RecordingRequest {
        conversation_controller: CONTROLLER,
        caller_mri: "8:orgid:me",
        participant_id: "leg-1",
        endpoint_id: "ep-1",
        chain_id: "chain-1",
        message_id: "msg-1",
        thread_id: "19:t@thread.v2",
        display_name: "Test User",
        trouter_surl: SURL,
        ic3_token: "test-ic3",
        recorder_token: "test-recorder",
        skype_token: "test-skype",
        add_participant_url_override: add,
    }
}

/// The 16 bytes of a GUID as the conversation URL encodes them (the first
/// three groups little-endian).
const GUID_BYTES: [u8; 16] = [
    0x78, 0x56, 0x34, 0x12, 0x34, 0x12, 0x78, 0x56, 0x9a, 0xbc, 0xde, 0xf0, 0x12, 0x34, 0x56, 0x78,
];
const GUID: &str = "12345678-1234-5678-9abc-def012345678";

fn guid_b64() -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(GUID_BYTES)
}

#[test]
fn recording_asks_for_the_recorders_features_in_normal_mode() {
    let base = recorder_features();
    assert_eq!(base["useUnmixedAudio"], true);
    assert!(base.get("recordingMode").is_none());
    let rec = recording_features();
    assert_eq!(rec["recordingMode"], "Normal");
    assert_eq!(rec["enablePPTSharing"], true);
}

#[test]
fn conversation_ids_decode_their_guid() {
    assert_eq!(decode_base64_uuid(&guid_b64()).as_deref(), Some(GUID));
    // Not 16 bytes, or not base64.
    assert_eq!(decode_base64_uuid("YWJj"), None);
    assert_eq!(decode_base64_uuid("!!"), None);
    assert_eq!(
        extract_conversation_id(&format!("https://x.conv.skype.com/conv/{}?a=1", guid_b64()))
            .as_deref(),
        Some(GUID)
    );
    assert_eq!(extract_conversation_id("https://x/conv/"), None);
    assert_eq!(extract_conversation_id("https://x/other/abc"), None);
}

#[test]
fn the_bot_is_added_at_add_participant() {
    assert_eq!(
        derive_add_participant_url_for_bot("https://h/conv/c?i=1"),
        "https://h/conv/c/addParticipant?i=1"
    );
    assert_eq!(
        derive_add_participant_url_for_bot("https://h/conv/c/"),
        "https://h/conv/c/addParticipant"
    );
}

#[test]
fn the_recorders_session_is_found_in_the_conversation() {
    // Its command URL.
    assert_eq!(
        extract_recorder_conv_id(r#"{"u":"https://h/v2/oncommand/rec-1?x=1"}"#).as_deref(),
        Some("rec-1")
    );
    // A GUID near the recorder's name.
    let near = format!(r#"{{"host":"callrecorder","id":"{GUID}"}}"#);
    assert_eq!(extract_recorder_conv_id(&near).as_deref(), Some(GUID));
    // An empty command id, and nothing like a GUID.
    assert_eq!(extract_recorder_conv_id(r#"{"u":"/v2/oncommand/"}"#), None);
    assert_eq!(
        extract_recorder_conv_id(r#"{"host":"callrecorder-x-y"}"#),
        None
    );
    assert_eq!(extract_recorder_conv_id("{}"), None);
}

#[test]
fn the_recorder_service_comes_from_its_host_or_the_bots_conversation() {
    let with_host = json!({ "participants": [{ "id": RECORDER_BOT_MRI,
        "conversationController": format!("{}/v2/oncommand/rec-7", rec_base()) }] });
    assert_eq!(
        extract_recorder_from_payload(&with_host),
        Some((rec_base(), "rec-7".to_string()))
    );
    // The bot's conversation: the default recorder, its GUID.
    let by_bot = json!({ "participants": [
        { "id": "8:orgid:someone", "conversationController": "https://h/conv/zzz" },
        { "id": RECORDER_BOT_MRI,
          "endpoints": [{ "conversationController": format!("https://h/conv/{}", guid_b64()) }] }
    ] });
    assert_eq!(
        extract_recorder_from_payload(&by_bot),
        Some((RECORDER_SERVICE_BASE.to_string(), GUID.to_string()))
    );
    // A recorder host with no session, and a bot with no conversation.
    let no_session = json!({ "x": format!("{REC_HOST}/other") });
    assert_eq!(extract_recorder_from_payload(&no_session), None);
    let bare_bot = json!({ "participants": [{ "id": RECORDER_BOT_MRI }] });
    assert_eq!(extract_recorder_from_payload(&bare_bot), None);
    assert_eq!(extract_recorder_from_payload(&json!({})), None);
}

fn params(add: &str) -> RecordingParams<'_> {
    RecordingParams {
        caller_mri: "8:orgid:me",
        participant_id: "leg-1",
        endpoint_id: "ep-1",
        chain_id: "chain-1",
        message_id: "msg-1",
        thread_id: "19:t@thread.v2",
        display_name: "Test User",
        trouter_surl: SURL,
        ic3_token: "test-ic3",
        recorder_token: "test-recorder",
        skype_token: "test-skype",
        conversation_id: "conv-1",
        add_participant_url: add,
    }
}

#[tokio::test]
async fn the_recorder_bot_is_invited_with_its_bot_data() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let add = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/c/addParticipant";
    server.on("POST", add, |_| {
        Reply::json(200, json!({ "ok": 1 })).header("x-microsoft-skype-cached-response", "1")
    });
    let http = crate::auth::token_hosts::http_client();
    let body = add_recorder_bot(&http, &params(add)).await.unwrap();
    assert!(body.contains("ok"));
    let req = &server.requests_to(add)[0];
    assert_eq!(req.header("authorization"), Some("Bearer test-ic3"));
    assert_eq!(req.header("x-microsoft-skype-chain-id"), Some("chain-1"));
    assert_ne!(req.header("x-microsoft-skype-message-id"), Some("msg-1"));
    assert_eq!(req.header("x-ms-migration"), Some("True"));
    let sent = req.json();
    assert_eq!(sent["participants"]["to"][0]["id"], RECORDER_BOT_MRI);
    let bot = &sent["participantInvitationData"]["botData"];
    assert_eq!(bot["callId"], "chain-1");
    assert_eq!(bot["threadId"], "19:t@thread.v2");
    assert_eq!(bot["initiatorUserToken"], "test-recorder");
    assert_eq!(bot["mode"], "RecordingAndTranscription");
    assert_eq!(
        sent["links"]["addParticipantSuccess"],
        trouter_callback(SURL, "ep-1", "conversation/addParticipantSuccess/")
    );
    let long = "e".repeat(2000);
    server.on("POST", add, move |_| Reply::text(500, &long));
    let err = add_recorder_bot(&http, &params(add)).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("Add recorder bot failed (500"), "{msg}");
    assert!(msg.len() < 700, "{}", msg.len());
}

/// A Trouter socket whose server sends `frames`, then closes or stays open.
async fn trouter(frames: Vec<String>, close: bool) -> TrouterSocket {
    let url = local_server(move |mut ws| async move {
        for f in frames {
            let _ = ws.send(Message::text(f)).await;
        }
        if close {
            let _ = ws.close(None).await;
            return;
        }
        while let Some(Ok(_)) = ws.next().await {}
    })
    .await;
    connect_local(&url).await
}

#[tokio::test]
async fn recording_starts_transcription_then_recording_and_stops_both() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let add = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/Y29udg/addParticipant";
    server.json(
        "POST",
        add,
        200,
        json!({ "participants": [{ "id": RECORDER_BOT_MRI,
            "conversationController": format!("{}/v2/oncommand/rec-9", rec_base()) }] }),
    );
    let command = format!("{}/v2/oncommand/rec-9", rec_base());
    server.json("POST", &command, 200, json!({}));
    let http = crate::auth::token_hosts::http_client();
    let mut ws = trouter(Vec::new(), false).await;
    // No addParticipant link: derived from the controller.
    let session = start_call_recording(&http, &mut ws, &request(None))
        .await
        .unwrap();
    assert_eq!(session.recorder_base, rec_base());
    assert_eq!(session.conversation_id, "rec-9");
    assert_eq!(session.recorder_token, "test-recorder");
    assert_eq!(session.caller_mri, "8:orgid:me");
    assert_eq!(server.requests()[0].url, format!("{add}?i=2"));

    let commands = server.requests_to(&command);
    assert_eq!(commands.len(), 2);
    for c in &commands {
        assert_eq!(c.header("authorization"), Some("Bearer test-recorder"));
        assert_eq!(c.header("x-skypetoken"), Some("test-skype"));
        assert_eq!(c.header("x-microsoft-skype-chain-id"), Some("chain-1"));
    }
    let transcription = commands[0].json();
    assert_eq!(transcription["action"], "start");
    assert_eq!(transcription["mode"], "transcription");
    assert_eq!(transcription["processingModes"], json!(["closedCaptions"]));
    assert_eq!(transcription["participantLegId"], "leg-1");
    let recording = commands[1].json();
    assert_eq!(
        recording["processingModes"],
        json!(["recording", "realTimeTranscript"])
    );
    let params = &recording["actionParameters"];
    assert_eq!(params["recordingFeatures"]["recordingMode"], "Normal");
    assert_eq!(
        params["recordingStorageSettings"][0]["StorageType"],
        "OnedriveForBusiness"
    );
    assert!(
        params["recordingStorageSettings"][0]["FileName"]
            .as_str()
            .unwrap()
            .ends_with("-Meeting Recording")
    );

    // Stopping: recording, then transcription; answers are only logged.
    server.on("POST", &command, |_| Reply::text(404, "no session"));
    stop_call_recording(&http, &session).await.unwrap();
    let commands = server.requests_to(&command);
    assert_eq!(commands.len(), 4);
    let stop_rec = commands[2].json();
    assert_eq!(stop_rec["action"], "stop");
    assert!(stop_rec.get("mode").is_none());
    let stop_tr = commands[3].json();
    assert_eq!(stop_tr["action"], "stop");
    assert_eq!(stop_tr["mode"], "transcription");
}

#[tokio::test]
async fn the_recorder_found_on_trouter_after_acknowledging_the_call() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let add = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/c/addParticipant";
    let ack = "https://cc-uswe-01.cc.skype.com/cc/v1/ack/1";
    server.json("POST", add, 200, json!({ "nothing": "here" }));
    server.json("POST", ack, 202, json!({}));
    let command = format!("{RECORDER_SERVICE_BASE}/v2/oncommand/{GUID}");
    server.json("POST", &command, 200, json!({}));
    let bot = json!({ "participants": [{ "id": RECORDER_BOT_MRI,
        "conversationController": format!("https://h/conv/{}", guid_b64()) }] });
    let frames = vec![
        "2::".to_string(),
        r#"5:::{"name":"trouter.connected"}"#.to_string(),
        format!(
            "3:::{}",
            json!({ "body": json!({ "callAcceptance": { "links": { "acknowledgement": ack } } }).to_string() })
        ),
        format!(
            "3:::{}",
            json!({ "body": json!({ "other": 1 }).to_string() })
        ),
        format!("3:::{}", json!({ "body": bot.to_string() })),
    ];
    let mut ws = trouter(frames, false).await;
    let http = crate::auth::token_hosts::http_client();
    let session = start_call_recording(&http, &mut ws, &request(Some(add)))
        .await
        .unwrap();
    assert_eq!(session.recorder_base, RECORDER_SERVICE_BASE);
    assert_eq!(session.conversation_id, GUID);
    // The call acceptance was acknowledged on the way.
    let acks = server.requests_to(ack);
    assert_eq!(acks.len(), 1);
    assert!(acks[0].json()["callAcceptanceAcknowledgement"]["links"]["end"].is_string());
    assert_eq!(server.requests_to(&command).len(), 2);
}

#[tokio::test]
async fn no_recorder_anywhere_fails_the_recording() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let add = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/c/addParticipant";
    server.json("POST", add, 200, json!({}));
    let http = crate::auth::token_hosts::http_client();
    let mut ws = trouter(vec!["1::".into()], true).await;
    let err = start_call_recording(&http, &mut ws, &request(Some(add)))
        .await
        .err()
        .unwrap();
    assert!(
        err.to_string()
            .contains("Cannot determine recorder service URL"),
        "{err:#}"
    );
    // A refused transcription stops the flow before the recording.
    server.json(
        "POST",
        add,
        200,
        json!({ "u": format!("{}/v2/oncommand/rec-3", rec_base()) }),
    );
    let command = format!("{}/v2/oncommand/rec-3", rec_base());
    server.on("POST", &command, |_| Reply::text(403, "not allowed"));
    let mut ws = trouter(Vec::new(), false).await;
    let err = start_call_recording(&http, &mut ws, &request(Some(add)))
        .await
        .err()
        .unwrap();
    assert!(
        err.to_string().contains("Start transcription failed (403"),
        "{err:#}"
    );
    assert_eq!(server.requests_to(&command).len(), 1);
    // A refused recording.
    server.sequence(
        "POST",
        &command,
        vec![Reply::json(200, json!({})), Reply::text(409, "busy")],
    );
    let mut ws = trouter(Vec::new(), false).await;
    let err = start_call_recording(&http, &mut ws, &request(Some(add)))
        .await
        .err()
        .unwrap();
    assert!(
        err.to_string().contains("Start recording failed (409"),
        "{err:#}"
    );
}

#[tokio::test]
async fn waiting_for_the_recorder_ends_on_silence_or_a_closed_socket() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let http = crate::auth::token_hosts::http_client();
    let p = ConversationCallParams {
        ic3_token: "t",
        trouter_surl: SURL,
        caller_mri: "8:orgid:me",
        caller_display_name: "",
        endpoint_id: "ep",
        participant_id: "p",
        thread_id: "",
        chain_id: "c",
        message_id: "m",
        caller_oid: "",
        tenant_id: "",
    };
    let mut ws = trouter(Vec::new(), false).await;
    assert_eq!(
        wait_for_recorder_info(&mut ws, Duration::from_millis(200), &http, &p).await,
        None
    );
    // A recorder-looking frame that names no session is passed over.
    let frames = vec![format!(
        "3:::{}",
        json!({ "body": json!({ "x": "addParticipantSuccess" }).to_string() })
    )];
    let mut ws = trouter(frames, true).await;
    assert_eq!(
        wait_for_recorder_info(&mut ws, Duration::from_secs(10), &http, &p).await,
        None
    );
    // An acknowledgement that fails is only logged.
    let frames = vec![
        format!(
            "3:::{}",
            json!({ "body": json!({ "links": { "acknowledgement": "https://evil.example/ack" } }).to_string() })
        ),
        format!(
            "3:::{}",
            json!({ "body": json!({ "u": format!("{}/v2/oncommand/rec-4", rec_base()) }).to_string() })
        ),
    ];
    let mut ws = trouter(frames, false).await;
    assert_eq!(
        wait_for_recorder_info(&mut ws, Duration::from_secs(10), &http, &p).await,
        Some((rec_base(), "rec-4".to_string()))
    );
    assert!(server.requests().is_empty());
}
