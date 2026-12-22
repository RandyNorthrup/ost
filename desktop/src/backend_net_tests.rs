// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! backend.rs' network helpers (outside the Backend QObject) against the
//! engine's local HTTPS test server (teams_cli::test_support, the
//! `test-support` feature; docs/testing/coverage.md): what each asks of
//! Teams' services and what it makes of the answers. Each test runs on its
//! own thread with its own server (plain `#[tokio::test]`); the engine's
//! process-wide caches are shared, so each test uses its own people and
//! chats.

use crate::backend::*;
use serde_json::json;
use teams_cli::test_support::{ME_OID, MockServer, Reply};

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const UPS: &str = "https://presence.teams.microsoft.com";
const GRAPH: &str = "https://graph.microsoft.com/v1.0";

fn me() -> String {
    format!("8:orgid:{ME_OID}")
}

/// A call log entry as the Calls history reads it.
fn record(direction: &str, state: &str, call_type: &str, start: &str) -> api::CallRecord {
    api::CallRecord {
        direction: direction.into(),
        state: state.into(),
        call_type: call_type.into(),
        start_time: start.into(),
        ..Default::default()
    }
}

fn person(mri: &str, name: &str) -> api::CallParticipant {
    api::CallParticipant {
        mri: mri.into(),
        name: name.into(),
        ..Default::default()
    }
}

/// The Calls history fills in what the logs leave out, as Teams does:
/// names from the directory (once per person and session), a group call's
/// chat topic and whether you're still in it, and which missed calls are
/// still unread in Activity.
#[tokio::test]
async fn call_history_gets_names_chat_topics_and_unread_missed_calls() {
    let server = MockServer::start();
    let client = server.sign_in();
    let ann = "8:orgid:0e1a0000-0000-4000-8000-00000000a001";
    let bo = "8:orgid:0e1a0000-0000-4000-8000-00000000b002";
    let cy = "8:orgid:0e1a0000-0000-4000-8000-00000000c003";
    server.on("GET", &format!("{GRAPH}/users/"), move |r| {
        let (name, given) = if r.url.contains("a001") {
            ("Ann Able", "Ann")
        } else if r.url.contains("b002") {
            ("Bo Directory", "Bo")
        } else if r.url.contains("c003") {
            ("Cy Cole", "Cy")
        } else {
            return Reply::status(404);
        };
        Reply::json(200, json!({ "displayName": name, "givenName": given }))
    });
    let crew = "19:enrich-crew@thread.v2";
    let gone = "19:enrich-gone@thread.v2";
    let me_lower = me();
    server.on(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations/"),
        move |r| {
            if r.url.contains("notifications") {
                // Activity: the first missed call is still unread, a read
                // one and other kinds don't count.
                let act = |kind: &str, at: &str| {
                    json!({"activityType": "call", "activitySubtype": kind,
                           "sourceUserImDisplayName": "Ann", "activityTimestamp": at})
                    .to_string()
                };
                Reply::json(
                    200,
                    json!({"messages": [
                        {"id": "act-1", "properties": {"activity": act("missedCall", "2026-11-01T09:00:00Z"), "isread": false}},
                        {"id": "act-2", "properties": {"activity": act("missedCall", "2026-11-02T09:00:00Z"), "isread": true}},
                    ]}),
                )
            } else if r.url.contains("enrich-crew") {
                Reply::json(200, json!({"threadProperties": {"topic": "Design crew"}}))
            } else if r.url.contains("enrich-gone") {
                Reply::json(200, json!({"threadProperties": {"topic": "Old crew"}}))
            } else {
                Reply::status(404)
            }
        },
    );
    server.on("GET", &format!("{CHAT_SVC}/v1/threads/"), move |r| {
        if r.url.contains("enrich-crew") {
            Reply::json(
                200,
                json!({"members": [{"id": me_lower}, {"id": "8:orgid:other"}], "properties": {}}),
            )
        } else {
            // The other chat's roster can't be read (throttled).
            Reply::status(500)
        }
    });

    let missed = {
        let mut c = record("incoming", "Missed", "twoParty", "2026-11-01T09:00:00Z");
        c.peer_mri = ann.into();
        c
    };
    let read_missed = {
        let mut c = record("incoming", "missed", "twoParty", "2026-11-02T09:00:00Z");
        c.peer_mri = ann.into();
        c
    };
    let group = {
        let mut c = record("outgoing", "accepted", "multiParty", "2026-11-03T09:00:00Z");
        c.thread_id = crew.into();
        c.is_group = true;
        // Bo's name comes with the log; Cy's from the directory.
        c.participants = vec![person(bo, "Bo"), person(cy, "")];
        c
    };
    let old_group = {
        let mut c = record("outgoing", "accepted", "multiParty", "2026-11-04T09:00:00Z");
        c.thread_id = gone.into();
        c.originator_mri = ann.into();
        c
    };
    let mut calls = vec![missed, read_missed, group, old_group];
    enrich_calls(&client, &mut calls).await;

    assert_eq!(calls[0].peer_name, "Ann Able");
    assert!(calls[0].unread, "its missedCall activity is unread");
    assert_eq!(calls[0].activity_id, "act-1");
    assert!(!calls[1].unread, "its activity was read");
    assert!(calls[1].activity_id.is_empty());

    let p = &calls[2].participants;
    assert_eq!(p[0].name, "Bo", "the log's name wins");
    assert_eq!(p[0].given, "Bo", "a group call's given names");
    assert_eq!(p[1].name, "Cy Cole");
    assert_eq!(p[1].given, "Cy");
    assert_eq!(calls[2].title, "Design crew");
    assert!(calls[2].member, "we're in its roster");
    assert_eq!(calls[3].title, "Old crew");
    assert!(calls[3].member, "an unread roster counts as in it");
    assert_eq!(calls[3].originator_name, "Ann Able");

    // Everyone is looked up once per session.
    let graph = server.requests_to(&format!("{GRAPH}/users/")).len();
    assert_eq!(graph, 3, "Ann, Bo and Cy, once each");
    let mut again = vec![{
        let mut c = record("incoming", "missed", "twoParty", "2026-11-05T09:00:00Z");
        c.peer_mri = ann.into();
        c
    }];
    enrich_calls(&client, &mut again).await;
    assert_eq!(again[0].peer_name, "Ann Able");
    assert_eq!(server.requests_to(&format!("{GRAPH}/users/")).len(), graph);
    assert!(
        server
            .requests_to(&format!("{GRAPH}/users/"))
            .iter()
            .all(|r| {
                r.header("authorization") == Some("Bearer test-graph")
                    && r.query("$select").as_deref() == Some("displayName,givenName")
            })
    );
}

/// Without Activity the history keeps its names and topics and marks
/// nothing unread; a person who isn't a work account isn't looked up.
#[tokio::test]
async fn call_history_without_activity_marks_nothing_unread() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{GRAPH}/users/"),
        200,
        json!({"displayName": "Nobody"}),
    );
    server.json(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations/"),
        500,
        json!({}),
    );
    let mut c = record("incoming", "missed", "twoParty", "2026-11-06T09:00:00Z");
    c.peer_mri = "28:some-bot".into();
    c.peer_name = String::new();
    let mut calls = vec![c];
    enrich_calls(&client, &mut calls).await;
    assert!(!calls[0].unread);
    assert!(calls[0].peer_name.is_empty());
    assert!(server.requests_to(&format!("{GRAPH}/users/")).is_empty());
}

