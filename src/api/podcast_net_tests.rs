//! Audio recaps' requests that reach the local test server
//! ([`crate::test_support::MockServer`]): AugLoop's token. AugLoop itself
//! is a WebSocket the test server doesn't stand in for, so these tests
//! stop where its token is refused.

use super::*;
use crate::test_support::{MockServer, Reply, TENANT, signed_in_config};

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
