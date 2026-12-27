// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat's events, recaps, meeting cards and bot actions where the other
//! tests don't go (TASK-0657.02): recordings still being saved, failed or
//! sent twice, control messages with odd parts, people named once however
//! often they appear, and bot statements in their other forms.

use super::*;
use crate::test_support::MockServer;
use serde_json::{Value, json};

const CALL: &str = "cccccccc-0000-0000-0000-000000000001";

fn now() -> jiff::Timestamp {
    crate::clock::parse_instant("2026-12-12T12:00:00Z").unwrap()
}

/// A call's recording message (the parts OST reads of Teams' own).
struct Rec {
    call: &'static str,
    status: &'static str,
    types: &'static str,
    doc: &'static str,
    time: &'static str,
    organizer: &'static str,
    thumb: &'static str,
}

const REC: Rec = Rec {
    call: CALL,
    status: "Success",
    types: "Recording",
    doc: "0-a",
    time: "2026-12-12T09:00:00Z",
    organizer: "",
    thumb: "https://ams.example/t",
};

impl Rec {
    fn xml(&self) -> String {
        format!(
            "<URIObject type=\"Video.2/CallRecording.1\" url_thumbnail=\"{}\"><RecordingStatus status=\"{}\" code=\"0\" /><Title>Call</Title><MeetingOrganizerId value=\"{}\" /><MeetingOrganizerTenantId value=\"tenant-of-{}\" /><Identifiers><Id type=\"callId\" value=\"{}\" /><Id type=\"AMSDocumentID\" value=\"{}\" /></Identifiers><RecordingContent contentTypes=\"{}\" timestamp=\"{}\" duration=\"0:01:00\" canVideoExpire=\"True\"></RecordingContent></URIObject>",
            self.thumb,
            self.status,
            self.organizer,
            self.organizer,
            self.call,
            self.doc,
            self.types,
            self.time
        )
    }

    fn msg(&self) -> Value {
        json!({"messagetype": "RichText/Media_CallRecording", "content": self.xml()})
    }
}

fn transcript(card: Value) -> Value {
    json!({"messagetype": "RichText/Media_CallTranscript", "content": card.to_string()})
}

fn ended(details: &str) -> Value {
    json!({"messagetype": "Event/Call",
           "content": format!("<ended/><callId>{CALL}</callId><meetingDetails>{details}</meetingDetails>")})
}

fn recap(raw: &[Value]) -> Option<Recap> {
    recap_of_call(raw, CALL, now())
}

/// A recording not saved yet is no recap by itself; with the call's
/// transcript there it says it is being saved. One that failed, or a
/// transcript being saved, doesn't.
#[test]
fn a_recording_still_being_saved_says_so_a_failed_one_doesnt() {
    let words = transcript(json!({"callId": CALL, "driveItemId": "01T"}));
    for (status, types, saving) in [
        ("Initial", "Recording", true),
        ("ChunkFinished", "Recording+Transcript", true),
        ("Failure", "Recording", false),
        ("Initial", "Transcript", false),
    ] {
        let rec = Rec {
            status,
            types,
            ..REC
        }
        .msg();
        assert_eq!(recap(std::slice::from_ref(&rec)), None, "{status} {types}");
        let r = recap(&[rec, words.clone()]).expect("its transcript");
        assert_eq!(r.saving, saving, "{status} {types}");
        assert!(r.recordings.is_empty(), "{status} {types}");
    }
}

/// A recording's message sent twice (the same media-store object) is one
/// recording; those without an object can't be told apart and all stay,
/// in the order they were made.
#[test]
fn a_recording_sent_twice_is_listed_once_in_order() {
    let at = |doc, time| Rec { doc, time, ..REC }.msg();
    let times = |raw: &[Value]| -> Vec<String> {
        recap(raw)
            .unwrap()
            .recordings
            .into_iter()
            .map(|r| r.timestamp)
            .collect()
    };
    let (nine, ten) = ("2026-12-12T09:00:00Z", "2026-12-12T10:00:00Z");
    assert_eq!(
        times(&[at("0-b", ten), at("0-a", nine), at("0-b", ten)]),
        [nine, ten]
    );
    assert_eq!(times(&[at("", ten), at("", nine)]), [nine, ten]);
}