/// Cast's room list: each room with its presence, remembered for the
/// rooms' names and statuses shown later.
#[tokio::test]
async fn rooms_come_with_their_presence() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.on("POST", &format!("{UPS}/v1/presence/getpresence/"), |r| {
        let asked = r.json();
        Reply::json(
            200,
            json!(
                asked
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|m| m["mri"] == "8:orgid:room-net-1")
                    .map(|m| json!({"mri": m["mri"], "presence": {"availability": "Busy", "activity": "InAMeeting"}}))
                    .collect::<Vec<_>>()
            ),
        )
    });
    let rooms = vec![
        (
            "8:orgid:room-net-1".to_string(),
            "Room One".to_string(),
            "one@x.test".to_string(),
        ),
        (
            "8:orgid:room-net-2".to_string(),
            "Room Two".to_string(),
            "two@x.test".to_string(),
        ),
    ];
    let out: serde_json::Value = serde_json::from_str(&rooms_json(&client, rooms).await).unwrap();
    assert_eq!(
        out,
        json!([
            {"mri": "8:orgid:room-net-1", "name": "Room One", "email": "one@x.test", "status": "Busy"},
            {"mri": "8:orgid:room-net-2", "name": "Room Two", "email": "two@x.test", "status": ""},
        ])
    );
    let kept = ROOM_NAMES
        .lock()
        .unwrap()
        .get("8:orgid:room-net-1")
        .cloned();
    assert_eq!(kept, Some(("Room One".to_string(), "Busy".to_string())));
    let asked = server.requests_to(&format!("{UPS}/v1/presence/getpresence/"));
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].json(),
        json!([{"mri": "8:orgid:room-net-1"}, {"mri": "8:orgid:room-net-2"}])
    );
}

/// A federated person's profile card (another organization's user): their
/// short profile and presence; the first phone number is shown.
#[tokio::test]
async fn a_federated_persons_card_shows_profile_and_presence() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let them = "8:orgid:0e1a0000-0000-4000-8000-0000000cad01";
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({"value": [{"mri": them, "displayName": "Fen Federated", "email": "fen@fabrikam.test",
                          "phones": [{"number": "+1 555 0100"}, {"number": "+1 555 0101"}],
                          "type": "Federated"}]}),
    );
    server.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        200,
        json!([{"mri": them, "presence": {"availability": "Away", "activity": "Away",
                "note": {"message": "back soon"}}}]),
    );
    let card = tfl_profile_card(&client, them).await.unwrap();
    assert_eq!(card["mri"], them);
    assert_eq!(card["id"], "0e1a0000-0000-4000-8000-0000000cad01");
    assert_eq!(card["tfl"], true);
    assert_eq!(card["displayName"], "Fen Federated");
    assert_eq!(card["mail"], "fen@fabrikam.test");
    assert_eq!(card["phone"], "+1 555 0100");
    assert_eq!(card["federated"], true);
    assert_eq!(card["presence"]["availability"], "Away");
    assert_eq!(card["presence"]["note"], "back soon");
    // A work account's card doesn't offer Block contact.
    assert!(card.get("blocked").is_none());
    assert!(card.get("contact").is_none());

    // The profile service failing fails the card.
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        500,
        json!({}),
    );
    server.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        200,
        json!([]),
    );
    assert!(tfl_profile_card(&client, them).await.is_err());
}

/// A Teams free person's card from a work account: their Teams free
/// profile (an address they keep private isn't shown); presence that
/// can't be read is left out; a profile that can't be read leaves the
/// card blank rather than failing it.
#[tokio::test]
async fn a_teams_free_persons_card_keeps_a_private_address_private() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let them = "8:live:.cid.0000000000cad002";
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchTflProfiles"),
        200,
        json!({"resolvedUsers": [{"mri": them, "displayName": "Pia Free",
            "emailsInfo": [{"address": "pia@outlook.test", "visibility": "Private"}]}]}),
    );
    server.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        500,
        json!({}),
    );
    let card = tfl_profile_card(&client, them).await.unwrap();
    assert_eq!(card["displayName"], "Pia Free");
    assert_eq!(card["mail"], "", "a private address isn't shown");
    assert_eq!(card["phone"], "");
    assert_eq!(card["federated"], false);
    assert!(card.get("presence").is_none(), "no presence read");

    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchTflProfiles"),
        500,
        json!({}),
    );
    server.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        200,
        json!([]),
    );
    let unknown = "8:live:.cid.0000000000cad003";
    let card = tfl_profile_card(&client, unknown).await.unwrap();
    assert_eq!(card["displayName"], "");
    assert_eq!(card["mri"], unknown);
}

/// Answers the chat service's thread reads (`/v1/threads/{id}`: its
/// properties and roster) for the threads named in `threads`, and 500 for
/// any other.
fn threads(server: &MockServer, threads: Vec<(&'static str, serde_json::Value)>) {
    server.on("GET", &format!("{CHAT_SVC}/v1/threads/"), move |r| {
        threads
            .iter()
            .find(|(key, _)| r.url.contains(key))
            .map(|(_, v)| Reply::json(200, v.clone()))
            .unwrap_or_else(|| Reply::status(500))
    });
}

/// A room's incoming call is titled as Teams Rooms titles it: the caller
/// for a 1:1 call, "Call with" a group chat's topic, the meeting in a
/// channel, and a group chat without a topic by its other members.
#[tokio::test]
async fn a_rooms_call_is_titled_from_its_chat() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let me = me();
    threads(
        &server,
        vec![
            (
                "room-title-crew",
                json!({"properties": {"threadType": "chat", "topic": "Crew"}}),
            ),
            (
                "room-title-huddle",
                json!({"properties": {"threadType": "chat", "topic": "Standup",
                                      "conversationType": "huddleGroupCall"}}),
            ),
            (
                "room-title-channel",
                json!({"properties": {"threadType": "space", "topic": "Design"}}),
            ),
            (
                "room-title-group",
                json!({"properties": {"threadType": "chat"},
                       "members": [{"id": me}, {"id": "8:orgid:0e1a0000-0000-4000-8000-0000000d0b01"},
                                   {"id": "8:orgid:0e1a0000-0000-4000-8000-0000000d0b02"}]}),
            ),
        ],
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({"value": [
            {"mri": "8:orgid:0e1a0000-0000-4000-8000-0000000d0b01", "displayName": "Bea Bright"},
            {"mri": "8:orgid:0e1a0000-0000-4000-8000-0000000d0b02", "displayName": "Al Avery"},
            {"mri": me, "displayName": "Test User"},
        ]}),
    );
    let ann = "8:orgid:0e1a0000-0000-4000-8000-0000000d0a00";
    // A 1:1 call (no chat, or not a chat thread): the caller.
    assert_eq!(room_call_title(None, "Ann Able", ann).await.0, "Ann Able");
    assert_eq!(
        room_call_title(Some("48:calllogs"), "Ann Able", ann)
            .await
            .0,
        "Ann Able"
    );
    let (title, meeting) =
        room_call_title(Some("19:room-title-crew@thread.v2"), "Ann Able", ann).await;
    assert_eq!(title, "Call with Crew");
    assert!(meeting.is_none());
    assert_eq!(
        room_call_title(Some("19:room-title-huddle@thread.v2"), "Ann Able", ann)
            .await
            .0,
        "Meeting in Standup"
    );
    assert_eq!(
        room_call_title(Some("19:room-title-channel@thread.tacv2"), "Ann Able", ann)
            .await
            .0,
        "Meeting in \"Design\""
    );
    // Its other members, sorted, without us.
    assert_eq!(
        room_call_title(Some("19:room-title-group@thread.v2"), "Ann Able", ann)
            .await
            .0,
        "Al Avery, Bea Bright"
    );
    // The chat can't be read: the caller, as for a 1:1 call.
    assert_eq!(
        room_call_title(Some("19:room-title-unread@thread.v2"), "Ann Able", ann)
            .await
            .0,
        "Ann Able"
    );
}

