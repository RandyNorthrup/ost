// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call's data-channel and speaker events (data_channel_logic.rs,
//! TASK-0943).

use super::*;
use serde_json::json;
use teams_cli::calling::transcript::{Kind, merge_captions, merge_live};

const ANN: &str = "8:orgid:ann";
const BO: &str = "8:orgid:bo";

/// A result as the speech service sends it, `secs` into 2026.
fn result(id: &str, text: &str, is_final: bool, secs: i64) -> serde_json::Value {
    let ntp_secs = 1_767_225_600 + 2_208_988_800 + secs;
    json!({ "id": id, "userId": ANN, "displayName": "Ann", "text": text,
        "isFinal": is_final, "timestampAudioSent": ntp_secs * 10_000_000 })
}

fn heard(body: serde_json::Value) -> Heard {
    Heard::read(&json!({ "callAgentPath": "ost/transcript/", "body": body }).to_string())
}

fn texts(rows: &[transcript::Entry]) -> Vec<&str> {
    rows.iter().map(|r| r.text.as_str()).collect()
}

#[test]
fn speech_goes_to_the_transcript_and_the_captions_its_events_to_the_transcript_alone() {
    let h = heard(json!({
        "recognitionResults": [result("r1", "hello", true, 1)],
        "events": [{ "id": "e1", "type": "TranscriptStarted", "userId": ANN,
            "displayName": "Ann", "timestamp": "2026-01-01T00:00:00Z" }],
    }));
    assert_eq!(
        h.rows.iter().map(|r| r.kind.clone()).collect::<Vec<_>>(),
        [Kind::Speech, Kind::Started]
    );
    assert_eq!(texts(&h.captions), ["hello"]);
    assert_eq!(h.mismatch, None);
    assert!(h.has_words());
    // Someone starting the transcript says nothing, but the pane has a row
    // for it: the window is told.
    let h = heard(json!({ "events": [{ "id": "e1", "type": "TranscriptStarted" }] }));
    assert_eq!((h.rows.len(), h.captions.len()), (1, 0));
    assert!(h.has_words());
}

#[test]
fn an_empty_or_broken_recognition_message_changes_nothing() {
    for json in [
        "",
        "{\"callAgentPath\":\"ost/transcript/\", broken",
        "{\"callAgentPath\":\"ost/transcript/\"}",
        "{\"callAgentPath\":\"ost/transcript/\",\"body\":null}",
        "{\"callAgentPath\":\"ost/transcript/\",\"body\":{\"recognitionResults\":7,\"events\":{}}}",
    ] {
        let h = Heard::read(json);
        assert!(!h.has_words(), "{json}");
        assert_eq!(h.mismatch, None, "{json}");
    }
    // A result with no words yet isn't a row.
    let h = heard(json!({ "recognitionResults": [result("r1", "", false, 1)] }));
    assert!(!h.has_words());
}

#[test]
fn words_say_whether_a_1_1_calls_other_side_sent_them() {
    for (peer, sent_by_them) in [
        (json!(true), true),
        (json!(false), false),
        (json!(null), false),
    ] {
        let h = Heard::read(
            &json!({ "callAgentPath": "ost/transcript/", "peer": peer,
                "body": { "recognitionResults": [result("r1", "hello", true, 1)] } })
            .to_string(),
        );
        assert_eq!(
            (h.peer, texts(&h.rows)),
            (sent_by_them, vec!["hello"]),
            "{peer}"
        );
    }
    // The meeting's service says nothing about it.
    let h = heard(json!({ "recognitionResults": [result("r1", "hello", true, 1)] }));
    assert!(!h.peer);
}

#[test]
fn two_results_out_of_order_show_in_the_order_they_were_said() {
    let first = heard(json!({ "recognitionResults": [result("r1", "one", true, 1)] }));
    let second = heard(json!({ "recognitionResults": [result("r2", "two", true, 2)] }));
    let (mut pane, mut captions) = (Vec::new(), Vec::new());
    for h in [second, first] {
        merge_live(&mut pane, h.rows, 0);
        merge_captions(&mut captions, h.captions, 0);
    }
    assert_eq!(texts(&pane), ["one", "two"]);
    assert_eq!(texts(&captions), ["one", "two"]);
}

fn check(detected: &str, current: &str) -> LanguageCheck {
    let event = json!({ "type": "LanguageMismatch", "detectedLanguage": detected,
        "currentLanguage": current, "userId": ANN });
    heard(json!({ "events": [event] }))
        .mismatch
        .expect("a language check")
}

