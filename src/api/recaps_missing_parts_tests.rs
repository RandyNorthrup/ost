// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the services' answers leave out or say differently: who may open a
//! recap, its files, a mention, a meeting's recommendations, a recap's file
//! and its catch-up; and the hub's updates that bring nothing new.

use super::*;

/// The row of a meeting with `resources` and the catch-up's `rec`.
fn row(resources: Value, rec: Value) -> Value {
    let info = json!({ "iCalUid": "abc", "eventId": "ev1", "recommendationData": rec });
    row_from(&json!({ "threadInfo": info, "resources": resources })).unwrap()
}

#[test]
fn a_recap_is_refused_only_when_all_of_it_is() {
    // Whether you may open each recording, and each transcript.
    let check = |recordings: &[bool], transcripts: &[bool], access: &str, files: usize| {
        let of = |ty: &'static str, may: &[bool]| {
            may.iter()
                .map(|may| json!({ "type": ty, "hasPermission": may }))
                .collect::<Vec<_>>()
        };
        let mut all = of("Recording", recordings);
        all.extend(of("TranscriptV2", transcripts));
        all.push(json!({ "type": "Notes", "id": "n", "location": "https://x/n" }));
        let row = row(all.into(), Value::Null);
        assert_eq!(
            (
                row["access"].as_str().unwrap(),
                row["files"].as_array().unwrap().len()
            ),
            (access, files),
            "{recordings:?} {transcripts:?}"
        );
    };
    check(&[false], &[], "NoPermission", 0);
    check(&[], &[false], "NoPermission", 0);
    check(&[false, false], &[false], "NoPermission", 0);
    check(&[true], &[], "Good", 1);
    check(&[true], &[false], "Good", 1);
    check(&[false], &[true], "Good", 1);
    check(&[false, true], &[], "Good", 1);
    check(&[], &[false, true], "TranscriptOnly", 1);
    check(&[], &[], "Good", 1);
}

#[test]
fn the_thumbnail_is_the_recording_the_catch_up_names() {
    let two = json!([
        { "type": "Recording", "metadata": { "driveId": "b!d", "driveItemId": "rec1" } },
        { "type": "Recording", "metadata": { "driveId": "b!d", "driveItemId": "rec2" } },
    ]);
    let thumb = |drive: &str, item: &str| {
        let rec = json!({ "driveId": drive, "driveItemId": item });
        row(two.clone(), rec)["thumb"]["itemId"].clone()
    };
    assert_eq!(thumb("b!d", "rec2"), "rec2");
    assert_eq!(thumb("", "rec2"), "rec2", "its drive isn't named");
    // Another drive's file, or none: the first.
    assert_eq!(thumb("b!other", "rec2"), "rec1");
    assert_eq!(thumb("b!d", ""), "rec1");
    assert_eq!(row(json!([]), Value::Null)["thumb"], Value::Null);
}

#[test]
fn a_meetings_stage_and_chat_files_are_listed_with_its_notes() {
    let files = meeting_files(&json!({ "resources": [
        { "type": "meetingstage", "id": "s1", "location": "https://x/s" },
        { "type": "MEETINGCHAT", "id": "c1", "objectUrl": "https://x/c", "metadata": { "fileTitle": "Plan.docx" } },
        { "type": "Notes", "id": "n1", "shareUrl": "https://x/n" },
        // Without an address; no such file; the chat's again.
        { "type": "Notes", "id": "n2" },
        { "type": "Recording", "id": "r1", "location": "https://x/r" },
        { "type": "MeetingChat", "id": "c2", "objectUrl": "https://X/C" },
    ] }));
    let got: Vec<_> = files
        .iter()
        .map(|f| ["type", "id", "location"].map(|k| f[k].as_str().unwrap()))
        .collect();
    assert_eq!(
        got,
        [
            ["MeetingStage", "s1", "https://x/s"],
            ["MeetingChat", "c1", "https://x/c"],
            ["Notes", "n1", "https://x/n"]
        ]
    );
    assert_eq!(files[1]["fileTitle"], "Plan.docx");
}

#[test]
fn a_mention_without_its_place_shows_its_words_alone() {
    let mention = |e: Value| {
        let e = mention_events(Some(&json!([e]))).remove(0);
        assert_eq!(e["utteranceContainingTheMention"], "Thanks Ann.");
        assert_eq!(e["mentionOffsetInUtterance"], -1);
        e
    };
    // No utterance the offset could be read in.
    let e = mention(
        json!({ "Snippet": "Thanks Ann.", "MentionOffsetInUtterance": 0,
        "NameLength": 3, "SpeakerObjectId": "8:orgid:bob" }),
    );
    assert_eq!(e["mentionedByUserId"], "8:orgid:bob", "an MRI already");
    // One, and no offset in it.
    let e = mention(
        json!({ "UtteranceFromTranscript": "thanks ann", "Snippet": "Thanks Ann.",
        "MentionOffsetInUtterance": -1, "NameLength": 3, "SpeakerObjectId": "bob" }),
    );
    assert_eq!(e["mentionedByUserId"], "8:orgid:bob");
}