/// Share to: a chat picked is used as it is; one person is their 1:1
/// chat; several people (and phone numbers) are the group chat with
/// exactly them and us when there is one, else a new one.
#[tokio::test]
async fn share_targets_become_a_conversation() {
    let server = MockServer::start();
    let client = server.sign_in();
    let a = "0e1a0000-0000-4000-8000-0000000e0a01";
    let b = "0e1a0000-0000-4000-8000-0000000e0b02";
    let me = me();
    let me_member = me.clone();
    server.on("GET", &format!("{CHAT_SVC}/v1/threads/"), move |r| {
        if r.url.contains("share-other") {
            Reply::json(
                200,
                json!({"members": [{"id": me_member}, {"id": format!("8:orgid:{a}")}]}),
            )
        } else if r.url.contains("share-ab") {
            Reply::json(
                200,
                json!({"members": [{"id": format!("8:orgid:{b}")}, {"id": me_member},
                                   {"id": format!("8:orgid:{a}")}]}),
            )
        } else if r.url.contains("unq.gbl.spaces") {
            // The 1:1 chat exists already.
            Reply::json(200, json!({"members": []}))
        } else {
            Reply::status(404)
        }
    });
    server.json(
        "POST",
        &format!("{CHAT_SVC}/v1/threads"),
        201,
        json!({"id": "19:share-new@thread.v2"}),
    );

    let chat = json!({"kind": "chat", "id": "19:share-picked@thread.v2"});
    assert_eq!(
        picked_conversation(&client, &[chat], &[]).await.unwrap(),
        "19:share-picked@thread.v2"
    );
    assert!(server.requests().is_empty(), "a chat is used as it is");

    let err = picked_conversation(&client, &[json!({"kind": "nothing"})], &[])
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "Nobody to send to");

    let one = picked_conversation(&client, &[json!({"kind": "person", "oid": a})], &[])
        .await
        .unwrap();
    assert_eq!(one, api::directory::one_on_one_chat_id(ME_OID, a));

    let two = [
        json!({"kind": "person", "oid": a}),
        json!({"kind": "person", "oid": b}),
    ];
    let groups = [
        "19:share-other@thread.v2".to_string(),
        "19:share-ab@thread.v2".to_string(),
    ];
    assert_eq!(
        picked_conversation(&client, &two, &groups).await.unwrap(),
        "19:share-ab@thread.v2",
        "the group chat with exactly them and us"
    );
    assert!(
        server
            .requests_to(&format!("{CHAT_SVC}/v1/threads"))
            .iter()
            .all(|r| r.method == "GET")
    );

    // With a phone number too, no chat matches: a new group chat with all
    // of them.
    let with_phone = [
        json!({"kind": "person", "oid": a}),
        json!({"kind": "phone", "mri": "4:+15550100"}),
    ];
    assert_eq!(
        picked_conversation(&client, &with_phone, &groups)
            .await
            .unwrap(),
        "19:share-new@thread.v2"
    );
    let created: Vec<_> = server
        .requests_to(&format!("{CHAT_SVC}/v1/threads"))
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect();
    assert_eq!(created.len(), 1);
    let ids: Vec<String> = created[0].json()["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_string())
        .collect();
    for want in [
        "4:+15550100".to_string(),
        format!("8:orgid:{a}"),
        me.to_ascii_lowercase(),
    ] {
        assert!(ids.contains(&want), "{want} in {ids:?}");
    }
}

/// A group chat notification's sender is named as Teams names them: the
/// given name when the display name starts with it; read once.
#[tokio::test]
async fn a_senders_short_name_is_read_once() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let dana = "8:orgid:0e1a0000-0000-4000-8000-0000000fda01";
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({"value": [{"mri": dana, "displayName": "Dana Doe", "givenName": "Dana", "surname": "Doe"}]}),
    );
    // (Japanese names people by their surname.)
    let short = if app_locale().eq_ignore_ascii_case("ja-JP") {
        "Doe"
    } else {
        "Dana"
    };
    assert_eq!(sender_short_name(dana, "D. Doe").await, short);
    assert_eq!(sender_short_name(dana, "D. Doe").await, short);
    assert_eq!(
        server
            .requests_to(&format!("{MT}/beta/users/fetchShortProfile"))
            .len(),
        1
    );
    // Not found: the name the message gave (a server of its own, so the
    // record above isn't the answer).
    let nobody = "8:orgid:0e1a0000-0000-4000-8000-0000000fda02";
    let server2 = MockServer::start();
    server2.sign_in();
    server2.mint_tokens();
    server2.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        500,
        json!({}),
    );
    assert_eq!(
        sender_short_name(nobody, "Nobody Known").await,
        "Nobody Known"
    );
}

/// A chat's people flyout: its members with their presence.
#[tokio::test]
async fn chat_members_come_with_their_presence() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let me = me();
    let eve = "8:orgid:0e1a0000-0000-4000-8000-00000010e001";
    threads(
        &server,
        vec![(
            "members-presence",
            json!({"members": [{"id": me}, {"id": eve}], "properties": {}}),
        )],
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({"value": [{"mri": eve, "displayName": "Eve Early", "email": "eve@x.test"},
                         {"mri": me, "displayName": "Test User"}]}),
    );
    server.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        200,
        json!([{"mri": eve, "presence": {"availability": "DoNotDisturb", "activity": "Presenting"}}]),
    );
    let list: serde_json::Value = serde_json::from_str(
        &members_with_presence("19:members-presence@thread.v2")
            .await
            .unwrap(),
    )
    .unwrap();
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 2);
    let eve_row = list.iter().find(|m| m["mri"] == eve).unwrap();
    assert_eq!(eve_row["name"], "Eve Early");
    assert_eq!(eve_row["mail"], "eve@x.test");
    assert_eq!(eve_row["presence"], "DoNotDisturb");
    let me_row = list.iter().find(|m| m["me"] == true).unwrap();
    assert!(
        me_row.get("presence").is_none(),
        "no presence answered for us"
    );

    // The roster can't be read: an error, not an empty list.
    assert!(
        members_with_presence("19:members-unknown@thread.v2")
            .await
            .is_err()
    );
}

const BREAKOUT: &str = "https://teams.microsoft.com/api/mt/amer/beta/breakoutRoom/";

/// The breakout rooms' service with two rooms (Room 1 with someone in it,
/// so open) and its settings.
fn breakout_server() -> (MockServer, api::breakout_rooms::Coords) {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let tenant = teams_cli::test_support::TENANT;
    let room = |n: u32, people: usize| {
        json!({
            "roomName": format!("Room {n}"),
            "threadId": format!("19_meeting_BR{n}@thread.v2"),
            "participants": (0..people).map(|i| json!({"mri": format!("8:orgid:{i}")})).collect::<Vec<_>>(),
            "meetingJoinUrl": format!("https://teams.microsoft.com/l/meetup-join/br{n}"),
            "meetingUpdateUrl": format!("https://api.scheduler.teams.microsoft.com/teams/br{n}"),
        })
    };
    server.json(
        "GET",
        &format!("{BREAKOUT}bulk/"),
        200,
        json!({"tenantId": tenant, "organizerId": ME_OID,
               "breakoutRoomMeetings": [room(1, 1), room(2, 0)]}),
    );
    server.json(
        "GET",
        &format!("{BREAKOUT}settings/"),
        200,
        json!({"allowUsersToSelectBreakoutRoom": true,
               "extensionData": {"allowJoinBackToMainMeeting": "true"}}),
    );
    for method in ["POST", "PUT", "DELETE"] {
        server.json(method, BREAKOUT, 200, json!({}));
    }
    let main = api::breakout_rooms::Coords::new(tenant, ME_OID, "19:meeting_BRMAIN@thread.v2", "0")
        .unwrap();
    (server, main)
}

/// Every breakout action ends with the rooms and their settings as the
/// service has them now.
#[tokio::test]
async fn breakout_actions_answer_with_the_rooms_as_they_are() {
    let (server, main) = breakout_server();
    let v = breakout_run_at("refresh", &json!({}), &main, "")
        .await
        .unwrap();
    assert_eq!(v["loaded"], true);
    assert_eq!(v["warnings"], json!([]));
    let rooms = v["rooms"].as_array().unwrap();
    assert_eq!(rooms.len(), 2);
    assert_eq!(rooms[0]["name"], "Room 1");
    assert_eq!(rooms[0]["thread"], "19:meeting_BR1@thread.v2");
    assert_eq!(
        rooms[0]["join_url"],
        "https://teams.microsoft.com/l/meetup-join/br1"
    );
    assert_eq!(rooms[0]["open"], true);
    assert_eq!(rooms[1]["open"], false);
    assert_eq!(v["settings"]["allow_select"], true);
    assert_eq!(v["settings"]["allow_return"], true);
    // Only reads.
    assert!(
        server
            .requests()
            .iter()
            .all(|r| r.method == "GET" || r.url.starts_with("https://login.microsoftonline.com/"))
    );
}

