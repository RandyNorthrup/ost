// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A recap resolved from its day's contents. A recording's: its own thread
//! and file kept, the service's file address taken, its transcript not
//! made its recap. One without a recording: the meeting's own thread and
//! the transcript's file, if there is one.

use super::*;
use crate::test_support::MockServer;
use serde_json::json;

const MCPS: &str = "https://teams.microsoft.com/api/mcps";

#[tokio::test]
async fn a_recordings_recap_keeps_its_file_and_gets_the_services_address() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.mint_tokens();
    let contents = format!("{MCPS}/us/user/meetings/contents");
    server.json(
        "GET",
        &contents,
        200,
        json!({ "value": [
            { "threadInfo": { "iCalUid": "ICAL2" },
              "resources": [
                { "type": "Recording", "fileUrl": "https://contoso-my.sharepoint.com/rec.mp4", "driveItemId": "REC2" },
                { "type": "TranscriptV2", "driveId": "b!D", "driveItemId": "TR9" }
              ] }
        ] }),
    );
    let mut r = RecapRef {
        ical_uid: "ical2".into(),
        thread_id: "19:kept@thread.v2".into(),
        drive_id: "b!D".into(),
        item_id: "REC2".into(),
        recap_id: "already".into(),
        ..Default::default()
    };
    let (_, found) = resolve_contents("", &mut r).await.unwrap();
    assert!(found.is_some());
    // No thread from the service: the recap's own stays; nobody named as
    // organizer: none set.
    assert_eq!(r.thread_id, "19:kept@thread.v2");
    assert!(r.organizer_id.is_empty());
    // The recording's address, from its resource.
    assert_eq!(r.file_url, "https://contoso-my.sharepoint.com/rec.mp4");
    // A recording's recap isn't the transcript's file, and its id stays.
    assert_eq!(r.item_id, "REC2");
    assert_ne!(r.recap_type, "ODSPTranscript");
    assert_eq!(r.recap_id, "already");

    // An address the recap has already: kept.
    let mut kept = RecapRef {
        ical_uid: "ical2".into(),
        item_id: "REC2".into(),
        file_url: "https://kept.example/rec.mp4".into(),
        ..Default::default()
    };
    resolve_contents("", &mut kept).await.unwrap();
    assert_eq!(kept.file_url, "https://kept.example/rec.mp4");
}

#[tokio::test]
async fn a_recap_without_a_recording_gets_the_meetings_thread_and_transcript() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.mint_tokens();
    let thread = "19:meeting_1@thread.v2";
    let meeting = |resources: serde_json::Value| json!({ "value": [{ "threadInfo": { "iCalUid": "ICAL3", "threadId": thread }, "resources": resources }] });
    let contents = format!("{MCPS}/us/user/meetings/contents");
    // Opened from a chat beside the meeting, its id known already.
    let card = RecapRef {
        ical_uid: "ical3".into(),
        thread_id: "19:beside@thread.v2".into(),
        recap_id: "already".into(),
        ..Default::default()
    };
    server.json(
        "GET",
        &contents,
        200,
        meeting(json!([{ "type": "TranscriptV2", "driveId": "b!D", "driveItemId": "TR9" }])),
    );
    let mut r = card.clone();
    resolve("", &mut r).await.unwrap();
    assert_eq!(
        r,
        RecapRef {
            thread_id: thread.into(),
            drive_id: "b!D".into(),
            item_id: "TR9".into(),
            recap_type: "ODSPTranscript".into(),
            ..card.clone()
        }
    );
    // Neither a recording nor a transcript: no file, and no id made of one.
    server.json("GET", &contents, 200, meeting(json!([])));
    let mut r = RecapRef {
        recap_id: String::new(),
        ..card.clone()
    };
    resolve("", &mut r).await.unwrap();
    assert_eq!(
        r,
        RecapRef {
            thread_id: thread.into(),
            recap_id: String::new(),
            ..card
        }
    );
}
