// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Meeting Recaps app's requests against the local test server
//! ([`crate::test_support::MockServer`]): the meeting artifacts service,
//! the catch-up recommendations, the recording's OneDrive and SharePoint
//! facts, and Custom summary's templates.

use super::*;
use crate::test_support::{MINTED_TOKEN, MockServer, Reply, Request, TENANT, signed_in_config};

const MCPS: &str = "https://teams.microsoft.com/api/mcps";
const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const SITE: &str = "https://contoso-my.sharepoint.com";

/// A signed-in server that mints the services' tokens.
fn signed_in() -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    (server, client)
}

fn bearer() -> String {
    format!("Bearer {MINTED_TOKEN}")
}

/// What a token request asked Azure AD for (its form's `scope`).
fn scopes_asked(server: &MockServer) -> Vec<String> {
    server
        .requests_to("https://login.microsoftonline.com/")
        .iter()
        .filter_map(|r| {
            url::form_urlencoded::parse(&r.body)
                .find(|(k, _)| k == "scope")
                .map(|(_, v)| v.into_owned())
        })
        .collect()
}

/// [`signed_in_config`] for an account of its own: no token another test
/// minted is kept for it, so a refused mint ends a request before it
/// reaches a service the test server doesn't stand in for (a WebSocket).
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

/// A day's thread with a recording, a transcript and a notes file.
fn thread(ical: &str, event: &str) -> Value {
    json!({
        "threadInfo": { "threadId": format!("19:meeting_{ical}@thread.v2"), "iCalUid": ical, "eventId": event,
            "subject": format!("Meeting {ical}"), "organizer": { "id": "org-oid@tid", "emailAddress": { "name": "OST Test 1" } },
            "start": { "dateTime": "2026-11-20T16:00:00.0000000" }, "end": { "dateTime": "2026-11-20T16:30:00.0000000" } },
        "resources": [
            { "type": "Recording", "location": "https://contoso-my.sharepoint.com/rec.mp4", "hasPermission": true,
              "metadata": { "driveId": "b!D", "driveItemId": "REC1" } },
            { "type": "TranscriptV2", "location": "https://contoso-my.sharepoint.com/_api/v2.1/drives/b!D/items/REC1/media/transcripts/T1/content",
              "metadata": { "driveId": "b!D", "driveItemId": "TR1", "startTime": "", "endTime": "" } },
            { "type": "Notes", "id": "N1", "location": "https://contoso-my.sharepoint.com/notes.loop" }
        ]
    })
}

#[tokio::test]
async fn audio_recaps_and_days_come_from_the_regional_service() {
    let (server, _client) = signed_in();
    server.json(
        "GET",
        &format!("{MCPS}/emea/podcasts?top=10"),
        200,
        json!({ "items": [{ "id": "P1" }], "skipToken": "next" }),
    );
    let got = podcasts("emea").await.unwrap();
    assert_eq!(
        got,
        json!({ "items": [{ "id": "P1" }], "skipToken": "next" })
    );
    let r = &server.requests_to(MCPS)[0];
    assert_eq!(r.header("authorization"), Some(bearer().as_str()));
    assert!(uuid::Uuid::parse_str(r.header("x-ms-correlation-id").unwrap()).is_ok());
    assert!(scopes_asked(&server).iter().all(|s| s.starts_with(&format!(
        "{}/.default",
        super::super::meeting_notes::RESOURCE
    ))));

    // A region that isn't one goes to the US service; no items is none.
    server.json("GET", &format!("{MCPS}/us/podcasts"), 200, json!({}));
    assert_eq!(
        podcasts("../x").await.unwrap(),
        json!({ "items": [], "skipToken": null })
    );
    assert_eq!(server.requests_to(&format!("{MCPS}/us/")).len(), 1);

    let a = crate::clock::parse_instant("2026-11-18T08:00:00Z").unwrap();
    let b = crate::clock::parse_instant("2026-11-19T07:59:59.999Z").unwrap();
    server.json(
        "GET",
        &format!("{MCPS}/emea/user/meetings/contents"),
        200,
        json!({ "value": [thread("ical1", "E1")] }),
    );
    let v = day_contents("emea", a, b).await.unwrap();
    assert_eq!(v["value"][0]["threadInfo"]["iCalUid"], "ical1");
    let r = server
        .requests_to(&format!("{MCPS}/emea/user/meetings/contents"))
        .remove(0);
    assert_eq!(
        r.query("startDateTime").as_deref(),
        Some("2026-11-18T08:00:00.000Z")
    );
    assert_eq!(
        r.query("endDateTime").as_deref(),
        Some("2026-11-19T07:59:59.999Z")
    );
    assert_eq!(
        r.query("includeTypes").as_deref(),
        Some("Recording,TranscriptV2,MeetingChat,MeetingStage,Notes")
    );

    server.on("GET", &format!("{MCPS}/emea/podcasts"), |_| {
        Reply::status(503)
    });
    let e = podcasts("emea").await.unwrap_err();
    assert!(e.to_string().contains("answered 503"), "{e}");
}

