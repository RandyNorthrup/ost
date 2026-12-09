// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Audio recaps' requests against the local test server
//! ([`crate::test_support::MockServer`]): AugLoop's token, and AugLoop's
//! WebSocket session played by a stand-in ([`MockServer::websocket`]).

use super::*;
use crate::test_support::{MINTED_TOKEN, MockServer, Reply, TENANT, WsPeer, signed_in_config};
use std::sync::{Arc, Mutex};

/// [`signed_in_config`] for an account of its own: no token another test
/// minted is kept for it, so the refused mint ends the request before
/// AugLoop's socket.
fn own_account() -> crate::config::Config {
    let mut config = signed_in_config();
    config.set_identity(crate::identity::AccountIdentity::work(
        &uuid::Uuid::new_v4().to_string(),
        Some(TENANT.into()),
        None,
        None,
    ));
    config
}

/// A server whose Azure AD refuses every token.
fn refusing() -> MockServer {
    let server = MockServer::start();
    server.sign_in_with(own_account());
    server.on("POST", "https://login.microsoftonline.com/", |_| {
        Reply::json(
            400,
            json!({ "error": "invalid_grant", "error_description": "AADSTS70000" }),
        )
    });
    server
}

/// The scopes the token requests asked for.
fn scopes_asked(server: &MockServer) -> Vec<String> {
    server
        .requests()
        .iter()
        .filter_map(|r| {
            url::form_urlencoded::parse(&r.body)
                .find(|(k, _)| k == "scope")
                .map(|(_, v)| v.into_owned())
        })
        .collect()
}

fn meeting(n: i64) -> Meeting {
    Meeting {
        subject: format!("Meeting {n}"),
        start_ms: 1_763_654_400_000 + n * 3_600_000,
        end_ms: 1_763_656_200_000 + n * 3_600_000,
        ..Default::default()
    }
}

#[tokio::test]
async fn audio_recaps_ask_augloops_token_before_its_socket() {
    let server = refusing();
    let e = generate(&meeting(0), "en-US").await.unwrap_err();
    assert!(format!("{e:#}").contains("invalid_grant"), "{e:#}");
    let e = delete(&["P1".into()], "en-US").await.unwrap_err();
    assert!(format!("{e:#}").contains("invalid_grant"), "{e:#}");
    let e = generate_multi(
        &[meeting(0), meeting(1)],
        "Casual",
        "fr-FR",
        "en-US",
        &|_| {},
    )
    .await
    .unwrap_err();
    assert!(format!("{e:#}").contains("invalid_grant"), "{e:#}");
    assert_eq!(
        scopes_asked(&server),
        ["https://augloop.office.com/v2/.default offline_access"; 3]
    );
    // Only Azure AD was asked.
    assert!(
        server
            .requests()
            .iter()
            .all(|r| r.url.starts_with("https://login.microsoftonline.com/"))
    );
}

#[tokio::test]
async fn generate_audio_recap_takes_one_to_eight_meetings() {
    let server = refusing();
    let e = generate_multi(&[], "Casual", "en-US", "en-US", &|_| {})
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Select up to 8 meetings");
    let nine: Vec<Meeting> = (0..9).map(meeting).collect();
    let e = generate_multi(&nine, "Casual", "en-US", "en-US", &|_| {})
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Select up to 8 meetings");
    assert!(server.requests().is_empty());
}

#[test]
fn styles_and_multi_meeting_signals_are_teams() {
    assert_eq!(style("Newscast"), ("Single", "newscast"));
    assert_eq!(style("Casual"), ("Dual", "casual"));
    assert_eq!(style("Executive"), ("Dual", "formal"));
    let v = generation_signal_multi(&[meeting(2), meeting(0)], style("Newscast"), "de-DE", "G1");
    // The range runs from the first start to the last end.
    assert_eq!(
        v["range"],
        json!({ "startDateTime": "2025-11-20T16:00:00.000Z", "endDateTime": "2025-11-20T18:30:00.000Z" })
    );
    assert_eq!(
        v["style"],
        json!({ "format": "Single", "tone": "newscast" })
    );
    assert_eq!(v["language"], "de-DE");
    assert_eq!(v["generationId"], "G1");
    assert!(v.get("podcastType").is_none());
    assert_eq!(v["eventsWithTranscripts"].as_array().unwrap().len(), 2);
    assert_eq!(
        v["eventsWithTranscripts"][0]["event"]["subject"],
        "Meeting 2"
    );
    // No meetings: no range.
    assert_eq!(
        generation_signal_multi(&[], style(""), "en-US", "G")["range"],
        json!({ "startDateTime": "1970-01-01T00:00:00.000Z", "endDateTime": "1970-01-01T00:00:00.000Z" })
    );
}

