// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Video clips' media-store requests against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};

const CLIP: &str = "https://us-api.asm.skype.com/v1/objects/0-wus-d12-abc/views/video";
const MPD: &str = r#"<MPD><SegmentTimeline><S d="1" r="1" /></SegmentTimeline>
<Representation height="480" id="video_480p" /><Representation height="0" id="none" /><Representation height="720" id="bad id" /></MPD>"#;

#[tokio::test]
async fn auto_is_teams_own_mp4() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", CLIP, |_| {
        Reply::bytes(200, "video/mp4", b"mp4".to_vec())
    });
    assert_eq!(playable(&client, CLIP, None, None).await.unwrap(), b"mp4");
    let sent = &server.requests_to(CLIP)[0];
    assert_eq!(sent.header("authorization"), Some("skype_token test-skype"));
    assert_eq!(sent.url, CLIP);
}

#[tokio::test]
async fn a_rendition_is_its_segments_joined() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", &format!("{CLIP}.mpd"), |_| Reply::text(200, MPD));
    let seg =
        "https://us-api.asm.skype.com/v1/objects/0-wus-d12-abc/views/video_480p/videoSegment/";
    server.on("GET", seg, |req| {
        let k = req.url.rsplit('/').next().unwrap().to_string();
        Reply::bytes(200, "video/mp4", format!("[{k}]").into_bytes())
    });
    let m = manifest(&client, CLIP).await.unwrap();
    assert_eq!(
        renditions(&m),
        [Rendition {
            id: "video_480p".into(),
            height: 480
        }]
    );
    // The manifest is read when not given: init segment 0, then two media
    // segments (one S repeated once).
    let got = playable(&client, CLIP, Some("video_480p"), None)
        .await
        .unwrap();
    assert_eq!(got, b"[0][1][2]");
    assert_eq!(server.requests_to(&format!("{CLIP}.mpd")).len(), 2);
    // A manifest given isn't read again.
    let got = playable(&client, CLIP, Some("video_480p"), Some(r#"<S d="1" />"#))
        .await
        .unwrap();
    assert_eq!(got, b"[0][1]");
    assert_eq!(server.requests_to(&format!("{CLIP}.mpd")).len(), 2);
    // A missing segment fails the clip.
    server.on("GET", &format!("{seg}1"), |_| Reply::status(404));
    assert!(
        playable(&client, CLIP, Some("video_480p"), Some(MPD))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn bad_clips_send_nothing() {
    let server = MockServer::start();
    let client = server.sign_in();
    assert!(
        manifest(&client, "https://example.com/v/video")
            .await
            .is_err()
    );
    assert!(
        playable(&client, "https://example.com/video", None, None)
            .await
            .is_err()
    );
    assert!(
        playable(&client, CLIP, Some("../x"), Some(MPD))
            .await
            .is_err()
    );
    let e = playable(&client, CLIP, Some("video_480p"), Some("<MPD/>"))
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("no segments"));
    let e = playable(
        &client,
        "https://us-api.asm.skype.com/v1/objects/x/views/thumbnail",
        Some("video_480p"),
        Some(MPD),
    )
    .await
    .unwrap_err();
    assert!(format!("{e:#}").contains("Not a clip address"));
    assert!(server.requests().is_empty());
    // A manifest that isn't text.
    server.on("GET", &format!("{CLIP}.mpd"), |_| {
        Reply::bytes(200, "application/octet-stream", vec![0xff, 0xfe])
    });
    let e = manifest(&client, CLIP).await.unwrap_err();
    assert!(format!("{e:#}").contains("Clip manifest"));
}

#[tokio::test]
async fn upload_creates_the_object_and_puts_its_parts() {
    let server = MockServer::start();
    let client = server.sign_in();
    let objects = "https://us-api.asm.skype.com/v1/objects/";
    server.json(
        "POST",
        objects,
        201,
        serde_json::json!({"id": "0-wus-d1-new"}),
    );
    server.on("PUT", objects, |_| Reply::status(201));
    let id = upload(
        &client,
        "19:c@thread.v2",
        b"orig".to_vec(),
        b"thumb".to_vec(),
    )
    .await
    .unwrap();
    assert_eq!(id, "0-wus-d1-new");
    let puts: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "PUT")
        .map(|r| (r.path(), r.text()))
        .collect();
    assert_eq!(
        puts,
        [
            (
                "/v1/objects/0-wus-d1-new/content/thumbnail".to_string(),
                "thumb".to_string()
            ),
            (
                "/v1/objects/0-wus-d1-new/content/original".to_string(),
                "orig".to_string()
            ),
            (
                "/v1/objects/0-wus-d1-new/content/transcript_info".to_string(),
                "transcript_info".to_string()
            ),
        ]
    );
}

#[tokio::test]
async fn music_only_from_the_library() {
    assert!(fetch_music("https://example.com/x.aac").await.is_err());
    assert!(fetch_music(&format!("{MUSIC_BASE}../x")).await.is_err());
    // A track is read up to its cap.
    let server = MockServer::start();
    let track = format!("{MUSIC_BASE}t.aac");
    server.on("GET", &track, |_| {
        Reply::bytes(200, "audio/aac", b"aac".to_vec())
    });
    assert_eq!(fetch_music(&track).await.unwrap(), b"aac");
    server.on("GET", &track, |_| {
        Reply::bytes(200, "audio/aac", vec![0; MUSIC_MAX_BYTES + 1])
    });
    assert!(fetch_music(&track).await.is_err());
}

#[test]
fn small_helpers() {
    assert_eq!(new_card_id().len(), 32);
    assert!(new_card_id().chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(secs(61_005), "61.005");
    // A zero-length part still cuts a frame; a level past 1 is clamped.
    let g = edit_graph(
        &[Segment {
            path: "/r.mp4".into(),
            start_ms: 2000,
            end_ms: 2000,
        }],
        Some(&Music {
            path: "/m.aac".into(),
            level: 3.0,
        }),
        640,
        360,
    );
    assert!(g.contains("trim=start=2.000:end=2.001"));
    assert!(g.contains("volume=1.00"));
    // An unterminated tag ends the manifest.
    assert_eq!(segment_count("<S d=\"1\""), 1);
    assert_eq!(renditions("<Representation id=\"v\" height=\"1\"").len(), 1);
}