#[test]
fn another_language_heard_asks_whoever_can_change_it() {
    let c = check("de", "en-us");
    assert_eq!(
        c,
        LanguageCheck {
            detected: "de".into(),
            current: "en-us".into(),
            speaker: ANN.into()
        }
    );
    let ask = |starter: Option<&str>| -> serde_json::Value {
        serde_json::from_str(&c.prompt(starter, BO, String::new(), "de-DE", 42)).unwrap()
    };
    assert_eq!(
        ask(Some("8:ORGID:Bo")),
        json!({ "detected": "de", "current": "en-us", "locale": "de-de",
            "locales": ["de", "de-de", "de-ch"], "speaker": ANN,
            "initiator": true, "at": 42 }),
        "who started the transcript is known whatever the casing"
    );
    assert_eq!(ask(Some(ANN))["initiator"], false);
    assert_eq!(ask(None)["initiator"], false, "nobody transcribes");
}

#[test]
fn the_language_you_chose_to_speak_decides_the_locale_offered() {
    let c = check("de", "en-us");
    let locale = |spoken: &str, ui: &str| {
        serde_json::from_str::<serde_json::Value>(&c.prompt(None, BO, spoken.into(), ui, 0))
            .map(|v| v["locale"].as_str().unwrap_or_default().to_string())
            .unwrap_or_default()
    };
    assert_eq!(locale("de-ch", "en-US"), "de-ch");
    assert_eq!(locale("", "de-CH"), "de-ch", "none chosen: the app's own");
    assert_eq!(locale("", "en-US"), "", "a language you don't read");
}

#[test]
fn the_meetings_own_language_heard_again_takes_the_question_back() {
    // A later check that agrees answers with "", which clears the prompt
    // an earlier one put up.
    assert_eq!(
        check("de", "de-ch").prompt(Some(BO), BO, String::new(), "de-DE", 1),
        ""
    );
    // A language Teams' table doesn't know never asks.
    assert_eq!(
        check("xx", "en-us").prompt(Some(BO), BO, "xx".into(), "xx", 1),
        ""
    );
}

/// Ann and Bo as a roster update brings them, each with an audio and a
/// data stream.
fn roster() -> Vec<Participant> {
    let person = |name: &str, audio: i64, data: i64| {
        json!({ "state": "active", "details": { "displayName": name },
            "endpoints": { "e": { "call": { "mediaStreams": [
                { "direction": "sendrecv", "label": "main-audio", "sourceId": audio, "type": "audio" },
                { "direction": "sendrecv", "label": "data", "sourceId": data, "type": "data" },
            ] } } } })
    };
    update(
        Vec::new(),
        json!({ ANN: person("Ann", 201, 213), BO: person("Bo", 301, 313) }),
    )
}

fn update(mut roster: Vec<Participant>, participants: serde_json::Value) -> Vec<Participant> {
    let event = json!({ "callAgentPath": "conversation/rosterUpdate/",
        "body": { "participants": participants } });
    let delta = teams_cli::calling::roster::roster_delta(&event.to_string()).unwrap();
    teams_cli::calling::roster::apply(&mut roster, delta);
    roster
}

/// The roster once Ann left.
fn without_ann() -> Vec<Participant> {
    let left = update(roster(), json!({ ANN: { "state": "inactive" } }));
    assert_eq!(left.len(), 1);
    left
}

#[test]
fn a_signing_event_names_its_sender_by_their_data_stream() {
    let event = |body: serde_json::Value| {
        json!({ "callAgentPath": "ost/signLanguage/", "body": body }).to_string()
    };
    let started = signing(&event(json!({ "sourceId": 213, "signDetected": true })));
    assert_eq!(started, Some((213, true)));
    let stopped = signing(&event(json!({ "sourceId": 213, "signDetected": false })));
    assert_eq!(stopped, Some((213, false)), "a stop is an event too");
    // Without a source or a yes or no, or with a source no stream can
    // have, there is nobody to mark.
    for broken in [
        json!({ "sourceId": 213 }),
        json!({ "signDetected": true }),
        json!({ "sourceId": "213", "signDetected": true }),
        json!({ "sourceId": 213, "signDetected": 1 }),
        json!({ "sourceId": -1, "signDetected": true }),
        json!({ "sourceId": 4_294_967_296_i64, "signDetected": true }),
        json!(null),
    ] {
        assert_eq!(signing(&event(broken.clone())), None, "{broken}");
    }
    assert_eq!(signing("{\"callAgentPath\":\"ost/signLanguage/\""), None);
}