/// A card that names no call belongs to none, whether Teams wrote it as
/// XML or as JSON; and one with only a transcript lists no recording.
#[test]
fn a_card_without_a_call_makes_no_recap() {
    let nameless = [
        Rec { call: "", ..REC }.msg(),
        transcript(json!({"callId": "", "driveItemId": "01T"})),
        transcript(json!({"driveItemId": "01T"})),
    ];
    assert!(chat_recaps(&nameless, now()).recaps.is_empty());
    let words = Rec {
        types: "Transcript",
        ..REC
    };
    let r = recap(&[words.msg()]).unwrap();
    assert!(r.transcript && r.recordings.is_empty(), "{r:?}");
    // The older transcript message, in the recording's XML.
    let older = json!({"messagetype": "RichText/Media_CallTranscript",
                       "content": Rec { types: "", ..REC }.xml()});
    let r = recap(&[older]).unwrap();
    assert!(r.transcript && r.recordings.is_empty(), "{r:?}");
}

/// The first card that names the transcript's file and the organizer
/// decides them (the tenant with its organizer); a card without them
/// leaves them to the next.
#[test]
fn the_first_card_to_name_the_organizer_and_file_decides_them() {
    let card = |n: u8| {
        transcript(json!({
            "callId": CALL, "organizerId": format!("8:orgid:o{n}"), "organizerTenantId": format!("t{n}"),
            "driveId": format!("d{n}"), "driveItemId": format!("i{n}")
        }))
    };
    let of = |r: &Recap| {
        [
            r.organizer_id.clone(),
            r.organizer_tenant_id.clone(),
            r.transcript_drive_id.clone(),
            r.transcript_item_id.clone(),
        ]
    };
    let r = recap(&[card(1), card(2)]).unwrap();
    assert_eq!(of(&r), ["o1", "t1", "d1", "i1"]);
    let r = recap(&[transcript(json!({"callId": CALL})), card(2)]).unwrap();
    assert_eq!(of(&r), ["o2", "t2", "d2", "i2"]);
    // The recording's organizer, bare or as an MRI, is the same rule.
    let rec = |doc, organizer| {
        Rec {
            doc,
            organizer,
            ..REC
        }
        .msg()
    };
    let r = recap(&[rec("0-a", ""), rec("0-b", "o3"), rec("0-c", "8:orgid:o4")]).unwrap();
    assert_eq!(
        (r.organizer_id.as_str(), r.organizer_tenant_id.as_str()),
        ("o3", "tenant-of-o3")
    );
}

/// The recording's thumbnail is fetched with our token, so only an https
/// address is taken.
#[test]
fn a_recordings_thumbnail_is_https_only() {
    let thumb = |thumb| {
        recap(&[Rec { thumb, ..REC }.msg()]).unwrap().recordings[0]
            .thumbnail_url
            .clone()
    };
    assert_eq!(
        thumb("https://ams.example/t?a=1&amp;b=2"),
        "https://ams.example/t?a=1&b=2"
    );
    for bad in ["http://ams.example/t", "file:///etc/passwd", ""] {
        assert_eq!(thumb(bad), "", "{bad}");
    }
}

/// A call's end gives its times as UTC however they are written: Teams'
/// own form, ISO without a zone, or ISO with one; no time stays none. A
/// call still going on (no end) gives nothing.
#[test]
fn a_calls_end_times_are_read_as_utc() {
    for (wire, want) in [
        ("12/12/2026 09:00:00", "2026-12-12T09:00:00Z"),
        ("2026-12-12T09:00:00", "2026-12-12T09:00:00Z"),
        ("2026-12-12T09:00:00Z", "2026-12-12T09:00:00Z"),
        ("2026-12-12T09:00:00+00:00", "2026-12-12T09:00:00+00:00"),
        ("", ""),
    ] {
        let end = ended(&format!(
            "<Subject>Plan</Subject><StartTime>{wire}</StartTime><ICalUid>u1</ICalUid>"
        ));
        let r = recap(&[REC.msg(), end]).unwrap();
        assert_eq!(r.start, want, "{wire}");
        assert_eq!(
            (r.subject.as_str(), r.end.as_str(), r.ical_uid.as_str()),
            ("Plan", "", "u1"),
            "{wire}"
        );
    }
    let going = json!({"messagetype": "Event/Call",
        "content": format!("<callEventType>callStarted</callEventType><callId>{CALL}</callId><subject>Plan</subject>")});
    let r = recap(&[REC.msg(), going]).unwrap();
    assert_eq!(
        (r.subject.as_str(), r.start.as_str()),
        ("Call", "2026-12-12T09:00:00Z"),
        "the recording's own"
    );
}