/// Open the rooms picked (none named: all of them), with everyone's count
/// and the meeting's version.
#[tokio::test]
async fn breakout_rooms_open_and_close_by_thread() {
    let (server, main) = breakout_server();
    breakout_run_at(
        "open",
        &json!({"threads": ["19:meeting_BR2@thread.v2"], "total": 4}),
        &main,
        "me_v1",
    )
    .await
    .unwrap();
    let open = server.requests_to(&format!("{BREAKOUT}open/"));
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].method, "POST");
    assert_eq!(open[0].query("newVersion").as_deref(), Some("me_v1"));
    let body = open[0].json();
    assert_eq!(body["totalParticipantCount"], 4);
    let rooms = body["rooms"].as_array().unwrap();
    assert_eq!(rooms.len(), 1, "only the room picked: {body}");
    assert!(rooms[0].to_string().contains("BR2"), "{body}");

    breakout_run_at("close", &json!({}), &main, "")
        .await
        .unwrap();
    let close = server.requests_to(&format!("{BREAKOUT}close/"));
    assert_eq!(close[0].json()["rooms"].as_array().unwrap().len(), 2);
    assert_eq!(close[0].query("newVersion"), None);

    let err = breakout_run_at(
        "open",
        &json!({"threads": ["19:meeting_NONE@thread.v2"]}),
        &main,
        "",
    )
    .await
    .unwrap_err();
    assert_eq!(err.to_string(), "No rooms");
}

#[tokio::test]
async fn breakout_rooms_are_added_renamed_announced_and_set() {
    let (server, main) = breakout_server();
    breakout_run_at("add", &json!({"name": "Extra"}), &main, "v2")
        .await
        .unwrap();
    let add = server.requests_to(&format!("{BREAKOUT}add/"));
    assert_eq!(add[0].json()["name"], "Extra");
    assert_eq!(add[0].query("newVersion").as_deref(), Some("v2"));

    breakout_run_at(
        "announce",
        &json!({"message": "Five minutes left"}),
        &main,
        "",
    )
    .await
    .unwrap();
    let said = server.requests_to(&format!("{BREAKOUT}announce/"))[0].json();
    assert_eq!(said["message"], "Five minutes left");
    assert_eq!(
        said["roomThreadIds"],
        json!(["19:meeting_BR1@thread.v2", "19:meeting_BR2@thread.v2"])
    );

    breakout_run_at(
        "settings",
        &json!({"allow_select": true, "room_duration": 10}),
        &main,
        "v3",
    )
    .await
    .unwrap();
    let set = server.requests_to(&format!("{BREAKOUT}settings/"));
    let put: Vec<_> = set.iter().filter(|r| r.method == "PUT").collect();
    assert_eq!(put.len(), 1);
    assert_eq!(put[0].query("newVersion").as_deref(), Some("v3"));

    let err = breakout_run_at(
        "rename",
        &json!({"thread": "19:meeting_NONE@thread.v2", "name": "X"}),
        &main,
        "",
    )
    .await
    .unwrap_err();
    assert_eq!(err.to_string(), "No such room");
    let err = breakout_run_at("create", &json!({"rooms": []}), &main, "")
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "No rooms to create");
    let err = breakout_run_at("dance", &json!({}), &main, "")
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "Unknown breakout action dance");
    // A CSV that isn't a CSV file is refused before anything is read.
    let err = breakout_run_at(
        "import_csv",
        &json!({"path": "file:///tmp/rooms.txt"}),
        &main,
        "",
    )
    .await
    .unwrap_err();
    assert!(err.to_string().starts_with("We couldn't import this file."));
}

/// The meeting options' people pickers name everyone they offer (the
/// organizer too, with their sign-in name).
#[tokio::test]
async fn meeting_option_pickers_name_their_people() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let org = "0e1a0000-0000-4000-8000-0000001105a1";
    let org_mri = format!("8:orgid:{org}");
    let inv = "8:orgid:0e1a0000-0000-4000-8000-0000001105b2";
    let picked = "8:orgid:0e1a0000-0000-4000-8000-0000001105c3";
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({"value": [
            {"mri": org_mri, "displayName": "Olga Organizer", "userPrincipalName": "olga@x.test"},
            {"mri": inv, "displayName": "Ian Invitee"},
            {"mri": picked, "displayName": ""},
        ]}),
    );
    let o = api::meeting_options::MeetingOptions {
        invitees: vec![json!({"mri": inv}), json!({"upn": "no-mri@x.test"})],
        options: vec![json!({"selectedPeople": [{"mri": picked}, {"mri": inv}]})],
        ..Default::default()
    };
    let (names, organizer) = picker_people(&o, "tenant-1", org).await;
    assert_eq!(names[&org_mri], "Olga Organizer");
    assert_eq!(names[inv], "Ian Invitee");
    assert!(names.get(picked).is_none(), "no name to show");
    assert_eq!(organizer["mri"], org_mri);
    assert_eq!(organizer["objectId"], org);
    assert_eq!(organizer["tenantId"], "tenant-1");
    assert_eq!(organizer["upn"], "olga@x.test");
    // Each person asked for once.
    let asked = server.requests_to(&format!("{MT}/beta/users/fetchShortProfile"))[0].json();
    let mut asked: Vec<String> = serde_json::from_value(asked).unwrap();
    asked.sort();
    let mut want = vec![org_mri.clone(), inv.to_string(), picked.to_string()];
    want.sort();
    assert_eq!(asked, want);
}

/// Search suggestions name the Teams free people the service left
/// unnamed (named only by their MRI, or not at all), from their Teams
/// free profiles; work people aren't looked up.
#[tokio::test]
async fn suggestions_name_their_teams_free_people() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let free = "8:live:.cid.5u99e5710a5e0001";
    let free2 = "8:live:.cid.5u99e5710a5e0002";
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchTflProfiles"),
        200,
        json!({"resolvedUsers": [
            {"mri": free, "displayName": "  Fay Free  "},
            {"mri": free2, "displayName": " "},
        ]}),
    );
    let reply = json!({"Groups": [{"Suggestions": [
        {"ToPreview": [{"DisplayName": "", "MRI": free}]},
        {"ChatMembers": [{"DisplayName": free2, "MRI": free2},
                         {"DisplayName": "", "MRI": "8:orgid:0e1a0000-0000-4000-8000-0000001207a1"}]},
        {"MatchingMembers": [{"DisplayName": "Named Already", "MRI": "8:live:.cid.5u99e5710a5e0003"}]},
    ]}]});
    let names = suggest_names(&client, &reply).await;
    assert_eq!(names.get(free).map(String::as_str), Some("Fay Free"));
    assert!(!names.contains_key(free2), "a blank name isn't one");
    assert_eq!(names.len(), 1);
    let asked = server.requests_to(&format!("{MT}/beta/users/fetchTflProfiles"));
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].json(), json!({"mris": [free, free2]}));

    // Nobody unnamed: nothing asked.
    let named = json!({"Groups": [{"Suggestions": [{"ToPreview": [{"DisplayName": "Al", "MRI": "8:orgid:x"}]}]}]});
    assert!(suggest_names(&client, &named).await.is_empty());
    assert_eq!(
        server
            .requests_to(&format!("{MT}/beta/users/fetchTflProfiles"))
            .len(),
        1
    );
}

const LIVE_MT: &str = "https://teams.live.com/api/mt";

/// A Teams free account (a personal Microsoft account) on Teams free's
/// middle tier.
fn personal() -> teams_cli::config::Config {
    use teams_cli::identity::{AccountIdentity, AccountKind};
    let mut c = teams_cli::test_support::signed_in_config();
    c.set_identity(AccountIdentity {
        kind: AccountKind::Personal,
        mri: "8:live:.cid.0000000000000a01".into(),
        object_id: "00000000-0000-0000-0000-000000000a01".into(),
        tenant_id: None,
        display_name: Some("Pat Personal".into()),
        upn: Some("pat@outlook.test".into()),
    });
    c.set_region_gtms(json!({
        "chatService": "https://teams.live.com/api/chatsvc/consumer",
        "middleTier": LIVE_MT,
    }));
    c
}