#[test]
fn of_a_meetings_recommendations_the_recordings_own_stays() {
    let rec = |ical: &str, item: &str| {
        let file = json!({ "driveId": "b!d", "driveItemId": item });
        json!({ "threadInfo": { "iCalUid": ical, "recommendationData": file } })
    };
    // Of a meeting recorded in `r` and `r2`, which file's recommendation
    // stays.
    let kept = |recs: Vec<Value>| -> Vec<String> {
        let recordings = ["r", "r2"].map(|item| {
            json!({ "type": "Recording", "metadata": { "driveId": "b!d", "driveItemId": item } })
        });
        let artifact = json!({ "threadInfo": { "iCalUid": "ABC" }, "resources": recordings });
        let artifacts = std::collections::HashMap::from([("abc".to_string(), artifact)]);
        one_per_meeting(recs, &artifacts)
            .iter()
            .map(|m| {
                let file = &m["threadInfo"]["recommendationData"];
                file["driveItemId"].as_str().unwrap().to_string()
            })
            .collect()
    };
    let two = |a: &str, b: &str| kept(vec![rec("ABC", a), rec("abc", b)]);
    assert_eq!(two("r", "x"), ["r"]);
    assert_eq!(two("x", "r"), ["r"]);
    assert_eq!(two("r2", "r"), ["r2"], "both are: the first");
    // Neither is: the first that has a file, else the first.
    assert_eq!(two("x", "y"), ["x"]);
    assert_eq!(two("", "y"), ["y"]);
    assert_eq!(two("", ""), [""]);
    // One without a calendar event belongs to no meeting.
    assert_eq!(kept(vec![rec("", "r"), rec("abc", "x")]), ["x"]);
}

#[test]
fn a_meeting_named_twice_is_listed_once_where_it_came_first() {
    let a = |ical: &str, event: &str| json!({ "threadInfo": { "iCalUid": ical, "eventId": event }, "resources": [] });
    let got = merge_day(vec![], vec![a("A", "1"), a("B", "2"), a("a", "3")]);
    let events: Vec<_> = got
        .iter()
        .map(|m| m["threadInfo"]["eventId"].as_str().unwrap())
        .collect();
    assert_eq!(events, ["3", "2"]);
}

#[test]
fn a_recap_without_its_file_has_no_id_of_its_own() {
    assert_eq!(canonical_recap_id("b!D", ""), "");
    assert_eq!(canonical_recap_id("b!D", "null"), "null");
    // A transcript that doesn't name its file isn't the recap's.
    let v = json!({ "value": [{ "threadInfo": { "iCalUid": "T1" }, "resources": [
        { "type": "TranscriptV2", "driveId": "b!D" }, { "type": "TranscriptV2", "driveItemId": "TR1" },
    ] }] });
    assert_eq!(match_contents(&v, "T1", "").unwrap().transcript, None);
}

#[test]
fn links_carry_what_the_recap_is() {
    let of = |kind: &str| {
        let r = RecapRef {
            recap_type: kind.into(),
            ..Default::default()
        };
        let link = recap_link(&r);
        link.rsplit_once("&recapType=").unwrap().1.to_string()
    };
    assert_eq!(of("Transcript"), "Transcript");
    assert_eq!(of(""), "RecordingAndTranscript");
    // An address with a query already gets no second one.
    assert_eq!(
        clipchamp_url("https://x.sharepoint.com/a.mp4?e=1"),
        "https://x.sharepoint.com/a.mp4?e=1&web=1&referrer=Teams.TEAMS-ELECTRON&referrerScenario=RecapOpenInStreamButton.view"
    );
    // What a path may hold stays as it is; `/` never ends the name.
    assert_eq!(
        template_upload_path("a-b_c.d~e/f"),
        "/me/drive/root:/Recordings/CustomSummaryTemplates/a-b_c.d~e%2Ff:/content"
    );
}