#[tokio::test]
async fn the_consume_check_tells_a_missing_recap_from_a_failure() {
    let (server, _client) = signed_in();
    let query =
        "podcasts/consume?threadId=19:x&transcriptIds=T1&language=en-US&style=formal&iCalUid=ICAL";
    server.sequence(
        "GET",
        &format!("{MCPS}/us/podcasts/consume"),
        vec![
            Reply::status(404),
            Reply::json(200, json!({ "podcastId": "P1" })),
            Reply::status(500),
        ],
    );
    assert_eq!(podcast_consume("", query).await.unwrap(), None);
    assert_eq!(
        podcast_consume("", query).await.unwrap(),
        Some(json!({ "podcastId": "P1" }))
    );
    let e = podcast_consume("", query).await.unwrap_err();
    assert!(e.to_string().contains("answered 500"));
    let sent = server.requests_to(&format!("{MCPS}/us/podcasts/consume"));
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].query("transcriptIds").as_deref(), Some("T1"));
    assert_eq!(sent[0].header("authorization"), Some(bearer().as_str()));
}

#[tokio::test]
async fn home_asks_each_day_and_its_catch_up_and_merges_them() {
    let (server, _client) = signed_in();
    server.json(
        "GET",
        &format!("{MCPS}/us/user/meetings/contents"),
        200,
        json!({ "value": [thread("ical1", "E1"), { "threadInfo": { "iCalUid": "ical-unlisted", "eventId": "" }, "resources": [] }] }),
    );
    let catch_up_url = "https://substrate.office.com/search/api/v1/recommendations?setflight=AiTasksV2,AiNotesV2,AllowResultsWithoutMeeting,PeopleMentionsV2";
    server.json(
        "POST",
        catch_up_url,
        200,
        json!({ "EntitySets": [{ "ResultSets": [{ "Results": [{ "Source": {
            "MeetingId": "E2", "MeetingSubject": "Catch-up only", "MeetingStartTime": "2026-11-20T18:00:00Z",
            "MeetingRecording": { "ICalUid": "ical2", "TeamsThreadId": "19:meeting_2@thread.v2" },
            "PointsOfInterest": { "ActionItems": [{ "Headline": "Send notes" }], "MentionEvents": [] },
            "RecommendationsReasonList": [{ "Type": "MissedMeeting" }]
        } }] }] }] }),
    );
    let today = crate::clock::local_now().date();
    let got = meetings("", 0, 2).await.unwrap();
    assert_eq!(got["next"], 2);
    let days = got["days"].as_array().unwrap();
    let want: Vec<String> = local_days(today, 0, 2)
        .iter()
        .map(|(d, _, _)| crate::clock::format(*d, "%Y-%m-%d"))
        .collect();
    assert_eq!(
        days.iter()
            .map(|d| d["day"].as_str().unwrap().to_string())
            .collect::<Vec<_>>(),
        want
    );
    // Each day: the artifacts' listed meeting, then the catch-up's own.
    let rows = days[0]["meetings"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["eventId"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["E1", "E2"]
    );
    assert_eq!(rows[0]["organizerId"], "org-oid");
    assert_eq!(rows[0]["access"], "Good");
    assert_eq!(rows[1]["actionItemCount"], 1);
    assert_eq!(rows[1]["reasons"], json!(["MISSED_MEETING"]));

    let gets = server.requests_to(&format!("{MCPS}/us/user/meetings/contents"));
    let posts = server.requests_to(catch_up_url);
    assert_eq!((gets.len(), posts.len()), (2, 2));
    let mut starts: Vec<String> = gets
        .iter()
        .map(|r| r.query("startDateTime").unwrap())
        .collect();
    starts.sort();
    let mut want: Vec<String> = local_days(today, 0, 2)
        .iter()
        .map(|(_, a, _)| crate::clock::iso_ms(*a))
        .collect();
    want.sort();
    assert_eq!(starts, want);
    let mut asked: Vec<String> = posts
        .iter()
        .map(|r| {
            let b = r.json();
            assert_eq!(b["Scenario"]["Name"], "MeetingCatchUp");
            b["EntityRequests"][0]["QueryParameters"][0]["StartDateTime"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    asked.sort();
    assert_eq!(asked, want);
    assert_eq!(posts[0].header("authorization"), Some(bearer().as_str()));
    assert_eq!(
        posts[0].header("client-request-id"),
        posts[0].header("x-ms-correlation-id")
    );

    // A failed catch-up leaves the day's artifacts; a day with nothing
    // listed isn't shown.
    server.on("POST", catch_up_url, |_| Reply::status(500));
    let got = meetings("", 0, 1).await.unwrap();
    assert_eq!(got["days"][0]["meetings"].as_array().unwrap().len(), 1);
    server.json(
        "GET",
        &format!("{MCPS}/us/user/meetings/contents"),
        200,
        json!({ "value": [] }),
    );
    assert_eq!(
        meetings("", 3, 1).await.unwrap(),
        json!({ "days": [], "next": 4 })
    );
    let e = catch_up_range("a", "b").await.unwrap_err();
    assert!(e.to_string().contains("answered 500"));
}

#[tokio::test]
async fn a_recap_is_resolved_from_its_days_contents() {
    let (server, _client) = signed_in();
    let contents = format!("{MCPS}/us/user/meetings/contents");
    server.json(
        "GET",
        &contents,
        200,
        json!({ "value": [
            { "threadInfo": { "iCalUid": "other" }, "resources": [] },
            { "threadInfo": { "iCalUid": "ICAL1", "threadId": "19:meeting_1@thread.v2", "organizer": { "id": "org@tid", "emailAddress": { "name": "Org" } } },
              "resources": [
                { "type": "TranscriptV2", "location": "https://contoso-my.sharepoint.com/_api/v2.1/drives/b!D/items/TR0/media/transcripts/T0/content", "metadata": { "driveId": "b!D", "driveItemId": "TR0" } },
                { "type": "TranscriptV2", "location": "https://contoso-my.sharepoint.com/_api/v2.1/drives/b!D/items/TR1/media/transcripts/T1/content", "driveId": "b!D", "driveItemId": "TR1" }
              ] }
        ] }),
    );
    let start_ms = 1_763_654_400_000; // 2025-11-20T16:00:00Z
    let mut r = RecapRef {
        ical_uid: "ical1".into(),
        start_ms,
        end_ms: start_ms + 1_800_000,
        ..Default::default()
    };
    let (v, found) = resolve_contents("", &mut r).await.unwrap();
    assert_eq!(v["value"].as_array().unwrap().len(), 2);
    let found = found.unwrap();
    assert_eq!(found.organizer_name, "Org");
    assert_eq!(found.transcripts.len(), 2);
    // A transcript-only meeting: its recap is the last transcript's file.
    assert_eq!(r.thread_id, "19:meeting_1@thread.v2");
    assert_eq!(r.organizer_id, "org");
    assert_eq!((r.drive_id.as_str(), r.item_id.as_str()), ("b!D", "TR1"));
    assert_eq!(r.recap_type, "ODSPTranscript");
    assert_eq!(r.recap_id, canonical_recap_id("b!D", "TR1"));
    assert!(!has_recording(&r));
    // The day before the start to the day after the end.
    let q = &server.requests_to(&contents)[0];
    assert_eq!(
        q.query("startDateTime").as_deref(),
        Some("2025-11-19T16:00:00.000Z")
    );
    assert_eq!(
        q.query("endDateTime").as_deref(),
        Some("2025-11-21T16:30:00.000Z")
    );

    // A recording's recap keeps its file and gets its id from it.
    let mut r = RecapRef {
        ical_uid: "nothing-like-it".into(),
        thread_id: "19:kept".into(),
        drive_id: "b!D".into(),
        item_id: "REC".into(),
        ..Default::default()
    };
    let got = resolve("", &mut r).await.unwrap();
    assert_eq!(got["value"].as_array().unwrap().len(), 2);
    assert_eq!(r.thread_id, "19:kept");
    assert_eq!(r.recap_id, canonical_recap_id("b!D", "REC"));
    assert!(has_recording(&r));

    server.on("GET", &contents, |_| Reply::status(502));
    assert!(resolve("", &mut r).await.is_err());
}

#[tokio::test]
async fn give_access_names_people_in_the_tenant() {
    let (server, _client) = signed_in();
    server.sequence(
        "POST",
        &format!("{MCPS}/us/recapSharing"),
        vec![
            Reply::json(
                200,
                json!({ "recapSharingValidList": ["a@tid", "b@tid", 7] }),
            ),
            Reply::status(403),
        ],
    );
    let r = RecapRef {
        thread_id: "19:meeting_1@thread.v2".into(),
        ical_uid: "ICAL".into(),
        organizer_id: "org".into(),
        tenant_id: "tid".into(),
        drive_id: "b!D".into(),
        item_id: "REC".into(),
        ..Default::default()
    };
    let given = share_access("", &r, &["a".into(), "b".into()])
        .await
        .unwrap();
    assert_eq!(given, ["a", "b"]);
    let sent = server.requests_to(&format!("{MCPS}/us/recapSharing"));
    assert_eq!(
        sent[0].json(),
        json!({ "threadId": "19:meeting_1@thread.v2", "iCalUid": "ICAL", "messageId": "", "organizerId": "org@tid",
                "driveId": "b!D", "driveItemId": "REC", "recapSharingToList": ["a@tid", "b@tid"] })
    );
    assert_eq!(sent[0].header("authorization"), Some(bearer().as_str()));
    let e = share_access("", &r, &[]).await.unwrap_err();
    assert!(e.to_string().contains("403"));
}

#[tokio::test]
async fn the_player_is_onedrives_preview() {
    let (server, client) = signed_in();
    server.sequence(
        "POST",
        &format!("{GRAPH}/drives/b!D/items/REC/preview"),
        vec![
            Reply::json(
                200,
                json!({ "getUrl": "https://contoso-my.sharepoint.com/embed?x=1" }),
            ),
            Reply::json(200, json!({ "getUrl": "http://insecure/embed" })),
            Reply::json(200, json!({})),
        ],
    );
    assert_eq!(
        player_url(&client, "b!D", "REC").await.unwrap(),
        "https://contoso-my.sharepoint.com/embed?x=1"
    );
    assert!(player_url(&client, "b!D", "REC").await.is_err());
    assert!(player_url(&client, "b!D", "REC").await.is_err());
    assert!(player_url(&client, "b!D", "../x").await.is_err());
    assert!(player_url(&client, "", "REC").await.is_err());
    let sent = server.requests_to(GRAPH);
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].json(), json!({}));
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-graph"));
}

#[tokio::test]
async fn the_transcript_is_read_from_the_recordings_site() {
    let (server, client) = signed_in();
    server.json(
        "GET",
        &format!("{GRAPH}/drives/b!D/items/REC?"),
        200,
        json!({ "id": "REC", "webUrl": format!("{SITE}/personal/o/Documents/Recordings/a.mp4") }),
    );
    let media = format!("{SITE}/_api/v2.1/drives/b!D/items/REC/media/transcripts");
    server.json("GET", &media, 200, json!({ "value": [{ "id": "T-1" }] }));
    server.json(
        "GET",
        &format!("{media}/T-1/streamContent"),
        200,
        json!({ "entries": [
            { "speakerDisplayName": "OST Test 1", "text": "Hello", "startOffset": "00:00:01.5" },
            { "text": "No speaker" }
        ] }),
    );
    let got = transcript(&client, "b!D", "REC").await.unwrap();
    assert_eq!(
        got,
        [
            json!({ "speaker": "OST Test 1", "text": "Hello", "start": "00:00:01.5" }),
            json!({ "speaker": "", "text": "No speaker", "start": "" })
        ]
    );
    let item = &server.requests_to(GRAPH)[0];
    assert_eq!(item.query("$select").as_deref(), Some("id,webUrl"));
    let content = &server.requests_to(&format!("{media}/T-1/"))[0];
    assert_eq!(content.query("format").as_deref(), Some("json"));
    assert_eq!(content.header("authorization"), Some(bearer().as_str()));

    // None: "No transcript available".
    server.json("GET", &media, 200, json!({ "value": [] }));
    assert!(transcript(&client, "b!D", "REC").await.unwrap().is_empty());
    // A file that isn't on SharePoint has no site to ask.
    server.json(
        "GET",
        &format!("{GRAPH}/drives/b!D/items/REC?"),
        200,
        json!({ "webUrl": "https://example.com/a.mp4" }),
    );
    let e = transcript(&client, "b!D", "REC").await.unwrap_err();
    assert!(e.to_string().contains("The recording's site"));
    assert!(transcript(&client, "b!D", "a b").await.is_err());
}

#[tokio::test]
async fn file_facts_say_who_may_change_the_recording() {
    let (server, client) = signed_in();
    let web = format!("{SITE}/personal/o/Documents/Recordings/a%20b.mp4");
    server.json(
        "GET",
        &format!("{GRAPH}/drives/b!D/items/REC?"),
        200,
        json!({ "id": "REC", "name": "a b.mp4", "webUrl": web, "sharepointIds": { "siteUrl": format!("{SITE}/personal/o") } }),
    );
    let v21 = format!("{SITE}/_api/v2.1/drives/b!D/items/REC?");
    server.json(
        "GET",
        &v21,
        200,
        json!({ "expiration": { "expirationDateTime": "2027-01-20T00:00:00Z" }, "permissions": [{ "roles": ["read"] }] }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?"),
        200,
        json!({ "webUrl": format!("{SITE}/personal/o/Documents") }),
    );
    let got = file_info(&client, "b!D", "REC").await.unwrap();
    assert_eq!(
        got,
        json!({ "webUrl": web, "site": format!("{SITE}/personal/o"), "path": "/personal/o/Documents/Recordings/a b.mp4",
                "name": "a b.mp4", "expiration": "2027-01-20T00:00:00Z", "canEdit": true })
    );
    let r = &server.requests_to(&v21)[0];
    assert_eq!(r.query("$expand").as_deref(), Some("permissions"));
    assert_eq!(r.header("authorization"), Some(bearer().as_str()));

    // Someone else's recording you may only read.
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?"),
        200,
        json!({ "webUrl": format!("{SITE}/personal/someone-else") }),
    );
    assert_eq!(
        file_info(&client, "b!D", "REC").await.unwrap()["canEdit"],
        false
    );
    // A writer may, without asking whose OneDrive it is.
    server.json(
        "GET",
        &v21,
        200,
        json!({ "permissions": [{ "roles": ["write"] }] }),
    );
    let before = server.requests_to(&format!("{GRAPH}/me/drive?")).len();
    let got = file_info(&client, "b!D", "REC").await.unwrap();
    assert_eq!(
        (got["canEdit"].as_bool(), got["expiration"].as_str()),
        (Some(true), Some(""))
    );
    assert_eq!(
        server.requests_to(&format!("{GRAPH}/me/drive?")).len(),
        before
    );
    assert!(file_info(&client, "", "REC").await.is_err());
}

#[tokio::test]
async fn a_recording_is_yours_to_change_only_when_onedrive_says_so() {
    let (server, client) = signed_in();
    // Not on SharePoint: nobody there to ask for its rights or expiration,
    // and no token goes there.
    let web = "https://example.com/personal/o/a.mp4";
    server.json(
        "GET",
        &format!("{GRAPH}/drives/b!D/items/REC?"),
        200,
        json!({ "id": "REC", "name": "a.mp4", "webUrl": web }),
    );
    server.sequence(
        "GET",
        &format!("{GRAPH}/me/drive?"),
        vec![
            Reply::status(403),
            Reply::text(200, "<html>"),
            Reply::json(200, json!({})),
            Reply::json(200, json!({ "webUrl": "" })),
            Reply::json(200, json!({ "webUrl": "https://example.com/personal/o" })),
        ],
    );
    for yours in [false, false, false, false, true] {
        let got = file_info(&client, "b!D", "REC").await.unwrap();
        assert_eq!(got["canEdit"], yours);
        assert_eq!((&got["expiration"], &got["site"]), (&json!(""), &json!("")));
    }
    assert_eq!(server.requests_to(&format!("{GRAPH}/me/drive?")).len(), 5);
    assert!(scopes_asked(&server).is_empty());
    assert!(server.requests_to("https://example.com/").is_empty());
}

#[tokio::test]
async fn an_address_that_names_no_file_asks_nothing() {
    let (server, client) = signed_in();
    for (drive, item) in [
        ("", "REC"),
        ("b!D", ""),
        ("b!D/items/X", "REC"),
        ("b!D", "REC/content?a"),
    ] {
        for e in [
            player_url(&client, drive, item).await.unwrap_err(),
            transcript(&client, drive, item).await.unwrap_err(),
            file_info(&client, drive, item).await.unwrap_err(),
        ] {
            assert_eq!(e.to_string(), "Not a recording", "{drive:?} {item:?}");
        }
    }
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn a_renamed_template_keeps_its_text() {
    let (server, client) = signed_in();
    server.json(
        "PATCH",
        &format!("{GRAPH}/me/drive/items/01T"),
        200,
        json!({}),
    );
    update_template(&client, "01T", Some("Renamed"), None)
        .await
        .unwrap();
    let sent = server.requests();
    assert_eq!(sent.len(), 1, "no text sent");
    assert_eq!(sent[0].method, "PATCH");
    assert_eq!(sent[0].json(), json!({ "name": "Renamed" }));
}

#[tokio::test]
async fn manage_sets_and_removes_the_expiration() {
    let (server, _client) = signed_in();
    let set = format!(
        "{SITE}/personal/o/_api/web/GetFileByServerRelativePath(DecodedUrl=@url)/SetExpirationDate"
    );
    server.sequence(
        "POST",
        &set,
        vec![Reply::status(200), Reply::status(204), Reply::status(500)],
    );
    let path = "/personal/o/Documents/Recordings/O'Neil.mp4";
    set_expiration(
        &format!("{SITE}/personal/o/"),
        path,
        Some("2027-03-01T00:00:00Z"),
    )
    .await
    .unwrap();
    set_expiration(&format!("{SITE}/personal/o"), path, None)
        .await
        .unwrap();
    let sent = server.requests_to(&set);
    assert_eq!(sent.len(), 2);
    // The path quoted as SharePoint's string, its quote doubled.
    assert_eq!(
        sent[0].query("@url").as_deref(),
        Some("'/personal/o/Documents/Recordings/O''Neil.mp4'")
    );
    assert_eq!(
        sent[0].json(),
        json!({ "expirationDate": "2027-03-01T00:00:00Z" })
    );
    assert_eq!(sent[1].json(), json!({ "expirationDate": null }));
    assert_eq!(
        sent[0].header("accept"),
        Some("application/json;odata=nometadata")
    );
    assert_eq!(sent[0].header("authorization"), Some(bearer().as_str()));
    let e = set_expiration(&format!("{SITE}/personal/o"), path, None)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("SharePoint answered 500"));
    assert!(
        set_expiration("https://example.com/x", path, None)
            .await
            .is_err()
    );
    assert_eq!(server.requests_to(&set).len(), 3);
}

#[tokio::test]
async fn ai_notes_and_mentions_come_from_the_recaps_catch_up() {
    let (server, _client) = signed_in();
    let url = "https://substrate.office.com/search/api/v1/recommendations/";
    let answer = json!({ "EntitySets": [{ "ResultSets": [{ "Results": [{ "Source": {
        "MeetingSummary": "{\"KeyTopics\":[{\"Headline\":\"Plan\",\"Summary\":\"We planned.\"}]}",
        "PointsOfInterest": { "UserMentionCount": 3, "MentionEvents": [{ "SpeakerName": "OST Test 2", "Snippet": "ask OST Test 1", "NameLength": 10 }],
                              "ActionItems": [{ "Headline": "Send", "DisplayCleanContent": "Send the deck", "OwnerDisplayName": "OST Test 1" }] }
    } }] }] }] });
    server.json("POST", url, 200, answer);
    let notes = ai_notes("oid", "tid", "SPO_x_REC").await.unwrap();
    assert_eq!(notes["notes"][0]["title"], "Plan");
    assert_eq!(notes["tasks"][0]["text"], "Send the deck");
    let m = mentions("oid", "tid", "SPO_x_REC").await.unwrap();
    assert_eq!(m["count"], 3);
    assert_eq!(m["items"][0]["text"], "ask OST Test 1");
    assert_eq!(m["found"], true);
    let sent = server.requests_to(url);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].header("x-anchormailbox"), Some("Oid:oid@tid"));
    assert_eq!(sent[0].header("authorization"), Some(bearer().as_str()));
    assert_eq!(
        sent[0].query("setflight").as_deref(),
        Some("AiTasksV3,AiNotesV3,PeopleMentionsV2")
    );
    assert_eq!(sent[0].json(), catch_up_body("SPO_x_REC"));

    server.on("POST", url, |_| Reply::status(401));
    let e = catch_up("oid", "tid", "x").await.unwrap_err();
    assert!(e.to_string().contains("answered 401"));
}