/// Only a call with a recording or a transcript gets a recap card on its
/// ended row.
#[test]
fn an_ended_call_without_a_recording_has_no_recap_card() {
    let row = || MessageView {
        kind: "call".into(),
        call_state: "ended".into(),
        call_id: CALL.into(),
        ..Default::default()
    };
    let failed = Rec {
        status: "Failure",
        ..REC
    };
    let mut out = [row()];
    attach_recaps(&[failed.msg(), ended("")], &mut out, now());
    assert_eq!(out[0].recap, None);
    attach_recaps(&[REC.msg(), ended("")], &mut out, now());
    assert_eq!(out[0].recap.as_ref().unwrap().recordings.len(), 1);
}

/// Members named in a control message: an empty name isn't one, someone
/// else's joining names only them, JSON that can't be read shows no row,
/// and an app's row needs both the app and who added it.
#[test]
fn control_messages_name_only_who_and_what_they_say() {
    let joined = chat_event(
        "ThreadActivity/MemberJoined",
        "<memberjoined><initiator>8:orgid:a</initiator><target>8:orgid:b</target><target>8:orgid:c</target>\
         <detailedtargetinfo><id>8:orgid:b</id><friendlyName></friendlyName></detailedtargetinfo>\
         <detailedtargetinfo><id>8:orgid:c</id><friendlyName>Cy</friendlyName></detailedtargetinfo></memberjoined>",
    )
    .unwrap();
    assert_eq!(joined.targets, ["8:orgid:b", "8:orgid:c"]);
    assert_eq!(joined.names.len(), 1, "{:?}", joined.names);
    assert_eq!(joined.names["8:orgid:c"], "Cy");
    assert_eq!(
        chat_event(
            "ThreadActivity/MemberJoined",
            "{\"initiator\":\"8:orgid:a\",\"members\":[{\"id\":"
        ),
        None
    );
    let app = |body: &str| chat_event("ThreadActivity/AddCustomApp", body);
    let polls =
        app("<initiator>8:orgid:a</initiator><target>28:p</target><targetName>Polls</targetName>")
            .unwrap();
    assert_eq!(
        (polls.actor.as_str(), polls.value.as_str()),
        ("8:orgid:a", "Polls")
    );
    assert_eq!(app("<initiator>8:orgid:a</initiator>"), None, "no app");
    assert_eq!(app("<targetName>Polls</targetName>"), None, "nobody");
}

fn mri() -> String {
    format!("8:orgid:{}", uuid::Uuid::new_v4())
}

