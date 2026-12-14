// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Interpreter's roster, group answers and names in their other shapes.

use super::*;

#[test]
fn turn_by_turn_languages_and_update_shapes_are_read() {
    let v = json!({ "body": { "conversationUpdate": { "meetingDetails": { "meetingCapability": {
        "aiInterpretationEnabled": true,
        "aiInterpretationEnabledForAllParticipants": true,
        "aiInterpretationSettings": {
            "interpretationMode": "TurnByTurn",
            "turnByTurnModeTargetLanguages": ["en", "", 3, "es"]
        }
    } } } } });
    let s = meeting_state(&v).unwrap();
    assert!(s.turn_by_turn && s.for_all && !s.enabled);
    assert_eq!(s.turn_by_turn_languages, ["en", "es"]);
    assert!(s.groups.is_empty());
    // Groups without an id or label are skipped.
    let g = json!({ "conversationResponse": { "meetingDetails": {
        "meetingGroups": { "groups": { "languageGroup": [{ "id": "g1" }, { "id": "g2", "label": "fr" }] } }
    } } });
    let s = meeting_state(&g).unwrap();
    assert_eq!(s.groups, [("g2".to_string(), "fr".to_string())]);
    assert!(!s.enabled && !s.turn_by_turn);
    assert_eq!(meeting_state(&json!({ "state": {} })), None);
}

#[test]
fn group_members_and_sources_from_a_roster_update() {
    let r = json!({ "body": { "participants": {
        "8:orgid:A": { "endpoints": { "e": { "meetingGroupDetails": { "groups": { "languageGroup": [{ "id": "g1" }] } } } } },
        "8:orgid:b": { "endpoints": { "e": { "call": {} } } },
        "8:orgid:nobody": {},
        INPUT_BOT: { "endpoints": { "x": {
            "meetingGroupDetails": { "groups": { "languageGroup": [{ "id": "g1" }] } },
            "call": { "mediaStreams": [
                { "type": "audio", "sourceId": 7 }, { "type": "video", "sourceId": 8 },
                { "type": "audio", "sourceId": 7 }
            ] }
        } } },
        "28:other-bot": { "endpoints": { "y": {
            "meetingGroupDetails": { "groups": { "languageGroup": [{ "id": "g1" }] } },
            "call": { "mediaStreams": [{ "type": "audio", "sourceId": 9 }] }
        } } },
    } } });
    let mut m = group_members(&r);
    m.sort();
    assert_eq!(
        m,
        [
            ("8:orgid:a".to_string(), true),
            ("8:orgid:b".to_string(), false)
        ]
    );
    // Only the interpreter bots' audio, once each.
    assert_eq!(interpreter_sources(&r, "g1"), [7]);
    assert!(interpreter_sources(&r, "g2").is_empty());
    assert!(interpreter_sources(&json!({}), "g1").is_empty());
    assert!(group_members(&json!({})).is_empty());
    // Our endpoint outside any group.
    assert_eq!(self_group(&r, "8:orgid:b", "e"), Some(None));
    assert_eq!(self_group(&r, "8:orgid:a", "e"), Some(Some("g1".into())));
    assert_eq!(self_group(&json!({}), "8:orgid:a", "e"), None);
}

#[test]
fn group_answers_carry_their_operation_and_code() {
    assert_eq!(
        group_response(
            &json!({ "body": { "joinMeetingGroupResponse": { "operationId": "op1", "code": 0 } } })
        ),
        Some(("op1".to_string(), 0))
    );
    assert_eq!(
        group_response(
            &json!({ "leaveMeetingGroupResponse": { "operationId": "op2", "result": { "code": 404 } } })
        ),
        Some(("op2".to_string(), 404))
    );
    assert_eq!(
        group_response(
            &json!({ "joinMeetingGroupResponse": { "results": [{ "result": { "code": 500 } }] } })
        ),
        Some((String::new(), 500))
    );
    assert_eq!(group_response(&json!({ "other": {} })), None);
    assert!(retriable(500, 5406));
    assert!(!retriable(404, 5406));
    assert_eq!(settings(true), json!({ "aiInterpretationEnabled": true }));
    assert_eq!(gains(5.0), (1.0, 0.0));
    assert_eq!(gains(0.0), (1.0, 1.0));
}

#[test]
fn languages_have_teams_names() {
    for (code, name) in [
        ("de", "German"),
        ("en", "English"),
        ("es", "Spanish"),
        ("fr", "French"),
        ("it", "Italian"),
        ("ja", "Japanese"),
        ("ko", "Korean"),
        ("pt", "Portuguese"),
        ("zh-cn", "Chinese (Mandarin, Simplified)"),
        ("zh-tw", "Chinese (Mandarin, Traditional)"),
        ("xx", ""),
    ] {
        assert_eq!(language_name(code), name);
    }
    assert!(LANGUAGES.iter().all(|l| !language_name(l).is_empty()));
}