#[tokio::test]
async fn templates_live_in_onedrive() {
    let (server, client) = signed_in();
    // No folder yet: no templates.
    assert!(summary_templates(&client).await.unwrap().is_empty());
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/root:/Recordings/CustomSummaryTemplates:/children"),
        200,
        json!({ "value": [{ "id": "01T", "name": "Weekly" }] }),
    );
    assert_eq!(
        summary_templates(&client).await.unwrap(),
        [json!({ "id": "01T", "name": "Weekly" })]
    );
    let listed = server.requests_to(&format!("{GRAPH}/me/drive/root:/Recordings/"));
    assert_eq!(
        listed[0].query("$orderby").as_deref(),
        Some("lastModifiedDateTime desc")
    );

    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/items/01T/content"),
        200,
        json!({ "template": "Bullet points" }),
    );
    assert_eq!(
        template_content(&client, "01T").await.unwrap(),
        "Bullet points"
    );
    assert!(template_content(&client, "../x").await.is_err());

    let put = format!("{GRAPH}/me/drive/root:/Recordings/CustomSummaryTemplates/");
    server.sequence(
        "PUT",
        &put,
        vec![
            Reply::json(201, json!({ "id": "01NEW" })),
            Reply::json(200, json!({ "id": "01OLD" })),
        ],
    );
    assert!(create_template(&client, " ", "x").await.is_err());
    assert!(create_template(&client, "Name", "  ").await.is_err());
    assert_eq!(
        create_template(&client, "My plan/notes", "Bullets")
            .await
            .unwrap(),
        "01NEW"
    );
    // A name already there would be replaced: not saved.
    let e = create_template(&client, "Weekly", "x").await.unwrap_err();
    assert!(e.to_string().contains("OneDrive answered 200"), "{e}");
    let sent = server.requests_to(&put);
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[0].path(),
        "/v1.0/me/drive/root:/Recordings/CustomSummaryTemplates/My%20plan%2Fnotes:/content"
    );
    assert_eq!(sent[0].json(), json!({ "template": "Bullets" }));
    assert_eq!(sent[0].header("content-type"), Some("application/json"));

    server.sequence(
        "PATCH",
        &format!("{GRAPH}/me/drive/items/01T"),
        vec![Reply::json(200, json!({})), Reply::json(202, json!({}))],
    );
    server.sequence(
        "PUT",
        &format!("{GRAPH}/me/drive/items/01T/content"),
        vec![Reply::json(200, json!({})), Reply::json(201, json!({}))],
    );
    update_template(&client, "01T", Some("Renamed"), Some("New text"))
        .await
        .unwrap();
    let changed: Vec<Request> = server
        .requests_to(&format!("{GRAPH}/me/drive/items/01T"))
        .into_iter()
        .filter(|r| r.method != "GET")
        .collect();
    assert_eq!(changed[0].method, "PATCH");
    assert_eq!(changed[0].json(), json!({ "name": "Renamed" }));
    assert_eq!(changed[1].method, "PUT");
    assert_eq!(changed[1].json(), json!({ "template": "New text" }));
    let e = update_template(&client, "01T", Some("Again"), None)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("202"));
    let e = update_template(&client, "01T", None, Some("x"))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("201"));
    assert!(update_template(&client, "a b", None, None).await.is_err());

    server.sequence(
        "DELETE",
        &format!("{GRAPH}/me/drive/items/01T"),
        vec![Reply::status(204), Reply::status(200)],
    );
    delete_template(&client, "01T").await.unwrap();
    assert!(delete_template(&client, "01T").await.is_err());
    assert!(delete_template(&client, "").await.is_err());
    assert_eq!(
        server
            .requests()
            .iter()
            .filter(|r| r.method == "DELETE")
            .count(),
        2
    );
}

#[tokio::test]
async fn custom_summary_needs_copilots_token_first() {
    // The refused mint ends the request before Copilot's hub.
    let server = MockServer::start();
    server.sign_in_with(own_account());
    server.on("POST", "https://login.microsoftonline.com/", |_| {
        Reply::json(
            400,
            json!({ "error": "invalid_grant", "error_description": "AADSTS70000" }),
        )
    });
    let r = RecapRef::default();
    let e = custom_summary(&r, "SPO_x", "", "Summarize", "en-US", "oid", TENANT)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("invalid_grant"), "{e:#}");
    assert_eq!(
        scopes_asked(&server),
        ["https://substrate.office.com/sydney/.default offline_access"]
    );
    assert_eq!(server.requests().len(), 1);
}