/// People are asked for once however often a page names them, and not at
/// all when they are known; a name a message already has is kept, an empty
/// one is never taken for a name, and who nobody finds is Unknown user.
#[tokio::test]
async fn people_are_looked_up_once_and_only_when_unknown() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let (ann, bob, cy, dee, zed) = (mri(), mri(), mri(), mri(), mri());
    remember_name(&ann, "Ann");
    let profiles = "https://teams.microsoft.com/api/mt/amer/beta/users/fetchShortProfile";
    server.json(
        "POST",
        profiles,
        200,
        json!({"value": [
            {"mri": bob, "displayName": "Bob"},
            {"mri": dee, "displayName": "Dee"},
        ]}),
    );
    server.json(
        "POST",
        "https://graph.microsoft.com/v1.0/$batch",
        200,
        json!({"responses": []}),
    );
    let event = |actor: &str, target: &str| MessageView {
        event: Some(ChatEvent {
            kind: "AddMember".into(),
            actor: actor.into(),
            targets: vec![target.into()],
            ..Default::default()
        }),
        ..Default::default()
    };
    let forward = |mri: &str, name: &str| MessageView {
        forward: Some(Forwarded {
            sender_mri: mri.into(),
            sender_name: name.into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    let reacted = [&ann, &bob, &dee, &zed].map(|m| Reactor {
        mri: m.clone(),
        ..Default::default()
    });
    let mut out = vec![
        // Dee's own message came without a name.
        MessageView {
            sender_mri: dee.clone(),
            ..Default::default()
        },
        event(&ann, &bob),
        event(&bob, &ann),
        forward(&bob, ""),
        forward(&cy, "Cy, as sent"),
        forward(&zed, ""),
        MessageView {
            reactions: vec![Reaction {
                users: reacted.to_vec(),
                ..Default::default()
            }],
            ..Default::default()
        },
    ];
    name_events(&client, "19:names-once@thread.v2", &mut out).await;

    assert_eq!(out[1].text, "Ann added Bob to the chat.");
    assert_eq!(out[2].text, "Bob added Ann to the chat.");
    let from = |i: usize| out[i].forward.as_ref().unwrap().sender_name.as_str();
    assert_eq!(
        [from(3), from(4), from(5)],
        ["Bob", "Cy, as sent", "Unknown user"]
    );
    let who: Vec<&str> = out[6].reactions[0]
        .users
        .iter()
        .map(|u| u.name.as_str())
        .collect();
    assert_eq!(who, ["Ann", "Bob", "Dee", "Unknown user"]);

    let asked = server.requests_to(profiles);
    assert_eq!(asked.len(), 1);
    let body = asked[0].json().to_string();
    for (m, times) in [(&ann, 0), (&bob, 1), (&cy, 0), (&dee, 1), (&zed, 1)] {
        assert_eq!(body.matches(m.as_str()).count(), times, "{m} in {body}");
    }
}

fn view(m: Value) -> Option<MessageView> {
    view_of(&m, "8:orgid:me", "Me")
}

/// A call nobody was in for a second is a missed one, an end wins over the
/// start in the same event, and an event that is neither shows nothing.
#[test]
fn a_calls_row_is_missed_ended_or_none() {
    let call = |content: &str| view(json!({"messagetype": "Event/Call", "content": content}));
    let state = |content: &str| {
        let v = call(content).expect("a row");
        (v.kind, v.call_state, v.call_seconds)
    };
    let row = |state: &str, secs| ("call".to_string(), state.to_string(), secs);
    assert_eq!(state("<ended/><callId>c</callId>"), row("missed", 0));
    assert_eq!(
        state("<ended/><duration>soon</duration>"),
        row("missed", 0),
        "no number"
    );
    assert_eq!(
        state(
            "<callEventType>callStarted</callEventType><ended/><part><duration>61</duration></part>"
        ),
        row("ended", 61)
    );
    assert!(call("<callEventType>callUpdated</callEventType>").is_none());
}

/// Text is a message, plain or rich; a kind Teams' timeline doesn't know
/// isn't one, whatever it says.
#[test]
fn a_kind_the_timeline_doesnt_know_shows_nothing() {
    let of = |kind: &str| view(json!({"messagetype": kind, "content": "hello"})).map(|v| v.text);
    assert_eq!(of("Text").as_deref(), Some("hello"));
    assert_eq!(of("RichText/Html").as_deref(), Some("hello"));
    assert_eq!(of("Control/Typing"), None);
    assert_eq!(of("Signal/Flamingo"), None);
    assert_eq!(of(""), None);
}

/// Edited is a message with an edit time; an empty one isn't.
#[test]
fn an_empty_edit_time_is_no_edit() {
    let of = |edittime: Value| {
        let v = view(json!({"messagetype": "Text", "content": "x",
                            "properties": {"edittime": edittime}}))
        .unwrap();
        (v.edited, v.edit_time)
    };
    assert_eq!(of(json!("1797900000000")), (true, 1_797_900_000_000));
    assert_eq!(of(json!(1_797_900_000_000_i64)), (true, 1_797_900_000_000));
    assert_eq!(of(json!("")), (false, 0));
    assert_eq!(of(Value::Null), (false, 0));
}

/// AI's label, feedback buttons and app are a bot's alone: a person's
/// message that carries the same properties shows none of them.
#[test]
fn only_a_bots_message_shows_a_bots_marks() {
    let of = |from: &str, flag: Value| {
        let v = view(json!({
            "messagetype": "Text", "content": "x", "from": format!("https://x/contacts/{from}"),
            "imdisplayname": "Sent as",
            "properties": {"botPoweredByAI": flag, "botFeedbackLoopEnabled": flag,
                           "fromAppMetadata": {"id": "app-1", "name": "Agent"},
                           "suggestedActions": {"actions": [{"title": "Hi", "type": "imBack", "value": "hi"}]}}
        }))
        .unwrap();
        (
            v.ai_agent,
            v.feedback_loop,
            v.sender,
            v.sender_app,
            v.suggested.len(),
        )
    };
    let bot = |on| (on, on, "Agent".to_string(), "app-1".to_string(), 1);
    for (flag, on) in [
        (json!(true), true),
        (json!("true"), true),
        (json!(false), false),
        (json!("false"), false),
        (json!(1), false),
    ] {
        assert_eq!(of("28:bot", flag.clone()), bot(on), "{flag}");
    }
    assert_eq!(
        of("8:orgid:a", json!(true)),
        (false, false, "Sent as".to_string(), String::new(), 0)
    );
}

/// A message that is only a file still shows, and a file keeps an
/// emoticon at its small size; alone, the emoticon is big.
#[test]
fn a_file_shows_by_itself_and_keeps_emoticons_small() {
    let files = json!([{"objectUrl": "https://x.sharepoint.com/a.txt", "fileName": "a.txt", "fileType": "txt",
                        "@type": "http://schema.skype.com/File", "itemid": "f1"}])
    .to_string();
    let of = |content: &str, files: &str| {
        view(
            json!({"messagetype": "RichText/Html", "content": content, "properties": {"files": files}}),
        )
    };
    let only = of("<p></p>", &files).expect("the file");
    assert_eq!(only.files.len(), 1);
    assert_eq!(only.text, "");
    assert!(of("<p></p>", "[]").is_none(), "nothing to show");
    let smile = "<p><img itemtype=\"http://schema.skype.com/Emoji\" itemid=\"smile\" alt=\"\u{1F600}\" title=\"Smile\"></p>";
    let small = of(smile, &files).unwrap().html;
    assert!(small.contains("width=\"20\" height=\"20\""), "{small}");
    let big = of(smile, "[]").unwrap().html;
    assert!(big.contains("width=\"50\" height=\"50\""), "{big}");
}

/// A bot statement's command, its arguments given by name.
fn command(name: &str, args: Value) -> Value {
    odsl_command(name, |k| args[k].clone())
}

/// A plan without tasks, or a button without a label, draws nothing; a
/// plan none of whose tasks has a parent is a flat list.
#[test]
fn a_statement_with_nothing_to_draw_is_no_command() {
    for tasks in [json!([]), json!("[]"), json!("not json"), Value::Null] {
        assert_eq!(
            command("plan", json!({"tasks": tasks})),
            Value::Null,
            "{tasks}"
        );
    }
    let hierarchical = |task: Value| {
        command("plan", json!({"tasks": [task], "planData": {"title": "P"}}))["hierarchical"]
            .clone()
    };
    assert_eq!(hierarchical(json!({"title": "a"})), false);
    assert_eq!(hierarchical(json!({"title": "a", "parentId": ""})), false);
    assert_eq!(hierarchical(json!({"title": "a", "parentId": "m1"})), true);
    assert_eq!(
        hierarchical(json!({"title": "a", "isSummaryTask": "true"})),
        true
    );
    for label in [json!(""), Value::Null] {
        assert_eq!(
            command(
                "genericBotMention",
                json!({"displayText": label, "messageContent": "hi"})
            ),
            Value::Null,
            "{label}"
        );
    }
}

/// A meeting's attendees are read as `{name, value}` pairs or as objects;
/// one with neither an id nor an address is left out. Its length is a
/// number or its text, half an hour when it is neither.
#[test]
fn a_meetings_attendees_and_length_are_read_in_both_forms() {
    let meet = |attendees: Value, minutes: Value| {
        command(
            "createMeeting",
            json!({"attendees": attendees, "durationInMinutes": minutes}),
        )
    };
    let c = meet(
        json!([
            {"name": "userId", "value": "8:orgid:a"},
            {"name": "email", "value": "b@example.test"},
            {"name": "userId", "value": ""},
            {"userId": "8:orgid:c", "email": "c@example.test"},
            {"email": "d@example.test"},
            {"other": 1}
        ]),
        json!("45"),
    );
    assert_eq!(
        c["attendees"],
        json!([
            {"user_id": "8:orgid:a"},
            {"email": "b@example.test"},
            {"user_id": "8:orgid:c", "email": "c@example.test"},
            {"user_id": "", "email": "d@example.test"}
        ])
    );
    assert_eq!(c["duration"], 45.0);
    let c = meet(json!("nobody"), json!("a while"));
    assert_eq!(c["attendees"], json!([]));
    assert_eq!(c["duration"], 30.0);
}

/// The service's strings come as nested lists of `{KEY: {value}}`, as
/// `{key, value}` pairs or as JSON text of either; what isn't text, or
/// isn't there, is left out.
#[test]
fn a_statements_strings_are_read_in_every_form() {
    let strings = |v: Value| {
        command(
            "plan",
            json!({"tasks": [{"title": "a"}], "localizedStrings": v}),
        )["strings"]
            .clone()
    };
    let want = json!({"SAVE": "Save", "EDIT": "Edit"});
    for v in [
        json!([[{"save": {"value": "Save"}}], {"Edit": {"value": "Edit"}}]),
        json!([{"key": "save", "value": "Save"}, {"key": "edit", "value": "Edit"}]),
        json!("[{\"save\": {\"value\": \"Save\"}, \"edit\": {\"value\": \"Edit\"}}]"),
        json!([{"save": {"value": "Save"}, "edit": {"value": "Edit"}, "n": {"value": 1}, "none": {}}, 7,
               {"key": "half"}, {"key": 1, "value": "x"}, "not json", null]),
    ] {
        assert_eq!(strings(v.clone()), want, "{v}");
    }
    // A reasoning's own strings: the same, less the pairs.
    let r = reasoning_view(|k| match k {
        "goals" => json!([1]),
        "localizedStrings" => json!([[{"head": {"value": "Reasoned"}, "n": {"value": 1}}], "x"]),
        _ => Value::Null,
    });
    assert_eq!(r["strings"], json!({"HEAD": "Reasoned"}));
}

/// The suggested actions of a list of them.
fn actions(list: Value) -> Vec<Value> {
    suggested_actions(Some(&json!({ "actions": list })))
}

/// A suggested action that can't do anything isn't offered: a reply
/// without a value, an address that isn't a web one, a message for the
/// compose box of another type or without text.
#[test]
fn a_suggested_action_that_does_nothing_is_not_offered() {
    let act =
        |kind: &str, value: Value| actions(json!([{"title": "T", "type": kind, "value": value}]));
    for (kind, value) in [
        ("imBack", Value::Null),
        ("imBack", json!("")),
        ("openUrl", json!("javascript:alert(1)")),
        ("openUrl", json!("file:///etc/passwd")),
        ("Action.Submit", json!("text")),
        (
            "Action.Compose",
            json!({"type": "Other", "data": {"body": {"content": "hi"}}}),
        ),
        (
            "Action.Compose",
            json!({"type": "Teams.chatMessage", "data": {"body": {"content": ""}}}),
        ),
        ("Action.Unknown", json!("x")),
    ] {
        assert_eq!(
            act(kind, value.clone()),
            Vec::<Value>::new(),
            "{kind} {value}"
        );
    }
    assert_eq!(act("imBack", json!({"a": 1}))[0]["text"], "{\"a\":1}");
    assert_eq!(
        act("openUrl", json!("HTTP://a.example"))[0]["url"],
        "HTTP://a.example"
    );
    // Copilot's own statements are counted, also with no value.
    assert_eq!(
        act("Action.ODSL", Value::Null),
        [json!({"title": "T", "kind": "odsl", "statements": [], "value": ""})]
    );
}

/// The actions are read as an object or as its JSON text; a message
/// without a list of them has none.
#[test]
fn suggested_actions_without_a_list_are_none() {
    let one = json!({"actions": [{"title": "Hi", "type": "imBack", "value": "hi"}]});
    assert_eq!(suggested_actions(Some(&json!(one.to_string()))).len(), 1);
    for v in [
        json!({}),
        json!({"actions": "x"}),
        json!("not json"),
        json!(7),
    ] {
        assert!(suggested_actions(Some(&v)).is_empty(), "{v}");
    }
    assert!(suggested_actions(None).is_empty());
}

/// A message for the compose box is offered only when each mention in it
/// is well formed: an id that is a number or its text, and a person.
#[test]
fn a_composed_mention_that_isnt_well_formed_drops_its_action() {
    let compose = |mention: Value| {
        actions(
            json!([{"title": "Ask", "type": "Action.Compose", "value": {"type": "teams.CHATMESSAGE",
            "data": {"body": {"content": "<at id=\"3\">Ann</at>"}, "mentions": [mention]}}}]),
        )
    };
    let user = json!({"user": {"id": "8:orgid:a", "appId": "not used for a person"}});
    for id in [json!(3), json!("3")] {
        let a = compose(json!({"id": id, "mentionText": "Ann", "mentioned": user}));
        assert_eq!(
            a[0]["mentions"],
            json!([{"id": 3, "name": "Ann", "mri": "8:orgid:a", "appId": ""}]),
            "{id}"
        );
    }
    for bad in [
        json!({"id": null, "mentioned": user}),
        json!({"mentioned": user}),
        json!({"id": 3, "mentionText": "Ann"}),
        json!({"id": 3, "mentioned": {"user": {"id": 7}}}),
    ] {
        assert!(compose(bad.clone()).is_empty(), "{bad}");
    }
}

/// A channel meeting's card: its details are read as an object or as JSON
/// text under either spelling, anything else is no card; it repeats when
/// it has a pattern or its kind says so, and is cancelled only when the
/// service says true.
#[test]
fn a_meetings_card_is_read_in_every_form_of_its_details() {
    let info = |extra: Value| {
        let mut v = json!({"startTime": "2026-11-24T18:00:00Z"});
        for (k, x) in extra.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    let card =
        |i: Value| scheduled_meeting(&json!({"meetingTitle": "M", "scheduledMeetingInfo": i}));
    let text = card(json!(info(json!({})).to_string())).expect("JSON text");
    assert_eq!(
        (text.title.as_str(), text.start.as_str(), text.end.as_str()),
        ("M", "2026-11-24T18:00:00+00:00", "")
    );
    for not in [
        json!("not json"),
        json!("[]"),
        json!([1]),
        json!(7),
        Value::Null,
    ] {
        assert_eq!(card(not.clone()), None, "{not}");
    }
    assert_eq!(scheduled_meeting(&json!({"meetingtitle": "M"})), None);
    let recurring = |extra: Value| card(info(extra)).unwrap().recurring;
    for (extra, want) in [
        (json!({"eventRecurrencePattern": {"type": "weekly"}}), true),
        (json!({"eventRecurrencePattern": "weekly"}), true),
        (json!({"eventType": "Occurrence"}), true),
        (json!({"eventType": "Exception"}), true),
        (json!({"eventRecurrencePattern": ""}), false),
        (json!({"eventRecurrencePattern": null}), false),
        (json!({"eventType": "Single"}), false),
    ] {
        assert_eq!(recurring(extra.clone()), want, "{extra}");
    }
    let cancelled = |v: Value| card(info(json!({"isCancelled": v}))).unwrap().cancelled;
    assert!(cancelled(json!(true)) && cancelled(json!("true")));
    assert!(!cancelled(json!(false)) && !cancelled(json!("false")) && !cancelled(Value::Null));
}
