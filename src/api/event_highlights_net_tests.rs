// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Event highlights' requests against the local test server
//! (`crate::test_support`). The AugLoop generation (`generate`) goes over
//! a WebSocket the test server doesn't serve.

use super::*;
use crate::test_support::{MINTED_TOKEN, MockServer, Reply};

const MCPS: &str = "https://teams.microsoft.com/api/mcps";
const SP: &str = "https://contoso-my.sharepoint.com";

fn start() -> MockServer {
    let server = MockServer::start();
    server.mint_tokens();
    server.sign_in();
    server
}

fn bearer() -> String {
    format!("Bearer {MINTED_TOKEN}")
}

#[test]
fn the_region_is_used_only_when_it_is_a_name() {
    assert_eq!(base("eu"), format!("{MCPS}/eu"));
    assert_eq!(base(""), format!("{MCPS}/us"));
    assert_eq!(base("eu/../x"), format!("{MCPS}/us"));
}

#[test]
fn transcripts_and_lower_case_highlights_are_read_too() {
    let v = json!({"value": [{"resources": [
        {"type": "TranscriptV2", "location": "https://x/t1"},
        {"type": "highlights", "driveId": "d", "driveItemId": "L", "location": "https://x/l"},
        {"type": "Recording", "id": "rec-1", "driveItemId": "R", "metadata": {"location": "https://x/r"}},
        {"type": "Notes"}
    ]}]});
    // A meeting without a thread is anyone's.
    let (recs, lf, transcripts) = artifacts_with_transcripts(&v, "19:x");
    assert_eq!(transcripts, ["https://x/t1"]);
    assert_eq!(lf.unwrap().drive_id, "d");
    assert_eq!(recs[0].id, "rec-1");
    assert_eq!(recs[0].location, "https://x/r");
    assert_eq!(site_url("https://x.sharepoint.com/sites/a/b"), "");
    assert_eq!(
        site_url("https://x-my.sharepoint.com/personal/u_x"),
        "https://x-my.sharepoint.com/personal/u_x"
    );
}