/// Teams free's People: your contacts (named from their profiles, with
/// whether you blocked them) and your block list by name; presence that
/// can't be read leaves it empty.
#[tokio::test]
async fn teams_free_people_are_contacts_and_blocked_names() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    let friend = "8:live:.cid.0000000000000b02";
    let blocked = "8:live:.cid.0000000000000c03";
    let offline = "8:tfloffnetwork:email:sam@example.test";
    server.json(
        "GET",
        &format!("{LIVE_MT}/beta/contacts/buddylist"),
        200,
        json!({ "value": [{ "id": "TflContacts", "groupType": "TflContacts", "buddies": [
            { "mri": friend, "displayName": friend },
            { "mri": blocked, "displayName": "Bo Blocked" },
            { "mri": offline, "displayName": "Sam" }
        ] }] }),
    );
    server.json(
        "GET",
        &format!("{LIVE_MT}/beta/userSettings/blocklist"),
        200,
        json!({ "value": [blocked] }),
    );
    server.json(
        "POST",
        &format!("{LIVE_MT}/beta/users/fetchShortProfile"),
        200,
        json!({ "value": [
            { "mri": friend, "displayName": "Fran Friend" },
            { "mri": blocked, "displayName": "Bo Blocked" }
        ] }),
    );
    let v = personal_people_json(&client, "Contacts synced".into())
        .await
        .unwrap();
    assert_eq!(v["personal"], true);
    assert_eq!(v["notice"], "Contacts synced");
    assert!(v["at"].as_i64().unwrap() > 0);
    let contacts = v["contacts"].as_array().unwrap();
    let by = |m: &str| contacts.iter().find(|c| c["mri"] == m).unwrap();
    assert_eq!(by(friend)["name"], "Fran Friend");
    assert_eq!(by(friend)["blocked"], false);
    assert_eq!(by(blocked)["blocked"], true);
    assert_eq!(
        by(offline)["presence"],
        "",
        "no presence for who isn't on Teams"
    );
    assert_eq!(
        v["blocked"],
        json!([{ "mri": blocked, "name": "Bo Blocked" }])
    );

    // A personal account's profile card says whether they're a contact
    // and whether they're blocked (it offers Block contact).
    let card = tfl_profile_card(&client, blocked).await.unwrap();
    assert_eq!(card["displayName"], "Bo Blocked");
    assert_eq!(card["contact"], true);
    assert_eq!(card["blocked"], true);
    let stranger = "8:live:.cid.0000000000000d04";
    let card = tfl_profile_card(&client, stranger).await.unwrap();
    assert_eq!(card["contact"], false);
    assert_eq!(card["blocked"], false);

    // Without the contact list there's nothing to show.
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{LIVE_MT}/beta/contacts/buddylist"),
        500,
        json!({}),
    );
    assert!(personal_people_json(&client, String::new()).await.is_err());
}

/// Issue #671 (Codex on #694): every read a chat's open makes waits out a
/// throttle and asks again, so a chat opened while the chat service asks
/// OST to wait also gets its pins, saved messages and read receipts, not
/// none. (A wait of 50 ms: the chat-service gate holds no other test.)
#[tokio::test]
async fn every_read_of_a_chat_open_asks_again_after_a_throttle() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let server = MockServer::start();
    let client = server.sign_in();
    // (A 1:1 chat: its members come from its id.)
    let chat = "19:aaaaaaaa-0000-4000-8000-000000000694_bbbbbbbb-0000-4000-8000-000000000694@unq.gbl.spaces";
    let seg = "19%3Aaaaaaaaa-0000-4000-8000-000000000694_bbbbbbbb-0000-4000-8000-000000000694%40unq.gbl.spaces";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    // Each read is throttled once, then answered.
    let throttled_once = |prefix: &str, body: serde_json::Value| {
        let asked = AtomicUsize::new(0);
        server.on("GET", prefix, move |_| {
            if asked.fetch_add(1, Ordering::SeqCst) == 0 {
                Reply::json(429, json!({ "errorCode": 429 })).header("Retry-After", "0.05")
            } else {
                Reply::json(200, body.clone())
            }
        });
    };
    let page = format!("{conv}/messages");
    let state = format!("{conv}?");
    let horizons = format!("{thread}/consumptionhorizons");
    let rc = format!("{conv}/rcmetadata");
    let pins = format!("{thread}?");
    throttled_once(&page, json!({ "messages": [], "_metadata": {} }));
    throttled_once(&state, json!({ "id": chat, "properties": {} }));
    throttled_once(
        &horizons,
        json!({ "id": chat, "version": "1", "consumptionhorizons": [] }),
    );
    throttled_once(
        &rc,
        json!({ "rcMetadataList": [{ "rootMessageId": "500", "rcMetadata": { "s": 1 } }] }),
    );
    throttled_once(
        &pins,
        json!({ "properties": { "pinnedItems": "[{\"itemId\":\"501\",\"itemType\":\"Message\"}]" } }),
    );

    let (page_read, state_read, horizon_read, rc_read, pins_read) = open_reads(&client, chat).await;
    assert!(page_read.is_ok(), "{:?}", page_read.err());
    assert!(state_read.is_ok(), "{:?}", state_read.err());
    assert!(horizon_read.is_ok(), "{:?}", horizon_read.err());
    let (saved, _, _, _) = rc_read.unwrap();
    assert!(saved.contains("500"), "{saved:?}");
    assert_eq!(pins_read.unwrap(), vec!["501".to_string()]);
    for prefix in [&page, &state, &horizons, &rc, &pins] {
        assert_eq!(server.requests_to(prefix).len(), 2, "{prefix}");
    }
}

/// TASK-0916: an open asks nothing the service already answered as
/// missing, and reads the conversation once. TASK-0849's ten opens read
/// your drafts list (404: none) and six chats' rcmetadata (404) on every
/// open, a refused chat's read horizons (403) on every open, and the
/// conversation twice per open (its facts and its suggested replies).
/// Teams 26334 read none of them.
#[tokio::test]
async fn an_open_asks_nothing_answered_as_missing_and_reads_the_conversation_once() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chat = "19:open-missing-net0916@thread.v2";
    let seg = "19%3Aopen-missing-net0916%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    let drafts = format!("{CHAT_SVC}/v1/users/ME/drafts");
    server.json(
        "GET",
        &format!("{conv}/messages"),
        200,
        json!({ "messages": [], "_metadata": {} }),
    );
    // (Answered after a moment: the open's readers ask while it's on its
    // way, as in a real open.)
    server.on("GET", &format!("{conv}?"), move |_| {
        std::thread::sleep(std::time::Duration::from_millis(300));
        Reply::json(
            200,
            json!({ "id": "19:open-missing-net0916@thread.v2", "properties": {} }),
        )
    });
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        403,
        json!({ "message": "You don't have access to this" }),
    );
    server.json("GET", &format!("{conv}/rcmetadata"), 404, json!({}));
    server.json(
        "GET",
        &format!("{thread}?"),
        200,
        json!({ "properties": {} }),
    );
    server.json("GET", &drafts, 404, json!({}));
    let cl = &client;
    let open = move || async move {
        let (reads, suggestions, drafts_page) = tokio::join!(
            open_reads(cl, chat),
            teams_cli::api::smart_replies::for_chat(cl, chat),
            teams_cli::api::drafts::page(cl),
        );
        let (page, state, horizons, rc, _) = reads;
        assert!(page.is_ok() && state.is_ok(), "{:?}", state.err());
        // (Refused: no read receipts in this chat, not an error.)
        assert!(horizons.unwrap().is_none());
        assert!(rc.unwrap().0.is_empty());
        assert!(suggestions.unwrap().is_none());
        assert_eq!(drafts_page.unwrap()["drafts"], json!([]));
    };
    open().await;
    open().await;
    // (Reads only: a write's URL begins the same way, "…/rcmetadata/100".)
    let count = |p: &str| server.requests_to(p).len();
    assert_eq!(count(&format!("{conv}/messages")), 2);
    // Once per open: the facts and the suggested replies share it.
    assert_eq!(count(&format!("{conv}?")), 2);
    // Once in all: what answered 404 or 403 isn't asked again.
    assert_eq!(count(&format!("{thread}/consumptionhorizons")), 1);
    assert_eq!(count(&format!("{conv}/rcmetadata?")), 1);
    assert_eq!(count(&format!("{drafts}?")), 1);
    // A draft written here (a scheduled message cancelled) and the chat's
    // reply-chain metadata written (a follow): each is asked for again.
    server.json("DELETE", &format!("{drafts}/1700000000001"), 200, json!({}));
    teams_cli::api::scheduled::cancel(&client, "1700000000001")
        .await
        .unwrap();
    server.json("PUT", &format!("{conv}/rcmetadata/100"), 200, json!({}));
    server.json(
        "PUT",
        &format!("{conv}/messages/100/properties"),
        200,
        json!({}),
    );
    teams_cli::api::msgactions::set_following(&client, chat, "100", true)
        .await
        .unwrap();
    // A push naming the chat: its read horizons too.
    teams_cli::api::missing::changed(teams_cli::api::missing::What::ReadHorizons(chat));
    open().await;
    assert_eq!(count(&format!("{conv}/rcmetadata?")), 2);
    assert_eq!(count(&format!("{drafts}?")), 2);
    assert_eq!(count(&format!("{thread}/consumptionhorizons")), 2);
}