#[test]
fn failed_generations_and_chapters_read_as_teams() {
    let g = generation_from(&json!({
        "H_": { "T_": "AugLoop_TeamsRecapPodcast_TeamsRecapPodcastGenerationAnnotation" },
        "workflowStatus": 3, "workflowStatusMessage": "NoValidMeetingInsightError"
    }))
    .unwrap();
    assert_eq!(g.status, "FAILED");
    assert!(no_insight(&g.message));
    assert!(no_insight("NoValidMeetingFoundError"));
    assert!(!no_insight("Throttled"));
    assert!(g.podcast.is_null());
    assert!(generation_from(&json!({ "H_": { "T_": "Other" } })).is_none());
    let podcast = json!({ "chapters": [
        { "status": "Completed", "audioFile": { "fileUrl": "https://x/1.mp3" } },
        { "status": "NotStarted", "audioFile": { "fileUrl": "" } },
        {}
    ] });
    assert_eq!(
        chapter_states(&podcast),
        [
            ("Completed".to_string(), true),
            ("NotStarted".to_string(), false),
            (String::new(), false)
        ]
    );
    assert!(has_chapters(&podcast));
    assert!(!has_chapters(
        &json!({ "chapters": [{ "status": "Failed" }] })
    ));
    assert!(!has_chapters(&json!({})));
}

/// What the stand-in AugLoop does once the session is set up.
#[derive(Clone)]
enum Step {
    /// A frame to the client.
    Send(Value),
    /// A keepalive; the client answers it.
    Keepalive,
    /// Close the socket from AugLoop's side.
    Close,
}

/// A stand-in AugLoop: it answers the client's SessionInit with a session
/// key (after a keepalive and a status frame the client skips), reads the
/// client's `annotations` activations, the seed, the token and the signal,
/// then plays `steps`, keeping everything the client sent.
fn augloop(server: &MockServer, annotations: usize, steps: Vec<Step>) -> Arc<Mutex<Vec<Value>>> {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let kept = sent.clone();
    server.websocket(move |mut peer: WsPeer| {
        let keep = |v: Value| kept.lock().unwrap().push(v);
        keep(json!({"url": peer.url.clone(), "origin": peer.header("origin")}));
        let Some(init) = peer.recv_json() else { return };
        keep(init);
        peer.send_text("~");
        peer.send_json(&json!({"H_": {"T_": "AugLoop_Session_Protocol_StatusMessage"}}));
        peer.send_json(&json!({"sessionKey": "key-1"}));
        for _ in 0..annotations + 3 {
            let Some(m) = peer.recv_json() else { return };
            keep(m);
        }
        for step in &steps {
            match step {
                Step::Send(v) => {
                    peer.send_json(v);
                    if v["messageId"]
                        .as_str()
                        .is_some_and(|id| id.starts_with('s'))
                    {
                        let Some(ack) = peer.recv_json() else { return };
                        keep(ack);
                    }
                }
                Step::Keepalive => {
                    peer.send_text("~");
                    let Some(answer) = peer.recv_text() else {
                        return;
                    };
                    keep(json!({"keepalive": answer}));
                }
                Step::Close => {
                    peer.close();
                    return;
                }
            }
        }
        // Until the client closes.
        while peer.recv_text().is_some() {}
    });
    sent
}

fn result(body: Value) -> Step {
    Step::Send(json!({"ops": [{"items": [{"id": "r", "body": body}]}]}))
}

const GENERATION: &str = "AugLoop_TeamsRecapPodcast_TeamsRecapPodcastGenerationAnnotation";