#[tokio::test]
async fn a_meeting_file_is_downloaded_into_the_folder() {
    let server = start();
    server.on(
        "GET",
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/R/content"),
        |_| Reply::bytes(200, "video/mp4", b"VIDEO".to_vec()),
    );
    server.on(
        "GET",
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/T"),
        |req| {
            assert_eq!(req.query("format").as_deref(), Some("docx"));
            Reply::bytes(200, "application/octet-stream", b"DOCX".to_vec())
        },
    );
    let dir = std::env::temp_dir().join(format!("ost-eh-test-{}", uuid::Uuid::new_v4()));
    let p = download(
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/R?x=1"),
        false,
        "a/b:rec?.mp4",
        &dir,
    )
    .await
    .unwrap();
    assert_eq!(p, dir.join("abrec.mp4"));
    assert_eq!(std::fs::read(&p).unwrap(), b"VIDEO");
    // The same name again: a new file beside it, the first one kept.
    std::fs::write(&p, b"MINE").unwrap();
    let again = download(
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/R"),
        false,
        "abrec.mp4",
        &dir,
    )
    .await
    .unwrap();
    assert_eq!(again, dir.join("abrec (1).mp4"));
    assert_eq!(std::fs::read(&p).unwrap(), b"MINE");
    // Names with nothing usable left are refused before anything is asked.
    let asked = server.requests_to(SP).len();
    for bad in ["", ".", "..", " / ", "\u{0}", "\n\t", "<>|"] {
        let e = download(
            &format!("{SP}/personal/u/_api/v2.0/drives/d/items/R"),
            false,
            bad,
            &dir,
        )
        .await
        .unwrap_err();
        assert!(e.to_string().contains("Not a file name"), "{bad:?}: {e}");
    }
    assert_eq!(server.requests_to(SP).len(), asked);
    // Control characters go from a name that has more.
    assert_eq!(download_name("a\u{0}b\nc.mp4").as_deref(), Some("abc.mp4"));
    // An address that already ends in /content is used as it is.
    download(
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/R/content"),
        false,
        "again.mp4",
        &dir,
    )
    .await
    .unwrap();
    let p = download(
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/T"),
        true,
        "t.docx",
        &dir,
    )
    .await
    .unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"DOCX");
    let sent = server.requests_to(SP);
    assert_eq!(sent.len(), 4);
    assert!(
        sent.iter()
            .all(|r| r.header("authorization") == Some(bearer().as_str()))
    );
    assert!(sent[0].query("x").is_none());
    server.on("GET", SP, |_| Reply::status(403));
    let e = download(&format!("{SP}/x"), false, "n", &dir)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("403"), "{e}");
    assert!(
        download("https://evil.example/x", false, "n", &dir)
            .await
            .is_err()
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn v3_artifacts_ask_with_oid_at_tenant_then_a_bare_oid() {
    let server = start();
    server.on("GET", &format!("{MCPS}/us/contents"), |req| {
        if req.query("organizerId").as_deref() == Some("o1@t1") {
            return Reply::json(400, json!({"ErrorMessage": "CrossTenantRequest", "SubError": {"x": 1}}));
        }
        Reply::json(
            200,
            json!({"resources": [{"type": "Highlights", "driveId": "d", "driveItemId": "L", "location": "https://x/l"}]}),
        )
    });
    let v = artifacts_v3("", "19:meeting_a@thread.v2", "uid 1", "o1", "t1")
        .await
        .unwrap();
    let (_, lf) = artifacts_from(&v, "19:meeting_a@thread.v2");
    assert_eq!(lf.unwrap().item_id, "L");
    let sent = server.requests_to(&format!("{MCPS}/us/contents"));
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].query("organizerId").as_deref(), Some("o1@t1"));
    assert_eq!(sent[1].query("organizerId").as_deref(), Some("o1"));
    assert_eq!(sent[0].query("iCalUid").as_deref(), Some("uid 1"));
    assert_eq!(
        sent[0].query("threadId").as_deref(),
        Some("19:meeting_a@thread.v2")
    );
    assert_eq!(sent[0].header("authorization"), Some(bearer().as_str()));
    assert!(sent[0].header("x-ms-correlation-id").is_some());

    // Neither answering: the last refusal; no organizer or uid: not asked.
    server.on("GET", &format!("{MCPS}/us/contents"), |_| {
        Reply::status(500)
    });
    let e = artifacts_v3("us", "19:t", "", "", "").await.unwrap_err();
    assert_eq!(
        e.to_string(),
        "The meeting content service answered 500 Internal Server Error"
    );
    let last = server
        .requests_to(&format!("{MCPS}/us/contents"))
        .pop()
        .unwrap();
    assert!(last.query("iCalUid").is_none());
    assert!(last.query("organizerId").is_none());
}

#[tokio::test]
async fn artifacts_read_the_day_around_the_meeting() {
    let server = start();
    let url = format!("{MCPS}/eu/user/meetings/contents");
    server.json("GET", &url, 200, json!({"value": [{"resources": []}]}));
    let start_ms = 1_765_000_000_000;
    let v = artifacts("eu", start_ms).await.unwrap();
    assert_eq!(v["value"].as_array().unwrap().len(), 1);
    let r = &server.requests_to(&url)[0];
    assert_eq!(r.query("top").as_deref(), Some("20"));
    assert_eq!(
        r.query("startDateTime"),
        crate::clock::ms_iso(start_ms - 12 * 3_600_000)
    );
    assert_eq!(
        r.query("endDateTime"),
        crate::clock::ms_iso(start_ms + 12 * 3_600_000)
    );
    assert_eq!(
        r.query("includeTypes").as_deref(),
        Some("Recording,TranscriptV2,Highlights,Notes")
    );
    server.on("GET", &url, |_| Reply::text(200, "not json"));
    assert_eq!(artifacts("eu", start_ms).await.unwrap(), Value::Null);
    server.on("GET", &url, |_| Reply::status(401));
    assert!(artifacts("eu", start_ms).await.is_err());
}