#[test]
fn the_hubs_address_names_the_user_only_in_full() {
    let path = |oid: &str, tid: &str| {
        let u = catalyst_hub_url("cid", "tok", oid, tid);
        u.split_once('?').unwrap().0.to_string()
    };
    let hub = "wss://substrate.office.com/m365Copilot/Chathub";
    assert_eq!(path("oid", "tid"), format!("{hub}/oid@tid"));
    assert_eq!(path("", "tid"), hub);
    assert_eq!(path("oid", ""), hub);
}

#[test]
fn updates_that_bring_nothing_new_leave_the_summary_as_it_is() {
    let update = |u: Value| json!({ "type": 1, "target": "update", "arguments": [u] });
    let full = |messages: Value| update(json!({ "streamingMode": "Full", "messages": messages }));
    let mut h = HubSummary::default();
    h.frame(&full(json!([{ "author": "bot", "text": "Notes" }])));
    for f in [
        json!({ "type": 1, "target": "other", "arguments": [{ "streamingMode": "Delta", "writeAtCursor": "x" }] }),
        json!({ "type": 2, "item": { "result": { "value": "Success" } } }),
        full(Value::Null),
        full(json!([])),
        // The last message isn't Copilot's, or has no words.
        full(json!([{ "author": "bot", "text": "Older" }, { "author": "user", "text": "ask" }])),
        full(json!([{ "author": "bot" }])),
        full(json!([{ "author": "bot", "text": "" }])),
        update(json!({ "streamingMode": "Delta" })),
        update(json!({ "streamingMode": "Other", "writeAtCursor": "x" })),
    ] {
        h.frame(&f);
        assert_eq!(h.text, "Notes", "{f}");
        assert!(h.error.is_none() && !h.done, "{f}");
    }
}

#[test]
fn a_hub_that_closes_ends_the_summary_with_a_reason() {
    let after = |frames: &[Value]| {
        let mut h = HubSummary::default();
        for f in frames {
            h.frame(f);
        }
        assert!(h.done);
        h.error.unwrap()
    };
    let close = json!({ "type": 7, "error": "Server shutting down" });
    assert_eq!(after(std::slice::from_ref(&close)), "Server shutting down");
    assert_eq!(after(&[json!({ "type": 7 })]), "closed");
    // What went wrong before stays the reason.
    let refused = json!({ "type": 2, "item": { "result": { "error": "Throttled" } } });
    assert_eq!(after(&[refused, close]), "Throttled");
}

#[test]
fn a_heading_mark_that_isnt_doubled_stays() {
    for s in ["##A", "## A", "## B # C", "####### ####### A"] {
        assert_eq!(collapse_heading_marks(s), s);
    }
}

#[test]
fn a_summary_that_comes_as_an_object_is_read_too() {
    let v = json!({ "EntitySets": [{ "ResultSets": [{ "Results": [{ "Source": { "MeetingSummary": {
        "Language": "de-DE",
        "KeyTopics": [{ "Headline": "Plan", "Summary": "We planned." }, { "Headline": "Without words" }]
    } } }] }] }] });
    let n = ai_notes_from(&v);
    assert_eq!(
        n["notes"],
        json!([{ "title": "Plan", "summary": "We planned.", "details": [] }])
    );
}

#[test]
fn a_catch_up_fills_only_what_the_recap_doesnt_know() {
    let answer = json!({ "EntitySets": [{ "ResultSets": [{ "Results": [{ "Source": {
        "MeetingSubject": "Planning", "MeetingStartTime": "2026-11-21T04:00:00Z", "MeetingEndTime": "2026-11-21T05:00:00Z",
        "MeetingRecording": { "OrganizerId": "org", "CallId": "call", "TeamsThreadId": "19:meeting_x@thread.v2", "ICalUid": "0400" }
    } }] }] }] });
    let known = RecapRef {
        organizer_id: "o".into(),
        call_id: "c".into(),
        thread_id: "19:t".into(),
        ical_uid: "i".into(),
        subject: "s".into(),
        start_ms: 1,
        end_ms: 2,
        ..Default::default()
    };
    let mut r = known.clone();
    fill_from_catch_up(&mut r, &answer);
    assert_eq!(r, known);
    let mut r = RecapRef::default();
    fill_from_catch_up(&mut r, &answer);
    let ms = |t: &str| crate::clock::millis(crate::clock::parse_instant(t).unwrap());
    let filled = RecapRef {
        organizer_id: "org".into(),
        call_id: "call".into(),
        thread_id: "19:meeting_x@thread.v2".into(),
        ical_uid: "0400".into(),
        subject: "Planning".into(),
        start_ms: ms("2026-11-21T04:00:00Z"),
        end_ms: ms("2026-11-21T05:00:00Z"),
        ..Default::default()
    };
    assert_eq!(r, filled);
}