/// A chat's open reads its thread once (TASK-0881, TASK-0849 AC #3): the
/// open round (its pins, and a group chat's members for its read
/// receipts), the members pane, the layout, the meeting and the chat's tabs
/// read it together, and share one request. The open round's other reads are one
/// request each.
#[tokio::test]
async fn a_chat_open_reads_its_thread_once() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chat = "19:open-once-net0881@thread.v2";
    let seg = "19%3Aopen-once-net0881%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    server.json(
        "GET",
        &format!("{conv}/messages"),
        200,
        json!({ "messages": [], "_metadata": {} }),
    );
    server.json(
        "GET",
        &format!("{conv}?"),
        200,
        json!({ "id": chat, "properties": {} }),
    );
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "id": chat, "version": "1", "consumptionhorizons": [] }),
    );
    server.json(
        "GET",
        &format!("{conv}/rcmetadata"),
        200,
        json!({ "rcMetadataList": [] }),
    );
    // (Answered after a moment: every reader asks while it's on its way.)
    server.on("GET", &format!("{thread}?"), |_| {
        std::thread::sleep(std::time::Duration::from_millis(300));
        Reply::json(
            200,
            json!({
                "members": [{ "id": format!("8:orgid:{ME_OID}") }, { "id": "8:orgid:bbbb" }],
                "properties": {
                    "pinnedItems": "[{\"itemId\":\"501\",\"itemType\":\"Message\"}]",
                    "chatModalityType": "threads"
                }
            }),
        )
    });
    let (open, members, layout, meeting, tabs) = tokio::join!(
        open_reads(&client, chat),
        teams_cli::api::thread_member_ids(&client, chat),
        teams_cli::api::messages::thread_modality(&client, chat),
        teams_cli::api::chat_meeting(&client, chat),
        // (The chat's tabs: its thread's properties, TASK-0881's re-measure.)
        teams_cli::api::tab_add::thread_properties(&client, chat),
    );
    let (page, state, horizons, rc, pins) = open;
    assert!(page.is_ok() && state.is_ok() && horizons.is_ok() && rc.is_ok());
    assert_eq!(pins.unwrap(), ["501"]);
    assert_eq!(members.unwrap().len(), 2);
    assert_eq!(layout.unwrap().as_deref(), Some("threads"));
    assert!(meeting.unwrap().is_none());
    assert_eq!(tabs.unwrap()["chatModalityType"], "threads");
    assert_eq!(server.requests_to(&format!("{thread}?")).len(), 1);
    for prefix in [
        format!("{conv}/messages"),
        format!("{conv}?"),
        format!("{thread}/consumptionhorizons"),
        format!("{conv}/rcmetadata"),
    ] {
        assert_eq!(server.requests_to(&prefix).len(), 1, "{prefix}");
    }
}

/// TASK-0917: a chat whose kept copy is current (its row's newest message
/// is the kept timeline's, no push lost or naming it since its last
/// load) opens from it, as Teams opens a chat from
/// its own store: only the read horizons are read. Changed while it wasn't
/// open (the row's newest is another), or named by a push: read in full.
/// The open tests' turn: they share the timelines' test folder and the
/// opens' freshness (TASK-0917).
static KEPT_OPEN_TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test]
async fn an_open_whose_kept_copy_is_current_reads_only_the_read_horizons() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    let _client = server.sign_in();
    let chat = "19:kept-open-net0917@thread.v2";
    let seg = "19%3Akept-open-net0917%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    let message = |id: &str| {
        json!({ "id": id, "messagetype": "RichText/Html", "content": format!("<p>m{id}</p>"),
                "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "Bee",
                "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": id })
    };
    server.json(
        "GET",
        &format!("{conv}/messages"),
        200,
        json!({ "messages": [message("1797800000101"), message("1797800000100")], "_metadata": {} }),
    );
    server.json(
        "GET",
        &format!("{conv}?"),
        200,
        json!({ "id": chat, "properties": {} }),
    );
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "id": chat, "version": "1", "consumptionhorizons": [] }),
    );
    server.json(
        "GET",
        &format!("{conv}/rcmetadata"),
        200,
        json!({ "rcMetadataList": [] }),
    );
    // (With its members: an open from the kept copy reads the horizons
    // with the members kept from the last read, not the thread for them.)
    server.json(
        "GET",
        &format!("{thread}?"),
        200,
        json!({ "members": [{ "id": "8:orgid:bbbb" }, { "id": format!("8:orgid:{ME_OID}") }], "properties": {} }),
    );
    let dir = std::env::temp_dir().join(format!("ost-kept-open-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    *crate::timeline_cache::TEST_DIR.lock().unwrap() = Some(dir.clone());
    // (Reads only: the delete below goes to the messages' address too.)
    let count = |p: &str| {
        server
            .requests_to(p)
            .iter()
            .filter(|r| r.method == "GET")
            .count()
    };
    let pages = || count(&format!("{conv}/messages"));
    let horizons = || count(&format!("{thread}/consumptionhorizons"));
    // (The conversation and saved marks once per full read; the thread once
    // or twice, its pins and its members for the read receipts sharing a
    // read when they meet.)
    let reads = || {
        (
            count(&format!("{conv}?")),
            count(&format!("{conv}/rcmetadata")),
            count(&format!("{thread}?")),
        )
    };
    let full = |before: (usize, usize, usize)| {
        let now = reads();
        now.0 == before.0 + 1 && now.1 == before.1 + 1 && (1..=2).contains(&(now.2 - before.2))
    };
    // (A new start: nothing of this run's kept but the disk's.)
    let new_start = || {
        server_timelines().lock().unwrap().remove(chat);
        open_extras().lock().unwrap().remove(chat);
        older_pages().lock().unwrap().remove(chat);
        newest_seen().lock().unwrap().remove(chat);
        forget_run_loads(chat);
    };
    let newest = Some("1797800000101".to_string());
    let row = |last: Option<String>| RowNow { last, thread: None };
    // The chat list read in this run.
    note_list_read(losses_now());

    // A full read the first time, kept on disk with what an open needs.
    let before = reads();
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!((pages(), horizons()), (1, 1));
    assert!(full(before), "{:?}", reads());
    let after_full = reads();
    let kept_on_disk = || {
        crate::timeline_cache::load_open(chat, &format!("8:orgid:{ME_OID}"))
            .is_some_and(|(_, open)| open.is_some())
    };
    for _ in 0..50 {
        if kept_on_disk() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(kept_on_disk());

    // Again in this run (its own copy, kept current by pushes): only the
    // read horizons. (Its visit takes pushes from then on: the open's
    // select_chat forgot its page time, and the warm open sets it again to
    // when the messages were read; Codex on #824.)
    kept_pages().lock().unwrap().remove(chat);
    let json = load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap()
        .0;
    assert_eq!((pages(), horizons(), reads()), (1, 2, after_full));
    assert!(json.contains("m1797800000101"), "{json}");
    assert!(kept_pages().lock().unwrap().contains_key(chat));
    // The next start: a copy kept on disk without its newest page's
    // syncState (this page gave none) could miss an older message edited
    // or deleted while OST was closed, so it is read in full.
    new_start();
    let before = reads();
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 2);
    assert!(full(before), "{:?}", reads());

    // A newer message while it wasn't open (the row's newest is another):
    // read in full.
    let before = reads();
    load_messages(chat.into(), false, false, row(Some("1797800000102".into())))
        .await
        .unwrap();
    assert_eq!(pages(), 3);
    assert!(full(before), "{:?}", reads());
    // A push named it: read in full, and current again after that read.
    note_chats_pushed(&[chat.to_string()]);
    let before = reads();
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 4);
    assert!(full(before), "{:?}", reads());
    let after_full = reads();
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!((pages(), reads()), (4, after_full));
    // Pushes lost since the copy's load: read in full; that read is current
    // until another loss (no list read needed: the loss every start's first
    // Trouter connect reports came before it, the live check of 2026-12-21).
    note_pushes_lost();
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 5);
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 5);
    note_pushes_lost();
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 6);
    // A write of ours to the chat (a delete here; an edit the same): its
    // reload reads in full, not the copy from before it (Codex on #824).
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 6);
    server.json("DELETE", &format!("{conv}/messages/"), 200, json!({}));
    api::messages::delete_message(&_client, chat, "1797800000100")
        .await
        .unwrap();
    load_messages(chat.into(), false, false, row(newest.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 7);
    load_messages(chat.into(), false, false, row(newest))
        .await
        .unwrap();
    assert_eq!(pages(), 7);

    // A row naming a message no page returns (the 2026-12-21 14:12
    // re-check: 3 of 5 chats): its copy is current while the row still
    // names what it named at the load; a newer one there reads in full.
    let hidden = Some("1797800000150".to_string());
    load_messages(chat.into(), false, false, row(hidden.clone()))
        .await
        .unwrap();
    assert_eq!(pages(), 8);
    load_messages(chat.into(), false, false, row(hidden))
        .await
        .unwrap();
    assert_eq!(pages(), 8);
    load_messages(chat.into(), false, false, row(Some("1797800000160".into())))
        .await
        .unwrap();
    assert_eq!(pages(), 9);

    *crate::timeline_cache::TEST_DIR.lock().unwrap() = None;
    let _ = std::fs::remove_dir_all(&dir);
}