#[tokio::test]
async fn create_highlights_takes_made_or_already_there() {
    let server = start();
    let url = format!("{MCPS}/us/spe/highlights");
    server.on("POST", &url, |_| Reply::status(201));
    assert_eq!(create("us", "19:t", "o@t", "Title").await.unwrap(), 201);
    assert_eq!(
        server.requests_to(&url)[0].json(),
        json!({"threadId": "19:t", "organizer": "o@t", "meetingTitle": "Title", "externalEntityKey": ""})
    );
    server.on("POST", &url, |_| Reply::status(409));
    assert_eq!(create("us", "19:t", "o@t", "Title").await.unwrap(), 409);
    server.on("POST", &url, |_| Reply::status(200));
    assert_eq!(create("us", "19:t", "o@t", "Title").await.unwrap(), 200);
    server.on("POST", &url, |_| Reply::status(403));
    let e = create("us", "19:t", "o@t", "Title").await.unwrap_err();
    assert_eq!(e.to_string(), "createHighlights answered 403 Forbidden");
}

#[test]
fn a_signal_without_a_language_or_site() {
    let s = signal("e", "19:t", "", ("d", "r"), ("d", "l", ""));
    assert!(s["eventContext"].get("eventLanguage").is_none());
    assert!(s["loopFile"].get("siteUrl").is_none());
    assert_eq!(s["recording"], json!({"driveId": "d", "itemId": "r"}));
}

#[tokio::test]
async fn a_videos_length_comes_from_its_item() {
    let server = start();
    server.json(
        "GET",
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/R"),
        200,
        json!({"video": {"duration": 766144.0}}),
    );
    let d = video_duration(
        &format!("{SP}/personal/u/_api/v2.0/drives/d/items/R/content?a=1"),
        "",
        "",
    )
    .await
    .unwrap();
    assert_eq!(d, Some(766144.0));
    let r = server.requests_to(SP).pop().unwrap();
    assert_eq!(r.path(), "/personal/u/_api/v2.0/drives/d/items/R");
    assert_eq!(r.query("select").as_deref(), Some("video"));
    // A plain address goes by the drive and item ids.
    server.json(
        "GET",
        &format!("{SP}/_api/v2.0/drives/b!d/items/I"),
        200,
        json!({}),
    );
    let d = video_duration(&format!("{SP}/personal/u/Documents/rec.mp4"), "b!d", "I")
        .await
        .unwrap();
    assert_eq!(d, None);
    assert!(
        video_duration(&format!("{SP}/personal/u/Documents/rec.mp4"), "b/d", "I")
            .await
            .is_err()
    );
    assert!(
        video_duration("https://evil.example/x", "d", "i")
            .await
            .is_err()
    );
    server.on("GET", SP, |_| Reply::status(404));
    let e = video_duration(&format!("{SP}/_api/x"), "", "")
        .await
        .unwrap_err();
    assert!(e.to_string().contains("404"), "{e}");
}

#[tokio::test]
async fn a_picked_file_is_resolved_through_graph_shares() {
    let server = MockServer::start();
    let client = server.sign_in();
    let web = format!("{SP}/personal/u/Documents/rec.mp4");
    let share = crate::api::drive::share_id(&web);
    let url = format!("https://graph.microsoft.com/v1.0/shares/{share}/driveItem");
    server.json(
        "GET",
        &url,
        200,
        json!({"id": "I", "parentReference": {"driveId": "b!d"}}),
    );
    let got = resolve_file(&client, &format!("{web}?web=1"))
        .await
        .unwrap();
    assert_eq!(got, ("b!d".to_string(), "I".to_string()));
    let r = &server.requests_to(&url)[0];
    assert_eq!(r.query("$select").as_deref(), Some("id,parentReference"));
    assert_eq!(r.header("authorization"), Some("Bearer test-graph"));
    server.json("GET", &url, 200, json!({"id": "I"}));
    let e = resolve_file(&client, &web).await.unwrap_err();
    assert_eq!(e.to_string(), "The file wasn't found");
    server.on("GET", &url, |_| Reply::status(404));
    assert!(resolve_file(&client, &web).await.is_err());
}