#[test]
fn a_data_stream_is_its_senders_only_while_they_are_in_the_call() {
    assert_eq!(sender_of(&roster(), 213).as_deref(), Some(ANN));
    assert_eq!(sender_of(&roster(), 313).as_deref(), Some(BO));
    // Their audio stream isn't their data stream.
    assert_eq!(sender_of(&roster(), 201), None);
    // Ann left: a late event of hers marks nobody.
    assert_eq!(sender_of(&without_ann(), 213), None);
    // The call ended (its roster is empty).
    assert_eq!(sender_of(&[], 213), None);
}

#[test]
fn real_time_text_needs_its_source_and_its_words() {
    let event =
        |body: serde_json::Value| json!({ "callAgentPath": "ost/rtt/", "body": body }).to_string();
    assert_eq!(
        real_time_text(&event(json!({ "sourceId": 213, "s": "hi" }))),
        Some((213, "hi".into()))
    );
    // Keys that aren't letters (a backspace, a line's end) and an empty
    // chunk go on as they came: the line's own rules read them.
    for keys in ["\u{8}", "\u{2028}", ""] {
        assert_eq!(
            real_time_text(&event(json!({ "sourceId": 213, "s": keys }))),
            Some((213, keys.into()))
        );
    }
    for broken in [
        json!({ "sourceId": 213 }),
        json!({ "s": "hi" }),
        json!({ "sourceId": 213, "s": 7 }),
        json!({ "sourceId": 4_294_967_296_i64, "s": "hi" }),
        json!({}),
    ] {
        assert_eq!(real_time_text(&event(broken.clone())), None, "{broken}");
    }
    assert_eq!(real_time_text("{\"callAgentPath\":\"ost/rtt/\""), None);
}

#[test]
fn who_speaks_now_is_everyone_whose_audio_is_in_the_mix() {
    let both = format!("[\"{ANN}\",\"{BO}\"]");
    let ann = format!("[\"{ANN}\"]");
    // In the roster's order, whatever the mix's.
    assert_eq!(speaking_now(&roster(), &[301, 201], ""), Some(both.clone()));
    assert_eq!(speaking_now(&roster(), &[201], &both), Some(ann.clone()));
    // The same people again: nothing to publish.
    assert_eq!(speaking_now(&roster(), &[201], &ann), None);
    // Nobody, and sources that are no one's audio (a data stream, a bot).
    assert_eq!(speaking_now(&roster(), &[], &ann).as_deref(), Some("[]"));
    assert_eq!(speaking_now(&roster(), &[213, 999], "[]"), None);
}

#[test]
fn a_speaker_who_left_or_a_call_that_ended_speaks_no_more() {
    let ann = format!("[\"{ANN}\"]");
    assert_eq!(
        speaking_now(&without_ann(), &[201], &ann).as_deref(),
        Some("[]")
    );
    // The call ended: a late event has no roster to find anyone in.
    assert_eq!(speaking_now(&[], &[201, 301], "[]"), None);
    assert_eq!(speaking_now(&[], &[201], &ann).as_deref(), Some("[]"));
}

#[test]
fn of_two_mixes_the_one_that_came_last_is_shown() {
    // The mixes carry no order of their own: each replaces the one before.
    let after = |mixes: [&[i64]; 2]| {
        mixes.iter().fold(String::from("[]"), |shown, ids| {
            speaking_now(&roster(), ids, &shown).unwrap_or(shown)
        })
    };
    assert_eq!(after([&[201], &[301]]), format!("[\"{BO}\"]"));
    assert_eq!(after([&[301], &[201]]), format!("[\"{ANN}\"]"));
}

#[test]
fn the_dominant_speaker_is_the_first_of_the_history_that_is_still_here() {
    let one = |mri: &str| (mri.to_string(), format!("[\"{mri}\"]"));
    // Most recent first, each person once (a source can come twice).
    assert_eq!(
        dominant_speakers(&roster(), &[301, 201, 301]),
        (BO.into(), format!("[\"{BO}\",\"{ANN}\"]"))
    );
    // The other order is another speaker: the last event decides.
    assert_eq!(
        dominant_speakers(&roster(), &[201, 301]),
        (ANN.into(), format!("[\"{ANN}\",\"{BO}\"]"))
    );
    // Ann left, or a source nobody sends: the next in the history speaks.
    assert_eq!(dominant_speakers(&without_ann(), &[201, 301]), one(BO));
    assert_eq!(dominant_speakers(&roster(), &[999, 201]), one(ANN));
    // Nobody: an empty history, or the call ended.
    let nobody = (String::new(), "[]".to_string());
    assert_eq!(dominant_speakers(&roster(), &[]), nobody);
    assert_eq!(dominant_speakers(&[], &[201, 301]), nobody);
}