#[tokio::test]
async fn an_audio_recap_is_made_over_augloop_as_teams_makes_it() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let sent = augloop(
        &server,
        1,
        vec![
            Step::Keepalive,
            Step::Send(json!({"messageId": "s7", "ops": [{"items": [{"body": {
                "H_": {"T_": GENERATION},
                "podcast": {"id": "P1", "status": "InProgress", "chapters": [{"status": "InProgress"}]}}}]}]})),
            result(json!({"H_": {"T_": "Something_Else"}})),
            result(json!({"H_": {"T_": GENERATION}})),
            result(json!({"H_": {"T_": GENERATION},
                "podcast": {"id": "P1", "status": "Completed", "statusMessage": "done"}})),
        ],
    );
    let updates: Mutex<Vec<Generation>> = Mutex::new(Vec::new());
    let g = generate_multi(
        &[meeting(1), meeting(2)],
        "Casual",
        "en-US",
        "fr-FR",
        &|g| updates.lock().unwrap().push(g.clone()),
    )
    .await
    .unwrap();
    assert_eq!(g.status, "COMPLETED");
    assert_eq!(g.message, "done");
    assert_eq!(g.podcast["id"], "P1");
    let updates = updates.into_inner().unwrap();
    assert_eq!(updates.len(), 2, "{updates:?}");
    assert!(updates.iter().all(|u| u.status == "IN_PROGRESS"));
    assert_eq!(
        updates[1].podcast["id"], "P1",
        "an update without the podcast keeps the one seen"
    );

    let sent = sent.lock().unwrap().clone();
    assert_eq!(sent[0]["url"], "wss://augloop.office.com/");
    assert_eq!(sent[0]["origin"], "https://teams.microsoft.com");
    let init = &sent[1];
    assert_eq!(init["protocolVersion"], 2);
    assert_eq!(init["clientMetadata"]["uiLanguage"], "fr-FR");
    assert_eq!(
        init["H_"]["T_"],
        "AugLoop_Session_Protocol_SessionInitMessage"
    );
    assert_eq!(sent[2]["annotationType"], GENERATION);
    assert_eq!(
        sent[2]["H_"]["T_"],
        "AugLoop_Session_Protocol_AnnotationActivationMessage"
    );
    assert_eq!(sent[3]["groupId"], "Seed");
    assert_eq!(sent[3]["ops"][0]["items"][0]["id"], "doc");
    assert_eq!(sent[4]["authToken"], MINTED_TOKEN);
    let signal = &sent[5];
    assert_eq!(signal["seq"], 1);
    assert_eq!(
        signal["ops"][0]["parentPath"][2],
        "teams_recap_podcast_generation_podcast-session"
    );
    let body = &signal["ops"][0]["items"][0]["body"];
    let id = body["generationId"].as_str().unwrap();
    assert_eq!(
        body,
        &generation_signal_multi(&[meeting(1), meeting(2)], style("Casual"), "en-US", id)
    );
    // The keepalive answered, AugLoop's message acked.
    assert_eq!(sent[6], json!({"keepalive": "~"}));
    assert_eq!(sent[7]["messageId"], "s7");
    assert_eq!(sent[7]["H_"]["T_"], "AugLoop_Session_Protocol_Response");
    // (Each of the client's messages has its own id.)
    let ids: std::collections::HashSet<&str> = sent[1..6]
        .iter()
        .filter_map(|m| m["messageId"].as_str())
        .collect();
    assert_eq!(ids.len(), 5);
}

#[tokio::test]
async fn a_single_meetings_recap_and_augloops_failures() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    // A failed workflow answers at once.
    augloop(
        &server,
        1,
        vec![result(
            json!({"H_": {"T_": GENERATION}, "workflowStatus": 3,
            "workflowStatusMessage": "NoValidMeetingInsightError"}),
        )],
    );
    let g = generate(&meeting(1), "en-US").await.unwrap();
    assert_eq!(g.status, "FAILED");
    assert!(no_insight(&g.message));

    // AugLoop's error before any result.
    augloop(
        &server,
        1,
        vec![Step::Send(
            json!({"H_": {"T_": "AugLoop_Session_Protocol_ErrorMessage"}}),
        )],
    );
    let e = generate(&meeting(1), "en-US").await.unwrap_err();
    assert_eq!(
        e.to_string(),
        "AugLoop: AugLoop_Session_Protocol_ErrorMessage"
    );

    // Closed with nothing said.
    augloop(&server, 1, vec![Step::Close]);
    let e = generate(&meeting(1), "en-US").await.unwrap_err();
    assert_eq!(e.to_string(), "No audio recap came back");

    // The session refused.
    server.websocket(|mut peer: WsPeer| {
        peer.recv_json();
        peer.send_json(&json!({"H_": {"T_": "AugLoop_Session_Protocol_ErrorMessage"}}));
        peer.close();
    });
    let e = generate(&meeting(1), "en-US").await.unwrap_err();
    assert_eq!(e.to_string(), "AugLoop refused the session");

    // Closed before the session.
    server.websocket(|mut peer: WsPeer| {
        peer.recv_json();
        peer.close();
    });
    assert!(generate(&meeting(1), "en-US").await.is_err());
}

#[tokio::test]
async fn deleting_audio_recaps_over_augloop() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let sent = augloop(
        &server,
        1,
        vec![
            result(json!({"H_": {"T_": "AugLoop_Other"}})),
            result(json!({"operationResults": [
                {"podcastId": "P1", "success": true},
                {"podcastId": "P2", "success": false},
                {"success": true}
            ]})),
        ],
    );
    let ids = vec!["P1".to_string(), "P2".to_string()];
    assert_eq!(delete(&ids, "en-US").await.unwrap(), ["P1"]);
    let sent = sent.lock().unwrap().clone();
    assert_eq!(
        sent[2]["annotationType"],
        "AugLoop_TeamsRecapPodcast_TeamsRecapPodcastDeleteAnnotation"
    );
    let signal = &sent[5]["ops"][0];
    assert_eq!(signal["parentPath"], json!(["session", "doc"]));
    assert_eq!(
        signal["items"][0]["body"]["podcastIds"],
        json!(["P1", "P2"])
    );
    assert_eq!(
        signal["items"][0]["body"]["H_"]["T_"],
        "AugLoop_TeamsRecapPodcast_TeamsRecapPodcastDeleteSignal"
    );

    // No answer before AugLoop closes.
    augloop(&server, 1, vec![Step::Close]);
    let e = delete(&ids, "en-US").await.unwrap_err();
    assert_eq!(e.to_string(), "AugLoop didn't answer the delete");
}