/// TASK-0917, option B: a chat's first open after a start, kept on disk
/// with its newest page's syncState, reads what changed since (the probe of
/// 2026-12-20: new messages, edits, deletes and reactions, each at its
/// latest version) and merges it into the kept copy: no page and no
/// conversation read; the read horizons with the kept members and the saved
/// marks read; the pins kept while the list gives the thread's version they
/// were read at. Read in full when the delta can't say: an error (a
/// syncState the service no longer takes), a full answer, a link to another
/// place, a copy older than a day.
#[tokio::test]
async fn a_first_open_after_a_start_reads_what_changed_since_the_kept_copy() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    let _client = server.sign_in();
    let chat = "19:delta-net0917@thread.v2";
    let seg = "19%3Adelta-net0917%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    // (The service's links name the chat as it is.)
    let delta = |k: &str| {
        format!("{CHAT_SVC}/v1/users/ME/conversations/{chat}/messages?startTime=1&syncState={k}")
    };
    let message = |id: &str, text: &str, props: serde_json::Value| {
        json!({ "id": id, "messagetype": "RichText/Html", "content": text,
                "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "Bee",
                "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": id, "properties": props })
    };
    let (m99, m100, m101) = ("1797800000099", "1797800000100", "1797800000101");
    server.json(
        "GET",
        &format!("{conv}/messages"),
        200,
        json!({ "messages": [message(m101, "<p>one-oh-one</p>", json!({})),
                             message(m100, "<p>one-hundred</p>", json!({})),
                             message(m99, "<p>ninety-nine</p>", json!({}))],
                // (The chat goes back further than the page: a long one.)
                "_metadata": { "syncState": delta("dA"),
                               "backwardLink": format!("{CHAT_SVC}/v1/users/ME/conversations/{chat}/messages?startTime=1&syncState=older0917") } }),
    );
    server.json(
        "GET",
        &format!("{conv}?"),
        200,
        json!({ "id": chat, "properties": {} }),
    );
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "id": chat, "version": "1", "consumptionhorizons": [] }),
    );
    server.json(
        "GET",
        &format!("{conv}/rcmetadata"),
        200,
        json!({ "rcMetadataList": [] }),
    );
    server.json(
        "GET",
        &format!("{thread}?"),
        200,
        json!({ "members": [{ "id": "8:orgid:bbbb" }, { "id": format!("8:orgid:{ME_OID}") }], "properties": {} }),
    );
    // While OST was closed: the oldest kept edited, the newest deleted (its
    // row's newest then is the service's, the deleted one), one older than
    // the kept copy edited (not kept: left out); then nothing; then nothing.
    server.json(
        "GET",
        &delta("dA"),
        200,
        json!({ "messages": [message(m100, "<p>one-hundred, edited</p>", json!({ "edittime": "1797800000150" })),
                             message(m101, "", json!({ "deletetime": "1797800000160" })),
                             message("1797800000001", "<p>long ago, edited</p>", json!({ "edittime": "1797800000170" }))],
                "_metadata": { "syncState": delta("dB") } }),
    );
    server.json(
        "GET",
        &delta("dB"),
        200,
        json!({ "messages": [], "_metadata": { "syncState": delta("dC") } }),
    );
    server.json(
        "GET",
        &delta("dC"),
        200,
        json!({ "messages": [], "_metadata": { "syncState": delta("dD") } }),
    );
    // (One the service no longer takes.)
    server.json("GET", &delta("dD"), 400, json!({ "errorCode": 400 }));
    let dir =
        std::env::temp_dir().join(format!("ost-delta-open-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    *crate::timeline_cache::TEST_DIR.lock().unwrap() = Some(dir.clone());
    let owner = format!("8:orgid:{ME_OID}");
    let count = |p: &str| server.requests_to(p).len();
    // (Pages, conversations, read horizons, saved marks, thread, deltas.)
    let reads = || {
        (
            count(&format!("{conv}/messages")),
            count(&format!("{conv}?")),
            count(&format!("{thread}/consumptionhorizons")),
            count(&format!("{conv}/rcmetadata")),
            count(&format!("{thread}?")),
            count(&format!(
                "{CHAT_SVC}/v1/users/ME/conversations/{chat}/messages"
            )),
        )
    };
    let new_start = || {
        server_timelines().lock().unwrap().remove(chat);
        open_extras().lock().unwrap().remove(chat);
        older_pages().lock().unwrap().remove(chat);
        newest_seen().lock().unwrap().remove(chat);
        forget_run_loads(chat);
    };
    let kept_sync = || {
        crate::timeline_cache::load_open(chat, &owner)
            .and_then(|(_, o)| o)
            .and_then(|o| o["sync"].as_str().map(str::to_string))
    };
    let kept_with = |sync: &'static str| async move {
        for _ in 0..50 {
            if kept_sync().is_some_and(|s| s.ends_with(sync)) {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        false
    };
    let rewrite = |f: &dyn Fn(&mut serde_json::Value)| {
        let (timeline, open) = crate::timeline_cache::load_open(chat, &owner).unwrap();
        let mut open = open.unwrap();
        f(&mut open);
        crate::timeline_cache::save_open(
            crate::timeline_cache::generation(),
            crate::timeline_cache::snapshot(),
            chat,
            &owner,
            &timeline,
            Some(open),
        );
    };
    let row = |last: &str, thread: &str| RowNow {
        last: Some(last.into()),
        thread: Some(thread.into()),
    };
    let open = |r: RowNow| load_messages(chat.into(), false, false, r);
    note_list_read(losses_now());

    // The first read, in full: kept on disk with its syncState and the
    // thread's version.
    open(row(m101, "5/7")).await.unwrap();
    assert_eq!(reads().0, 1);
    assert!(kept_with("syncState=dA").await, "{:?}", kept_sync());

    // The next start: what changed since, and no page read, nor the thread
    // (its version the same); the conversation read with the delta (in the
    // app, one read with the open's own). The copy on disk shown first, as
    // an open does, doesn't count as loaded in this run (Codex on #824).
    new_start();
    let preview = crate::timeline_cache::load(chat, &owner).unwrap();
    server_timelines()
        .lock()
        .unwrap()
        .insert(chat.to_string(), preview);
    let before = reads();
    let (json, last, _) = open(row(m101, "5/7")).await.unwrap();
    let after = reads();
    assert_eq!((after.0, after.4), (before.0, before.4), "{after:?}");
    assert_eq!(
        (
            after.1 - before.1,
            after.2 - before.2,
            after.3 - before.3,
            after.5 - before.5
        ),
        (1, 1, 1, 1)
    );
    assert!(json.contains("one-hundred, edited"), "{json}");
    assert!(json.contains("ninety-nine"), "{json}");
    assert!(!json.contains("one-oh-one"), "{json}");
    assert!(!json.contains("long ago"), "{json}");
    // (Its newest now the one before the deleted one: what the pane marks
    // read up to.)
    assert_eq!(last.map(|(id, _)| id).as_deref(), Some(m100));
    assert!(kept_with("syncState=dB").await, "{:?}", kept_sync());
    // ... and again in this run, from this run's copy, though the row still
    // names the deleted message (the service's last message).
    let before = reads();
    open(row(m101, "5/7")).await.unwrap();
    let after = reads();
    assert_eq!(
        (after.0, after.1, after.3, after.4, after.5),
        (before.0, before.1, before.3, before.4, before.5)
    );

    // The start after: the merged copy, kept, opens with the next delta
    // (nothing changed): still without the deleted one.
    new_start();
    let before = reads();
    let (json, _, _) = open(row(m101, "5/7")).await.unwrap();
    assert_eq!(reads().5 - before.5, 1);
    assert_eq!(reads().0, before.0);
    assert!(
        json.contains("one-hundred, edited") && !json.contains("one-oh-one"),
        "{json}"
    );
    assert!(kept_with("syncState=dC").await, "{:?}", kept_sync());
    // ... and again in that run: the deleted newest one the row names was
    // kept with the copy, so it's current (Codex on #824).
    let before = reads();
    open(row(m101, "5/7")).await.unwrap();
    let after = reads();
    assert_eq!((after.0, after.5), (before.0, before.5), "{after:?}");

    // The thread changed (pinned, members) while closed: its pins and
    // members read, the messages still from the delta.
    new_start();
    let before = reads();
    open(row(m101, "6/7")).await.unwrap();
    let after = reads();
    assert_eq!((after.0, after.5 - before.5), (before.0, 1));
    assert!((1..=2).contains(&(after.4 - before.4)), "{after:?}");
    assert!(kept_with("syncState=dD").await, "{:?}", kept_sync());

    // A push named the chat since the start (a pin or a member change on
    // its way to the list): its pins and members read though the list's
    // version is the kept one (Codex on #824).
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    rewrite(&|o| o["sync"] = json!(delta("dC")));
    new_start();
    note_chats_pushed(&[chat.to_string()]);
    let before = reads();
    open(row(m101, "6/7")).await.unwrap();
    let after = reads();
    assert_eq!((after.0, after.5 - before.5), (before.0, 1));
    assert!((1..=2).contains(&(after.4 - before.4)), "{after:?}");
    assert!(kept_with("syncState=dD").await, "{:?}", kept_sync());

    // The history removed on another device while closed (the
    // conversation's clearHistoryTime; no message says it): what came
    // before isn't shown (Codex on #824).
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    rewrite(&|o| o["sync"] = json!(delta("dC")));
    server.json(
        "GET",
        &format!("{conv}?"),
        200,
        json!({ "id": chat, "properties": { "clearHistoryTime": m99 } }),
    );
    new_start();
    let (json, _, _) = open(row(m101, "6/7")).await.unwrap();
    assert!(json.contains("one-hundred, edited"), "{json}");
    assert!(!json.contains("ninety-nine"), "{json}");
    server.json(
        "GET",
        &format!("{conv}?"),
        200,
        json!({ "id": chat, "properties": {} }),
    );
    assert!(kept_with("syncState=dD").await, "{:?}", kept_sync());

    // A syncState the service no longer takes: read in full.
    new_start();
    let before = reads();
    open(row(m101, "6/7")).await.unwrap();
    let after = reads();
    assert_eq!((after.0 - before.0, after.5 - before.5), (1, 1));
    assert!(kept_with("syncState=dA").await, "{:?}", kept_sync());

    // A full answer (more may have changed than it says): read in full.
    let many: Vec<serde_json::Value> = (0..api::messages::PAGE_SIZE)
        .map(|i| message(&format!("17978000003{i:02}"), "<p>new</p>", json!({})))
        .collect();
    server.json(
        "GET",
        &delta("dA"),
        200,
        json!({ "messages": many, "_metadata": { "syncState": delta("dB") } }),
    );
    new_start();
    let before = reads();
    open(row(m101, "6/7")).await.unwrap();
    let after = reads();
    assert_eq!((after.0 - before.0, after.5 - before.5), (1, 1));
    assert!(kept_with("syncState=dA").await, "{:?}", kept_sync());

    // A link to another place (the file was changed), or a copy kept more
    // than a day ago: read in full, and the other place never asked.
    // (The last read's copy written first: it keeps the same syncState.)
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    rewrite(&|o| {
        o["sync"] = json!(format!(
            "https://elsewhere.example/v1/users/ME/conversations/{chat}/messages?syncState=dX"
        ))
    });
    new_start();
    let before = reads();
    open(row(m101, "6/7")).await.unwrap();
    assert_eq!(reads().0 - before.0, 1);
    assert!(server.requests_to("https://elsewhere.example").is_empty());
    assert!(kept_with("syncState=dA").await);
    rewrite(&|o| o["at"] = json!(o["at"].as_u64().unwrap() - 2 * 24 * 3600));
    new_start();
    let before = reads();
    open(row(m101, "6/7")).await.unwrap();
    assert_eq!((reads().0 - before.0, reads().5 - before.5), (1, 0));

    // A recording or transcript (folded into its call's ended row, which
    // the delta needn't carry): read in full (Codex on #824). (The last
    // read's copy, a fresh one, written first.)
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let recording = json!({ "id": "1797800000300", "messagetype": "RichText/Media_CallRecording",
        "content": "<URIObject type=\"Video.2/CallRecording.1\"></URIObject>",
        "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "originalarrivaltime": "2026-12-20T10:05:00.000Z",
        "version": "1797800000300" });
    server.json(
        "GET",
        &delta("dA"),
        200,
        json!({ "messages": [recording], "_metadata": { "syncState": delta("dB") } }),
    );
    new_start();
    let before = reads();
    open(row(m101, "6/7")).await.unwrap();
    assert_eq!((reads().0 - before.0, reads().5 - before.5), (1, 1));

    *crate::timeline_cache::TEST_DIR.lock().unwrap() = None;
    let _ = std::fs::remove_dir_all(&dir);
}

/// TASK-0917 (Codex on #824): a copy kept on disk is its timeline's newest
/// messages only; cut there, it no longer reaches the older link its read
/// gave, so older messages come from the newest page again first.
#[test]
fn a_copy_cut_by_the_disk_reads_the_newest_page_again_for_older_messages() {
    let keep = crate::timeline_cache::KEEP_MESSAGES;
    assert_eq!(kept_older_link(3, Some("t".into())).as_deref(), Some("t"));
    assert_eq!(kept_older_link(3, None), None);
    for older in [Some("t".to_string()), None] {
        assert_eq!(
            kept_older_link(keep, older).as_deref(),
            Some(api::messages::NEWEST_PAGE_AGAIN)
        );
    }
}
