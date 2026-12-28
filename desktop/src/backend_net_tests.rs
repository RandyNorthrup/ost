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

/// A chat with a bot has the bot in its list, with no name (TASK-1350), and
/// the presence service is asked about people only.
#[tokio::test]
async fn a_chats_bot_is_listed_and_not_asked_for_its_presence() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let me = me();
    let bot = "28:0e1a0000-0000-4000-8000-00000010e0b1";
    threads(
        &server,
        vec![(
            "members-bot",
            json!({"members": [{"id": me}, {"id": bot}], "properties": {}}),
        )],
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({"value": [{"mri": me, "displayName": "Test User"}]}),
    );
    server.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        200,
        json!([]),
    );
    let list: serde_json::Value = serde_json::from_str(
        &members_with_presence("19:members-bot@thread.v2")
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(list.as_array().map(Vec::len), Some(2));
    assert_eq!(
        (&list[1]["mri"], &list[1]["name"]),
        (&json!(bot), &json!(""))
    );
    let asked = server.requests_to(&format!("{UPS}/v1/presence/getpresence/"));
    assert_eq!(asked[0].json(), json!([{ "mri": me }]));
}

/// Someone a meeting hides is chosen in Report a concern under a token:
/// the report names them by their id in the meeting's chat, never by the
/// token, and isn't sent when they are nobody's there any more
/// (TASK-1356). Everyone else goes as chosen, and the chat isn't read.
#[tokio::test]
async fn a_report_names_a_hidden_person_by_their_id() {
    use crate::backend::calling::reported_ids;
    let server = MockServer::start();
    let client = server.sign_in();
    let hidden = "8:orgid:0e1a0000-0000-4000-8000-000013560001";
    let shown = "8:orgid:0e1a0000-0000-4000-8000-000013560002";
    let thread = "19:meeting_report-1356@thread.v2";
    threads(
        &server,
        vec![(
            "report-1356",
            json!({"members": [{"id": shown}, {"id": hidden}], "properties": {}}),
        )],
    );
    let plain = reported_ids(&client, thread, vec![shown.into()]).await;
    assert_eq!(plain.unwrap(), [shown]);
    assert!(server.requests_to(CHAT_SVC).is_empty());

    let token = identity_mask::token(hidden);
    let both = reported_ids(&client, thread, vec![token, shown.into()]).await;
    assert_eq!(both.unwrap(), [hidden, shown]);

    let gone = identity_mask::token("8:orgid:0e1a0000-0000-4000-8000-000013560003");
    let r = reported_ids(&client, thread, vec![shown.into(), gone]).await;
    assert!(r.is_err(), "{r:?}");

    // Every report goes through it.
    let calling = include_str!("backend_calling.rs");
    let send = &calling[calling.find("fn send_meeting_report(").unwrap()..];
    let names = send
        .find("let reported = reported_ids(&client, &thread, reported).await?;")
        .unwrap();
    assert!(names < send.find("api::msgactions::report_meeting(").unwrap());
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

/// Assign participants sends who they are by id, someone no lookup named
/// too, and nobody's name: the rooms' people are the meeting's data, and
/// "Unknown user" is only what our own list shows (TASK-1350; the records
/// as BreakoutTab.qml makes them, tst_breakout_person_record.qml).
#[tokio::test]
async fn breakout_people_are_placed_by_id_without_a_name() {
    let (server, main) = breakout_server();
    let tenant = teams_cli::test_support::TENANT;
    let people = json!([
        {"mri": "8:orgid:ann", "upn": "ann@example.test", "objectId": "ann", "tenantId": tenant, "role": "admin"},
        {"mri": "8:orgid:lost", "objectId": "lost", "tenantId": tenant, "role": "admin"},
    ]);
    breakout_run_at(
        "assign",
        &json!({"total": 2, "rooms": [{"thread": "19:meeting_BR2@thread.v2", "participants": people}]}),
        &main,
        "",
    )
    .await
    .unwrap();
    let sent = server.requests_to(&format!("{BREAKOUT}bulk/v2/"));
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, "PUT");
    let body = sent[0].json();
    assert_eq!(body["totalParticipantCount"], 2);
    let rooms = body["breakoutRooms"].as_array().unwrap();
    assert_eq!(rooms.len(), 1, "only the room that changed: {body}");
    assert_eq!(rooms[0]["participants"], people);
    // The room's own name isn't sent either (as Teams' dialog saves).
    for word in ["Unknown", "name", "Name"] {
        assert!(!body.to_string().contains(word), "{word}: {body}");
    }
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

/// What changed something, oldest first: method, path after the
/// breakout service's address, version and body.
fn breakout_changes(
    server: &MockServer,
) -> Vec<(String, String, Option<String>, serde_json::Value)> {
    server
        .requests_to(BREAKOUT)
        .into_iter()
        .filter(|r| r.method != "GET")
        .map(|r| {
            let path = r.url[BREAKOUT.len()..]
                .split('?')
                .next()
                .unwrap()
                .to_string();
            let body = if r.text().is_empty() {
                serde_json::Value::Null
            } else {
                r.json()
            };
            (r.method.clone(), path, r.query("newVersion"), body)
        })
        .collect()
}

/// Rooms made, assigned, renamed and deleted: one change each, for the
/// rooms it names, with its version.
#[tokio::test]
async fn breakout_rooms_are_created_assigned_renamed_and_deleted() {
    let (server, main) = breakout_server();
    let run = |action: &'static str, args: serde_json::Value| {
        let main = main.clone();
        async move { breakout_run_at(action, &args, &main, "me_v1").await }
    };
    let ann = json!({"mri": "8:orgid:ann"});
    run(
        "create",
        json!({"rooms": [{"name": "Red", "participants": [ann]}, {"name": "Blue"}],
               "settings": {"allow_select": true}}),
    )
    .await
    .unwrap();
    run(
        "assign",
        json!({"total": 5, "rooms": [{"thread": "19:meeting_BR2@thread.v2", "participants": [ann]}]}),
    )
    .await
    .unwrap();
    run(
        "rename",
        json!({"thread": "19:meeting_BR1@thread.v2", "name": "Green"}),
    )
    .await
    .unwrap();
    run("delete", json!({"thread": "19:meeting_BR2@thread.v2"}))
        .await
        .unwrap();
    run("delete_all", json!({})).await.unwrap();

    let sent = breakout_changes(&server);
    let room = |n: u32| main.path().replace("BRMAIN", &format!("BR{n}"));
    let what: Vec<(&str, &str)> = sent.iter().map(|c| (c.0.as_str(), c.1.as_str())).collect();
    assert_eq!(
        what,
        [
            ("POST", main.path().as_str()),
            ("PUT", format!("bulk/v2/{}", main.path()).as_str()),
            ("PUT", room(1).as_str()),
            ("DELETE", room(2).as_str()),
            ("DELETE", format!("rooms/all/{}", main.path()).as_str()),
        ]
    );
    assert!(sent.iter().all(|c| c.2.as_deref() == Some("me_v1")));
    let (create, assign, rename) = (&sent[0].3, &sent[1].3, &sent[2].3);
    assert_eq!(create["breakoutRoomConfigurations"]["roomCount"], 2);
    assert_eq!(create["preconfiguration"][0]["name"], "Red");
    assert_eq!(create["preconfiguration"][0]["participants"], json!([ann]));
    assert_eq!(create["settings"]["allowUsersToSelectBreakoutRoom"], true);
    assert_eq!(assign["totalParticipantCount"], 5);
    let rooms = assign["breakoutRooms"].as_array().unwrap();
    assert_eq!(rooms.len(), 1, "only the room changed: {assign}");
    assert_eq!(rooms[0]["participants"], json!([ann]));
    assert_eq!(rename["name"], "Green");
    assert_eq!(
        rename["participants"],
        json!([{"mri": "8:orgid:0"}]),
        "its people stay"
    );
    assert_eq!(sent[4].3.as_array().unwrap().len(), 2, "both rooms");

    // A room that isn't there: nothing sent.
    for action in ["assign", "delete"] {
        let gone = "19:meeting_NONE@thread.v2";
        let err = run(action, json!({"thread": gone, "rooms": [{"thread": gone}]}))
            .await
            .unwrap_err();
        assert_eq!(err.to_string(), "No such room", "{action}");
    }
    assert_eq!(breakout_changes(&server).len(), sent.len());
}

/// Import from CSV: the rooms already made are deleted first, as a change
/// of its own, then the file's are created with the invitees it names; who
/// isn't invited is warned of.
#[tokio::test]
async fn a_breakout_csv_replaces_the_rooms_with_its_own() {
    let (server, main) = breakout_server();
    server.json(
        "GET",
        &format!("{MT}/beta/meetings/v1/options/"),
        200,
        json!({"invitees": [{"upn": "ann@x.test", "mri": "8:orgid:ann", "objectId": "ann-oid"}]}),
    );
    let dir = std::env::temp_dir().join(format!("ost-breakout-csv-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("rooms.csv");
    std::fs::write(
        &file,
        "Breakout Room Name,Participant Email\nRed,ann@x.test\nRed,who@x.test\n",
    )
    .unwrap();
    let args = json!({ "path": format!("file://{}", file.display()) });
    let v = breakout_run_at("import_csv", &args, &main, "me_v1").await;
    let missing = json!({ "path": dir.join("gone.csv") });
    let err = breakout_run_at("import_csv", &missing, &main, "me_v1").await;
    std::fs::remove_dir_all(&dir).unwrap();

    assert_eq!(v.unwrap()["warnings"], json!(["UNMATCHED_PARTICIPANTS"]));
    let sent = breakout_changes(&server);
    assert_eq!(
        sent.len(),
        2,
        "the unreadable file changed nothing: {sent:?}"
    );
    let (deleted, created) = (&sent[0], &sent[1]);
    assert_eq!(deleted.0, "DELETE");
    assert_eq!(deleted.1, format!("rooms/all/{}", main.path()));
    let version = deleted.2.as_deref().unwrap();
    assert!(
        version.starts_with("me_") && version != "me_v1",
        "{version}"
    );
    assert_eq!((created.0.as_str(), &created.1), ("POST", &main.path()));
    assert_eq!(created.2.as_deref(), Some("me_v1"));
    let rooms = created.3["preconfiguration"].as_array().unwrap();
    assert_eq!(rooms.len(), 1);
    assert_eq!(rooms[0]["name"], "Red");
    assert_eq!(rooms[0]["participants"][0]["objectId"], "ann-oid");
    assert_eq!(rooms[0]["participants"].as_array().unwrap().len(), 1);
    assert!(
        err.unwrap_err()
            .to_string()
            .starts_with("We couldn't import this file.")
    );
}

/// With no rooms made yet an import deletes nothing: it only creates.
#[tokio::test]
async fn a_breakout_csv_with_no_rooms_yet_only_creates() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let tenant = teams_cli::test_support::TENANT;
    server.json("GET", BREAKOUT, 200, json!({"breakoutRoomMeetings": []}));
    server.json("POST", BREAKOUT, 200, json!({}));
    server.json(
        "GET",
        &format!("{MT}/beta/meetings/v1/options/"),
        200,
        json!({"invitees": [{"upn": "ann@x.test", "mri": "8:orgid:ann", "objectId": "ann-oid"}]}),
    );
    let main = api::breakout_rooms::Coords::new(tenant, ME_OID, "19:meeting_BRNEW@thread.v2", "0")
        .unwrap();
    let file = std::env::temp_dir().join(format!("ost-breakout-new-{}.csv", std::process::id()));
    std::fs::write(&file, "Red,ann@x.test\n").unwrap();
    let v = breakout_run_at("import_csv", &json!({ "path": file }), &main, "").await;
    std::fs::remove_file(&file).unwrap();
    assert_eq!(v.unwrap()["warnings"], json!([]));
    let sent = breakout_changes(&server);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!((sent[0].0.as_str(), &sent[0].1), ("POST", &main.path()));
    assert_eq!(sent[0].2, None, "no version before the meeting");
}

/// Download CSV template: the file is in Downloads as Teams names it, a
/// second one beside the first, both in the list of downloads.
#[tokio::test]
async fn the_breakout_csv_template_goes_to_downloads() {
    let home = teams_cli::private_fs::test_home::TestHome::new("breakout-template");
    let (server, main) = breakout_server();
    for _ in 0..2 {
        let v = breakout_run_at("csv_template", &json!({}), &main, "me_v1")
            .await
            .unwrap();
        assert_eq!(v["loaded"], true);
    }
    let folder = home.path().join("Downloads");
    let mut saved: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    saved.sort();
    let first = folder.join(api::breakout_rooms::CSV_TEMPLATE_NAME);
    assert_eq!(saved.len(), 2, "{saved:?}");
    assert!(saved.contains(&first), "{saved:?}");
    for f in &saved {
        assert_eq!(
            std::fs::read_to_string(f).unwrap(),
            api::breakout_rooms::CSV_TEMPLATE
        );
    }
    let mut listed: Vec<_> = api::downloads::list()
        .into_iter()
        .map(|d| std::path::PathBuf::from(d.download.path))
        .collect();
    listed.sort();
    assert_eq!(listed, saved);
    assert!(breakout_changes(&server).is_empty(), "the rooms stay");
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
        // (A group of two: Teams reads its read horizons.)
        json!({
            "members": [{ "id": format!("8:orgid:{ME_OID}") }, { "id": "8:orgid:bbbb" }],
            "properties": {}
        }),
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

/// TASK-0916: a group chat opened before its roster is known asks for its
/// read horizons together with the roster, not after it: the open's round
/// (and its messages) waits for neither longer than before. Each answers
/// after 300 ms; the round takes about that, not twice. Once the roster is
/// known, a chat over Teams' 20 isn't asked for its read horizons.
#[tokio::test]
async fn a_chat_open_doesnt_wait_for_the_roster_to_ask_for_read_horizons() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chat = "19:open-roster-net0916@thread.v2";
    let seg = "19%3Aopen-roster-net0916%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    let slow = std::time::Duration::from_millis(300);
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
        &format!("{conv}/rcmetadata"),
        200,
        json!({ "rcMetadataList": [] }),
    );
    let mut members = vec![json!({ "id": format!("8:orgid:{ME_OID}") })];
    members.extend((1..21).map(|i| json!({ "id": format!("8:orgid:m{i}") })));
    server.on("GET", &format!("{thread}?"), move |_| {
        std::thread::sleep(slow);
        Reply::json(200, json!({ "members": members.clone(), "properties": {} }))
    });
    server.on("GET", &format!("{thread}/consumptionhorizons"), move |_| {
        std::thread::sleep(slow);
        Reply::json(200, json!({ "consumptionhorizons": [] }))
    });
    let started = std::time::Instant::now();
    let (page, state, horizons, rc, pins) = open_reads(&client, chat).await;
    let took = started.elapsed();
    assert!(page.is_ok() && state.is_ok() && rc.is_ok() && pins.is_ok());
    // (21 members: no Seen, as Teams.)
    assert!(horizons.unwrap().is_none());
    assert!(
        took < slow * 2 - std::time::Duration::from_millis(50),
        "{took:?}"
    );
    let asked = |p: &str| server.requests_to(p).len();
    assert_eq!(asked(&format!("{thread}/consumptionhorizons")), 1);
    // The next open knows the roster: its read horizons aren't asked for.
    let (page, ..) = open_reads(&client, chat).await;
    assert!(page.is_ok());
    assert_eq!(asked(&format!("{thread}/consumptionhorizons")), 1);
}

/// The mocks a group chat's open reads (TASK-0916): no messages, three
/// members (you, a, b) and their read horizons (a read to 300, b to 200).
fn open_chat_mocks(server: &MockServer, seg: &str, chat: &str) -> String {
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
        &format!("{conv}/rcmetadata"),
        200,
        json!({ "rcMetadataList": [] }),
    );
    server.json(
        "GET",
        &format!("{thread}?"),
        200,
        json!({ "members": [
            { "id": format!("8:orgid:{ME_OID}") }, { "id": "8:orgid:a" }, { "id": "8:orgid:b" },
        ], "properties": {} }),
    );
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "consumptionhorizons": [
            { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
            { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
        ]}),
    );
    thread
}

/// TASK-0916: read receipts switched off after a chat's horizons were
/// read: as Teams (its query answers null from the next open on), the next
/// open shows no Seen, not the earlier open's, and a pushed receipt brings
/// none back; switched on again, the next open reads them and receipts move
/// Seen again. (Teams asks a chat's query again when the chat is shown
/// again, after its Settings page; the open chat here follows the switch
/// where Settings saves it: the_open_chats_seen_follows_your_own_switch.)
#[tokio::test]
async fn an_old_seen_doesnt_outlive_read_receipts_switched_off() {
    use teams_cli::api::messages::SeenRule;
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:receipts-off-net0916@thread.v2";
    let thread = open_chat_mocks(&server, "19%3Areceipts-off-net0916%40thread.v2", chat);
    let horizons_asked = || {
        server
            .requests_to(&format!("{thread}/consumptionhorizons"))
            .len()
    };
    let props = format!("{CHAT_SVC}/v1/users/ME/properties");
    server.json("PUT", &props, 200, json!({}));
    let receipt = |user: &str, horizon: &str, at: u64| teams_cli::event_hub::Receipt {
        user: user.to_string(),
        horizon: horizon.to_string(),
        visibility_time: Some(at),
    };
    let rule = SeenRule {
        read_to: 200,
        visible_from: 20,
    };
    let open = || async {
        let (page, _, read, ..) = open_reads(&client, chat).await;
        assert!(page.is_ok());
        let forgets = api::messages::seen_forgets(chat);
        load_seen_rule(chat, read, forgets).unwrap()
    };
    assert_eq!(open().await, Some(rule));
    assert_eq!(horizons_asked(), 1);

    api::messages::set_read_receipts_enabled(&client, false)
        .await
        .unwrap();
    // (Saved alone, with nothing told to follow it.)
    assert_eq!(api::messages::kept_seen_rule(chat), Some(Some(rule)));
    assert_eq!(open().await, None);
    assert_eq!(horizons_asked(), 1);
    let pushed = chat::prepare_push(chat, vec![], &[receipt("8:orgid:b", "250;2;x", 25)]).await;
    assert_eq!(pushed.seen, Some(None));
    assert_eq!(api::messages::kept_seen_rule(chat), None);
    assert_eq!(horizons_asked(), 1);
    // The load after that push: still none.
    assert_eq!(open().await, None);

    api::messages::set_read_receipts_enabled(&client, true)
        .await
        .unwrap();
    assert_eq!(open().await, Some(rule));
    assert_eq!(horizons_asked(), 2);
    let pushed = chat::prepare_push(chat, vec![], &[receipt("8:orgid:b", "250;2;x", 25)]).await;
    assert_eq!(
        pushed.seen,
        Some(Some(SeenRule {
            read_to: 250,
            visible_from: 25
        }))
    );
}

/// TASK-0916: a pushed AddMember (or DeleteMember), as the push brings
/// it (ChatPush::parse, chat_events: Codex on #980, the earlier test fed
/// prepare_push a list the push path never makes), makes the open chat's
/// Seen follow its new roster: the classifier says so, the page is read
/// again for the event without waiting for the roster (a read of its own,
/// which hangs here until the test lets it answer), and once the roster
/// answers (a fourth member, with no read horizon yet) the Seen rule
/// follows it. (The 30 s bound only ends a deadlock; it measures nothing.)
#[tokio::test]
async fn a_pushed_roster_change_moves_seen_without_holding_the_chat_back() {
    use teams_cli::api::messages::SeenRule;
    use teams_cli::event_hub::ChatPush;
    let server = MockServer::start();
    server.mint_tokens();
    let _client = server.sign_in();
    let chat = "19:push-roster-net0916@thread.v2";
    let thread = format!("{CHAT_SVC}/v1/threads/19%3Apush-roster-net0916%40thread.v2");
    let me = format!("8:orgid:{ME_OID}");
    let three = vec![me.clone(), "8:orgid:a".to_string(), "8:orgid:b".to_string()];
    api::messages::keep_horizons_for_tests(
        chat,
        json!({ "consumptionhorizons": [
            { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
            { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
        ]}),
        &me,
        three.clone(),
    );
    let rule = SeenRule {
        read_to: 200,
        visible_from: 20,
    };
    assert_eq!(api::messages::kept_seen_rule(chat), Some(Some(rule)));
    // The push: someone added, then a message.
    let link = format!("https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/{chat}");
    let at = "2026-12-24T04:34:17.720Z";
    let event = |kind: &str, resource: serde_json::Value| json!({ "resourceType": kind, "resource": resource });
    let push = json!({ "eventMessages": [
        event("NewMessage", json!({ "id": "1797309257720", "messagetype": "ThreadActivity/AddMember",
            "content": "<addmember><initiator>8:orgid:someone</initiator><target>8:orgid:c</target></addmember>",
            "conversationLink": link, "originalarrivaltime": at, "composetime": at })),
        event("NewMessage", json!({ "id": "1797309257721", "messagetype": "RichText/Html",
            "content": "<p>hello</p>", "imdisplayname": "Pat", "conversationLink": link,
            "from": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:pat",
            "originalarrivaltime": at, "composetime": at })),
    ]});
    let events = ChatPush::parse(&push.to_string()).chat_events();
    let e = events
        .iter()
        .find(|e| e.conversation_id == chat)
        .expect("the chat's events");
    assert!(
        e.roster_changed,
        "the classifier didn't see the roster change: {e:?}"
    );
    // The page is read again (the AddMember is an event it shows), and the
    // Seen rule follows the roster, apart.
    assert_eq!(
        chat::open_push(e),
        chat::OpenPush {
            full: false,
            applied: false,
            page_again: true,
            roster: true,
        }
    );
    // The roster read hangs until `release` says; `entered` says it's asked.
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let entered_tx = std::sync::Mutex::new(entered_tx);
    let released = std::sync::Mutex::new(released);
    let mut four: Vec<_> = three.iter().map(|m| json!({ "id": m })).collect();
    four.push(json!({ "id": "8:orgid:c" }));
    server.on("GET", &format!("{thread}?"), move |_| {
        let _ = entered_tx.lock().unwrap().send(());
        let _ = released.lock().unwrap().recv();
        Reply::json(200, json!({ "members": four.clone(), "properties": {} }))
    });
    let bound = std::time::Duration::from_secs(30);
    let waiting = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        // While the roster hangs, Seen is as it was.
        assert_eq!(api::messages::kept_seen_rule(chat), Some(Some(rule)));
        release.send(()).unwrap();
    };
    let ((), ruled) = tokio::join!(
        waiting,
        tokio::time::timeout(bound, chat::roster_after_push(chat))
    );
    // The roster answered: a fourth member with no horizon, no Seen.
    assert!(ruled.unwrap());
    assert_eq!(api::messages::kept_seen_rule(chat), Some(None));
    // A push with no one added or removed reads no roster for it.
    let plain = json!({ "eventMessages": [event("NewMessage", json!({ "id": "1797309257722",
        "messagetype": "RichText/Html", "content": "<p>again</p>", "imdisplayname": "Pat",
        "conversationLink": link,
        "from": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:pat",
        "originalarrivaltime": at, "composetime": at }))] });
    let events = ChatPush::parse(&plain.to_string()).chat_events();
    assert!(!chat::open_push(&events[0]).roster);
}

/// TASK-0916 (Codex on #980): an open's roster read is on its way when a
/// pushed AddMember comes. The push's roster read sends a request of its
/// own, not the open's (which here hangs until after the push's has
/// answered), and the open's older answer, three members, arriving last,
/// doesn't become the roster: the open reads it again, and its Seen
/// follows the four members. (The 30 s bound only ends a deadlock.)
#[tokio::test]
async fn a_roster_read_asked_before_a_pushed_roster_change_is_not_taken() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:push-held-roster-net0916@thread.v2";
    let thread = format!("{CHAT_SVC}/v1/threads/19%3Apush-held-roster-net0916%40thread.v2");
    let me = format!("8:orgid:{ME_OID}");
    let three: Vec<_> = [me.as_str(), "8:orgid:a", "8:orgid:b"]
        .iter()
        .map(|m| json!({ "id": m }))
        .collect();
    let mut four = three.clone();
    four.push(json!({ "id": "8:orgid:c" }));
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "id": chat, "version": "1", "consumptionhorizons": [
            { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
            { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
        ]}),
    );
    // The first roster read (the open's) answers three members, once
    // `release` says; every later one answers four at once.
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let entered_tx = std::sync::Mutex::new(entered_tx);
    let released = std::sync::Mutex::new(released);
    let asked = std::sync::Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    server.on("GET", &format!("{thread}?"), move |_| {
        if counted.fetch_add(1, Ordering::SeqCst) == 0 {
            let _ = entered_tx.lock().unwrap().send(());
            let _ = released.lock().unwrap().recv();
            return Reply::json(200, json!({ "members": three.clone(), "properties": {} }));
        }
        Reply::json(200, json!({ "members": four.clone(), "properties": {} }))
    });
    let bound = std::time::Duration::from_secs(30);
    let push = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        // The push, while the open's roster read hangs: the roster
        // forgotten (as on_chat_push does), then read again.
        teams_cli::api::forget_members(chat);
        let pushed = tokio::time::timeout(bound, chat::roster_after_push(chat)).await;
        assert!(
            pushed.is_ok(),
            "the push's roster read waited for the open's, asked before the push"
        );
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        // Only now does the open's older answer come.
        release.send(()).unwrap();
    };
    let ((), open) = tokio::join!(
        push,
        tokio::time::timeout(
            bound,
            teams_cli::api::messages::peer_read_horizon(&client, chat)
        )
    );
    // Four members, one (c) with no horizon yet: no Seen, as Teams.
    assert_eq!(open.unwrap().unwrap(), None);
    assert_eq!(teams_cli::api::messages::kept_seen_rule(chat), Some(None));
    assert_eq!(
        teams_cli::api::known_member_ids(chat).map(|m| m.len()),
        Some(4)
    );
    // A roster that can't be read after a change (refused here) drops the
    // kept horizons: no Seen, never the one the old roster gave.
    api::messages::keep_horizons_for_tests(
        chat,
        json!({ "consumptionhorizons": [
            { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
            { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
        ]}),
        &me,
        vec![me.clone(), "8:orgid:a".to_string(), "8:orgid:b".to_string()],
    );
    assert!(matches!(
        teams_cli::api::messages::kept_seen_rule(chat),
        Some(Some(_))
    ));
    server.on("GET", &format!("{thread}?"), |_| {
        Reply::json(403, json!({ "message": "refused" }))
    });
    teams_cli::api::forget_members(chat);
    let refused = tokio::time::timeout(bound, chat::roster_after_push(chat)).await;
    assert!(
        refused.unwrap(),
        "the push's refused roster read applied nothing"
    );
    assert_eq!(teams_cli::api::messages::kept_seen_rule(chat), None);
}

/// TASK-0916 (Codex on #980): the open's roster has answered (three
/// members) and its read horizons are still on their way when a pushed
/// AddMember comes and the push's roster read answers four. The open's
/// horizons, answering last, are kept with the four, not the older three.
#[tokio::test]
async fn horizons_answered_after_a_pushed_roster_change_keep_the_new_roster() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:push-held-horizons-net0916@thread.v2";
    let thread = format!("{CHAT_SVC}/v1/threads/19%3Apush-held-horizons-net0916%40thread.v2");
    let me = format!("8:orgid:{ME_OID}");
    let three: Vec<_> = [me.as_str(), "8:orgid:a", "8:orgid:b"]
        .iter()
        .map(|m| json!({ "id": m }))
        .collect();
    let mut four = three.clone();
    four.push(json!({ "id": "8:orgid:c" }));
    let asked = std::sync::Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    server.on("GET", &format!("{thread}?"), move |_| {
        let members = if counted.fetch_add(1, Ordering::SeqCst) == 0 {
            &three
        } else {
            &four
        };
        Reply::json(200, json!({ "members": members.clone(), "properties": {} }))
    });
    // The horizons answer once `release` says.
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let entered_tx = std::sync::Mutex::new(entered_tx);
    let released = std::sync::Mutex::new(released);
    server.on("GET", &format!("{thread}/consumptionhorizons"), move |_| {
        let _ = entered_tx.lock().unwrap().send(());
        let _ = released.lock().unwrap().recv();
        Reply::json(
            200,
            json!({ "id": chat, "version": "1", "consumptionhorizons": [
                { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
                { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
            ]}),
        )
    });
    let bound = std::time::Duration::from_secs(30);
    let push = async {
        // The open's roster answered (three) and its horizons are asked.
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        while teams_cli::api::known_member_ids(chat).is_none() {
            tokio::task::yield_now().await;
        }
        teams_cli::api::forget_members(chat);
        let pushed = tokio::time::timeout(bound, chat::roster_after_push(chat)).await;
        assert!(pushed.is_ok());
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        release.send(()).unwrap();
    };
    let ((), open) = tokio::join!(
        push,
        tokio::time::timeout(
            bound,
            teams_cli::api::messages::peer_read_horizon(&client, chat)
        )
    );
    assert_eq!(open.unwrap().unwrap(), None);
    assert_eq!(teams_cli::api::messages::kept_seen_rule(chat), Some(None));
}

/// TASK-0916 (Codex on #980): the open's roster has answered (three
/// members) and its read horizons are still on their way when a pushed
/// AddMember comes and the push's roster read is refused, so the Seen is
/// taken back. The open's horizons, answering last, are kept nowhere and
/// give no Seen: not the three members' one from before the change.
#[tokio::test]
async fn horizons_answered_after_the_seen_was_taken_back_keep_nothing() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:push-held-refused-net0916@thread.v2";
    let thread = format!("{CHAT_SVC}/v1/threads/19%3Apush-held-refused-net0916%40thread.v2");
    let me = format!("8:orgid:{ME_OID}");
    let three: Vec<_> = [me.as_str(), "8:orgid:a", "8:orgid:b"]
        .iter()
        .map(|m| json!({ "id": m }))
        .collect();
    // The open's roster read answers; the push's is refused.
    let asked = std::sync::Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    server.on("GET", &format!("{thread}?"), move |_| {
        if counted.fetch_add(1, Ordering::SeqCst) == 0 {
            Reply::json(200, json!({ "members": three.clone(), "properties": {} }))
        } else {
            Reply::json(403, json!({ "message": "refused" }))
        }
    });
    // The horizons answer once `release` says.
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let entered_tx = std::sync::Mutex::new(entered_tx);
    let released = std::sync::Mutex::new(released);
    server.on("GET", &format!("{thread}/consumptionhorizons"), move |_| {
        let _ = entered_tx.lock().unwrap().send(());
        let _ = released
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(30));
        Reply::json(
            200,
            json!({ "id": chat, "version": "1", "consumptionhorizons": [
                { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
                { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
            ]}),
        )
    });
    let bound = std::time::Duration::from_secs(30);
    let push = async {
        // The open's roster answered (three) and its horizons are asked.
        let asked_both = async {
            while entered.try_recv().is_err() {
                tokio::task::yield_now().await;
            }
            while teams_cli::api::known_member_ids(chat).is_none() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(bound, asked_both)
            .await
            .expect("the open asked for the roster and the horizons");
        teams_cli::api::forget_members(chat);
        let pushed = tokio::time::timeout(bound, chat::roster_after_push(chat)).await;
        assert!(pushed.is_ok());
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        release.send(()).unwrap();
    };
    let ((), open) = tokio::join!(
        push,
        tokio::time::timeout(
            bound,
            teams_cli::api::messages::peer_read_horizon(&client, chat)
        )
    );
    assert_eq!(
        open.unwrap().unwrap(),
        None,
        "the open's horizons gave the Seen from before the roster change"
    );
    assert_eq!(teams_cli::api::messages::kept_seen_rule(chat), None);
}

/// A page-only read of `chat` (the push's) whose page answers only when
/// `during` has run: whether my message on it shows Seen. With `picture`
/// the page answers at once and my message's picture is the one held: the
/// read's last wait (localize_message).
async fn seen_after_a_held_page(
    server: &MockServer,
    chat: &str,
    picture: bool,
    during: impl std::future::Future<Output = ()>,
) -> bool {
    let url = api::messages::messages_url(CHAT_SVC, chat, api::messages::PAGE_SIZE, None);
    let page = url.split_once('?').map(|(p, _)| format!("{p}?")).unwrap();
    // (Its own picture per chat, never in the picture cache: 404.)
    let id: String = format!("0-wus-d1-{chat}")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let picture_url = format!("https://us-api.asm.skype.com/v1/objects/{id}/views/imgo");
    let content = if picture {
        format!(
            "<p>mine</p><img src=\"{picture_url}\" width=\"240\" height=\"180\" \
             itemtype=\"http://schema.skype.com/AMSImage\" itemid=\"{id}\">"
        )
    } else {
        "<p>mine</p>".to_string()
    };
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let held = std::sync::Arc::new((
        std::sync::Mutex::new(entered_tx),
        std::sync::Mutex::new(released),
    ));
    let hold = move || {
        let _ = held.0.lock().unwrap().send(());
        let _ = held
            .1
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(30));
    };
    let at = "2026-12-25T22:05:00.000Z";
    let page_hold = (!picture).then(|| hold.clone());
    server.on("GET", &page, move |_| {
        if let Some(hold) = &page_hold {
            hold();
        }
        Reply::json(
            200,
            json!({ "messages": [{ "id": "100", "messagetype": "RichText/Html",
                    "content": content, "imdisplayname": "Me",
                    "from": format!("{CHAT_SVC}/v1/users/ME/contacts/8:orgid:{ME_OID}"),
                    "originalarrivaltime": at, "composetime": at }], "_metadata": {} }),
        )
    });
    if picture {
        server.on("GET", &picture_url, move |_| {
            hold();
            Reply::status(404)
        });
    }
    let bound = std::time::Duration::from_secs(30);
    let held = async {
        let asked = async {
            while entered.try_recv().is_err() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(bound, asked)
            .await
            .expect("the held request was asked for");
        during.await;
        release.send(()).unwrap();
    };
    let ((), loaded) = tokio::join!(
        held,
        tokio::time::timeout(
            bound,
            load_messages(chat.to_string(), false, true, RowNow::default())
        )
    );
    let (json, ..) = loaded.expect("the load ended").expect("the load answered");
    let timeline: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    let mine = timeline
        .iter()
        .find(|m| m["id"] == "100")
        .expect("my message on the page");
    assert_eq!(mine["mine"], true, "the page's message isn't mine: {mine}");
    mine["seen"] == true
}

/// `chat` as its last full read left it: two others' horizons kept (Seen
/// up to 200), and the same Seen kept for its page-only reads.
fn seen_kept_for(chat: &str) {
    let me = format!("8:orgid:{ME_OID}");
    api::messages::keep_horizons_for_tests(
        chat,
        json!({ "consumptionhorizons": [
            { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
            { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
        ]}),
        &me,
        vec![me.clone(), "8:orgid:a".to_string(), "8:orgid:b".to_string()],
    );
    open_extras().lock().unwrap().insert(
        chat.to_string(),
        OpenExtras {
            cleared: None,
            modality: None,
            seen: Some(api::messages::SeenRule {
                read_to: 200,
                visible_from: 20,
            }),
            rc: Default::default(),
            pinned: Vec::new(),
            rc_pushes: 0,
            sync: None,
            thread: String::new(),
            from: None,
        },
    );
}

/// TASK-0916 (Codex on #980): a pushed AddMember reads the open chat's page
/// again and, apart, its roster. The page is held back; the roster read is
/// refused, so the Seen is taken back; then the page answers. The read's
/// own Seen, from before, doesn't come back, nor at the next page-only
/// read. Without the roster push the Seen stays.
#[tokio::test]
async fn a_seen_taken_back_while_a_page_is_read_doesnt_come_back() {
    let server = MockServer::start();
    server.mint_tokens();
    let _client = server.sign_in();
    // Without a roster push: the Seen stays.
    let kept = "19:seen-kept-net0916@thread.v2";
    seen_kept_for(kept);
    assert!(
        seen_after_a_held_page(&server, kept, false, async {}).await,
        "a page-only read lost the Seen it had"
    );
    // The roster read refused while the page is on its way.
    let chat = "19:seen-taken-net0916@thread.v2";
    seen_kept_for(chat);
    server.on(
        "GET",
        &format!("{CHAT_SVC}/v1/threads/19%3Aseen-taken-net0916%40thread.v2?"),
        |_| Reply::json(403, json!({ "message": "refused" })),
    );
    let refused = async {
        assert!(
            chat::roster_after_push(chat).await,
            "the refused roster read left the open chat as it was"
        );
    };
    assert!(
        !seen_after_a_held_page(&server, chat, false, refused).await,
        "the read's Seen from before the roster push came back"
    );
    assert_eq!(api::messages::kept_seen_rule(chat), None);
    // The next page-only read: still none.
    assert!(
        !seen_after_a_held_page(&server, chat, false, async {}).await,
        "the next page-only read brought the Seen back"
    );
}

/// TASK-0916 (Codex on #980): as above, but the page has answered and my
/// message's picture is still on its way (the read's last wait) when the
/// refused roster read takes the Seen back: the read shows none. Without
/// the roster push the Seen stays.
#[tokio::test]
async fn a_seen_taken_back_while_a_picture_loads_doesnt_come_back() {
    let server = MockServer::start();
    server.mint_tokens();
    let _client = server.sign_in();
    let kept = "19:seen-kept-picture-net0916@thread.v2";
    seen_kept_for(kept);
    assert!(
        seen_after_a_held_page(&server, kept, true, async {}).await,
        "a page-only read with a picture lost the Seen it had"
    );
    let chat = "19:seen-taken-picture-net0916@thread.v2";
    seen_kept_for(chat);
    server.on(
        "GET",
        &format!("{CHAT_SVC}/v1/threads/19%3Aseen-taken-picture-net0916%40thread.v2?"),
        |_| Reply::json(403, json!({ "message": "refused" })),
    );
    let refused = async {
        assert!(chat::roster_after_push(chat).await);
    };
    assert!(
        !seen_after_a_held_page(&server, chat, true, refused).await,
        "the Seen came back after the picture loaded"
    );
    assert_eq!(api::messages::kept_seen_rule(chat), None);
}

/// TASK-0916 (Codex on #980): a Seen the open chat shows is taken back
/// when the roster push gives no rule (the refused roster read): the kept
/// timeline shows none, and says it changed.
#[test]
fn a_shown_seen_is_taken_back() {
    let chat = "19:seen-shown-net0916@thread.v2";
    let mine = |id: &str, seen: bool| api::messages::MessageView {
        id: id.into(),
        mine: true,
        seen,
        ..Default::default()
    };
    server_timelines()
        .lock()
        .unwrap()
        .insert(chat.into(), vec![mine("10", true), mine("20", false)]);
    assert!(take_back_seen(chat));
    let t = server_timelines().lock().unwrap().remove(chat).unwrap();
    assert!(t.iter().all(|m| !m.seen));
    assert!(!take_back_seen(chat), "no timeline: nothing shown");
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
    let row = |last: Option<String>| RowNow {
        last,
        thread: None,
        read_at: list_read_at(),
    };
    // (Each on the heap: this many loads in one test's own state overflow
    // its thread's stack in a debug build.)
    let open = |last: Option<String>| Box::pin(load_messages(chat.into(), false, false, row(last)));
    // The chat list read in this run.
    note_list_read(losses_now());

    // A full read the first time, kept on disk with what an open needs.
    let before = reads();
    open(newest.clone()).await.unwrap();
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
    let json = open(newest.clone()).await.unwrap().0;
    assert_eq!((pages(), horizons(), reads()), (1, 2, after_full));
    assert!(json.contains("m1797800000101"), "{json}");
    assert!(kept_pages().lock().unwrap().contains_key(chat));
    // The next start: a copy kept on disk without its newest page's
    // syncState (this page gave none) could miss an older message edited
    // or deleted while OST was closed, so it is read in full.
    new_start();
    let before = reads();
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 2);
    assert!(full(before), "{:?}", reads());

    // A newer message while it wasn't open (the row's newest is another):
    // read in full.
    let before = reads();
    open(Some("1797800000102".into())).await.unwrap();
    assert_eq!(pages(), 3);
    assert!(full(before), "{:?}", reads());
    // A push named it: read in full, and current again after that read.
    note_chats_pushed(&[chat.to_string()]);
    let before = reads();
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 4);
    assert!(full(before), "{:?}", reads());
    let after_full = reads();
    open(newest.clone()).await.unwrap();
    assert_eq!((pages(), reads()), (4, after_full));
    // Pushes lost since the copy's load: read in full; that read is current
    // until another loss (no list read needed: the loss every start's first
    // Trouter connect reports came before it, the live check of 2026-12-21).
    note_pushes_lost();
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 5);
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 5);
    note_pushes_lost();
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 6);
    // A write of ours to the chat (a delete here; an edit the same): its
    // reload reads in full, not the copy from before it (Codex on #824).
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 6);
    server.json("DELETE", &format!("{conv}/messages/"), 200, json!({}));
    api::messages::delete_message(&_client, chat, "1797800000100")
        .await
        .unwrap();
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 7);
    open(newest).await.unwrap();
    assert_eq!(pages(), 7);

    // A row naming a message no page returns (the 2026-12-21 14:12
    // re-check: 3 of 5 chats): its copy is current while the row still
    // names what it named at the load; a newer one there reads in full.
    let hidden = Some("1797800000150".to_string());
    open(hidden.clone()).await.unwrap();
    assert_eq!(pages(), 8);
    open(hidden).await.unwrap();
    assert_eq!(pages(), 8);
    open(Some("1797800000160".into())).await.unwrap();
    assert_eq!(pages(), 9);

    // Remove chat history (Codex on #824): the write alone makes the copy
    // stale, so the next open reads in full; and a removal forgets what is
    // kept of the messages, in memory and on disk, so a save on its way from
    // before can't bring the file back.
    let newest = Some("1797800000160".to_string());
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 9);
    server.json("PUT", &format!("{conv}/properties"), 200, json!({}));
    let at = 1_797_800_000_160;
    api::msgactions::clear_chat_history(&_client, chat, at)
        .await
        .unwrap();
    open(newest.clone()).await.unwrap();
    assert_eq!(pages(), 10);
    let owner = format!("8:orgid:{ME_OID}");
    for _ in 0..50 {
        if crate::timeline_cache::load(chat, &owner).is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(crate::timeline_cache::load(chat, &owner).is_some());
    let late = crate::timeline_cache::snapshot();
    forget_removed_history(chat, at);
    assert!(!server_timelines().lock().unwrap().contains_key(chat));
    assert!(!older_pages().lock().unwrap().contains_key(chat));
    assert!(!open_extras().lock().unwrap().contains_key(chat));
    assert!(crate::timeline_cache::load(chat, &owner).is_none());
    let removed = api::messages::MessageView {
        id: "1797800000100".into(),
        kind: "message".into(),
        ..Default::default()
    };
    crate::timeline_cache::save(
        crate::timeline_cache::generation(),
        late,
        chat,
        &owner,
        &[removed],
    );
    assert!(
        crate::timeline_cache::load(chat, &owner).is_none(),
        "a save from before the removal brought the file back"
    );

    // A row naming no message (a meeting chat with only calls in it: its
    // lastMessage is empty, in Teams' own store too; the re-check of
    // 2026-12-22 read 3 of 5 warm opens in full for it): its copy is
    // current while the row still names none.
    let nothing = || Some(String::new());
    open(nothing()).await.unwrap();
    assert_eq!(pages(), 11);
    open(nothing()).await.unwrap();
    assert_eq!(pages(), 11);
    // A message there since: read in full.
    open(Some("1797800000170".into())).await.unwrap();
    assert_eq!(pages(), 12);
    // No row at all (a chat the list doesn't hold): read in full, always.
    for read in [13, 14] {
        open(None).await.unwrap();
        assert_eq!(pages(), read);
    }
    // A row naming none at the load, then its first message while OST was
    // closed: the next start reads it (in full here, this page gave no
    // syncState), not the copy from before it.
    open(nothing()).await.unwrap();
    open(nothing()).await.unwrap();
    assert_eq!(pages(), 15);
    new_start();
    let before = reads();
    open(Some("1797800000180".into())).await.unwrap();
    assert_eq!(pages(), 16);
    assert!(full(before), "{:?}", reads());

    *crate::timeline_cache::TEST_DIR.lock().unwrap() = None;
    let _ = std::fs::remove_dir_all(&dir);
}

/// A history removed while the chat service holds calls goes with the time
/// of its press at every try, through the hold and a second 429: a message
/// that comes meanwhile isn't removed with it. The chat is listed again for
/// it, its push stays, and the chat shows it, without what was removed
/// (TASK-1179; Codex on #1155).
#[tokio::test]
async fn a_message_that_comes_while_a_removal_waits_stays() {
    use crate::user_actions::{Kind, TEST_LOCK, Waiting, press, reset_for_test, run_as};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    let _turn = KEPT_OPEN_TURN.lock().await;
    let _one = TEST_LOCK.lock().await;
    reset_for_test(None);
    let server = MockServer::start();
    server.sign_in();
    let chat = "19:cleared-net1179@thread.v2";
    let seg = "19%3Acleared-net1179%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    let message = |id: i64, words: &str| {
        json!({ "id": id.to_string(), "messagetype": "RichText/Html", "content": format!("<p>{words}</p>"),
                "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "Bee",
                "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": id.to_string() })
    };
    let view = |id: i64| api::messages::MessageView {
        id: id.to_string(),
        kind: "message".into(),
        ..Default::default()
    };
    let before = teams_cli::clock::now_ms() - 60_000;
    let page = Arc::new(Mutex::new(vec![message(before, "the old words")]));
    let cleared = Arc::new(Mutex::new(None::<i64>));
    // The service: throttled at the first request, then it takes the cutoff.
    let (cutoff, tries) = (cleared.clone(), std::sync::atomic::AtomicUsize::new(0));
    server.on("PUT", &format!("{conv}/properties"), move |r| {
        if tries.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            return Reply::status(429).header("Retry-After", "1");
        }
        *cutoff.lock().unwrap() = r.json()["clearHistoryTime"].as_i64();
        Reply::status(200)
    });
    let shown = page.clone();
    server.on("GET", &format!("{conv}/messages"), move |_| {
        Reply::json(
            200,
            json!({ "messages": *shown.lock().unwrap(), "_metadata": {} }),
        )
    });
    let facts = cleared.clone();
    server.on("GET", &format!("{conv}?"), move |_| {
        let at = facts.lock().unwrap().map(|t| t.to_string());
        Reply::json(
            200,
            json!({ "id": chat, "properties": { "clearHistoryTime": at } }),
        )
    });
    server.json(
        "GET",
        &format!("{conv}/rcmetadata"),
        200,
        json!({ "rcMetadataList": [] }),
    );
    server.json(
        "GET",
        &thread,
        200,
        json!({ "id": chat, "version": "1", "consumptionhorizons": [], "members": [], "properties": {} }),
    );

    // The chat service holds calls; the history is removed; a message comes.
    api::client::chat_gate::note(&conv, 429, Some(Duration::from_secs(1)));
    let account = crate::user_actions::me().unwrap();
    let pressed = press(Some(Waiting::new(
        Kind::ClearHistory,
        chat,
        "Team A",
        &account,
    )));
    let at = pressed.at_ms();
    let run = run_as(pressed, |c| async move {
        api::msgactions::clear_chat_history(&c, chat, at).await
    });
    let comes = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(server.requests_to(&conv).is_empty(), "held");
        let new = teams_cli::clock::now_ms();
        page.lock()
            .unwrap()
            .insert(0, message(new, "the new words"));
        pushed_messages().lock().unwrap().insert(
            chat.into(),
            vec![(Instant::now(), view(before)), (Instant::now(), view(new))],
        );
        new
    };
    let (done, new) = tokio::join!(run, comes);
    assert!(done.is_ok(), "{done:?}");
    let sent: Vec<serde_json::Value> = server
        .requests_to(&format!("{conv}/properties"))
        .iter()
        .map(|r| r.json())
        .collect();
    assert_eq!(
        sent,
        [
            json!({ "clearHistoryTime": at }),
            json!({ "clearHistoryTime": at })
        ],
        "every try has the time of the press"
    );
    // Listed again for the new message: the list's own rule, hidden until
    // something newer than the cutoff (hidden_until_newer).
    assert!(cleared.lock().unwrap().is_some_and(|cutoff| cutoff < new));
    // Its push stays, the removed one's goes.
    forget_removed_history(chat, at);
    let pushed: Vec<String> = pushed_messages()
        .lock()
        .unwrap()
        .remove(chat)
        .unwrap_or_default()
        .into_iter()
        .map(|(_, m)| m.id)
        .collect();
    assert_eq!(pushed, [new.to_string()]);
    // Opened: the new message alone.
    let (json, _, _) = load_messages(chat.into(), false, false, RowNow::default())
        .await
        .unwrap();
    assert!(json.contains("the new words"), "{json}");
    assert!(!json.contains("the old words"), "{json}");
    cleared_history().lock().unwrap().remove(chat);
}

/// TASK-0917 (Codex on #824): an edit pushed before a warm open began but
/// made ready while it ran (the open's select_chat had forgotten the visit's
/// page time, so the push waited for a page) is in the opened chat, whether
/// it was made ready during the read-horizons request (the first merge) or
/// while the pictures loaded (the merge as the timeline is kept): a warm open
/// merges the pushes since its messages were last read, not since it began.
/// Pushes applied in place before a warm open are merged again then, in
/// arrival order: the newest text stays, and the messages aren't read again.
#[tokio::test]
async fn a_push_made_ready_during_a_warm_open_is_in_the_chat() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    let _client = server.sign_in();
    let chat = "19:kept-push-net0917@thread.v2";
    let seg = "19%3Akept-push-net0917%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    // (A picture never in the picture cache: fetched by every load, 404.)
    let pic = "0-wus-d1-keptpush0917";
    let picture_url = format!("https://us-api.asm.skype.com/v1/objects/{pic}/views/imgo");
    let message = |id: &str, content: String| {
        json!({ "id": id, "messagetype": "RichText/Html", "content": content,
                "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "Bee",
                "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": id })
    };
    server.json(
        "GET",
        &format!("{conv}/messages"),
        200,
        json!({ "messages": [
            message("1797800000201", format!(
                "<p>m201</p><img src=\"{picture_url}\" width=\"240\" height=\"180\" \
                 itemtype=\"http://schema.skype.com/AMSImage\" itemid=\"{pic}\">")),
            message("1797800000200", "<p>m200</p>".into())], "_metadata": {} }),
    );
    server.json(
        "GET",
        &format!("{conv}?"),
        200,
        json!({ "id": chat, "properties": {} }),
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
    // A request held, when asked to, until let go: (hold, entered, go).
    type Gate = (Arc<AtomicBool>, Arc<AtomicBool>, Arc<AtomicBool>);
    let gate = || -> Gate {
        (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        )
    };
    let wait_at = |g: &Gate| {
        if g.0.load(Ordering::SeqCst) {
            g.1.store(true, Ordering::SeqCst);
            let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while !g.2.load(Ordering::SeqCst) && std::time::Instant::now() < until {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
    };
    let (horizons_gate, picture_gate) = (gate(), gate());
    {
        let g = horizons_gate.clone();
        let chat = chat.to_string();
        server.on("GET", &format!("{thread}/consumptionhorizons"), move |_| {
            wait_at(&g);
            Reply::json(
                200,
                json!({ "id": chat, "version": "1", "consumptionhorizons": [] }),
            )
        });
        let g = picture_gate.clone();
        server.on("GET", &picture_url, move |_| {
            wait_at(&g);
            Reply::status(404)
        });
    }
    let dir = std::env::temp_dir().join(format!("ost-kept-push-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    *crate::timeline_cache::TEST_DIR.lock().unwrap() = Some(dir.clone());
    let pages = || {
        server
            .requests_to(&format!("{conv}/messages"))
            .iter()
            .filter(|r| r.method == "GET")
            .count()
    };
    let row = || RowNow {
        last: Some("1797800000201".to_string()),
        thread: None,
        read_at: list_read_at(),
    };
    let edited = |text: &str| api::messages::MessageView {
        id: "1797800000200".into(),
        client_message_id: "c1797800000200".into(),
        kind: "message".into(),
        sender_mri: "8:orgid:bbbb".into(),
        text: text.into(),
        html: format!("<p>{text}</p>"),
        ..Default::default()
    };
    // A warm open during which `text`'s push (arrived before it began) is
    // made ready while `g`'s request is held: the open's JSON.
    let open_with_push_at = |g: &Gate, text: &'static str, version: u64| {
        let g = g.clone();
        async move {
            let arrived = std::time::Instant::now();
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            // (The open's select_chat: the visit's page time forgotten.)
            kept_pages().lock().unwrap().remove(chat);
            g.0.store(true, Ordering::SeqCst);
            let (opened, ()) =
                tokio::join!(load_messages(chat.into(), false, false, row()), async {
                    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
                    while !g.1.load(Ordering::SeqCst) {
                        assert!(
                            std::time::Instant::now() < until,
                            "the held request wasn't asked for"
                        );
                        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                    }
                    // Made ready now: it waits for a page.
                    assert!(
                        apply_pushed_to_open(chat, &[(edited(text), Some(version))], None, arrived)
                            .is_none()
                    );
                    g.2.store(true, Ordering::SeqCst);
                });
            g.0.store(false, Ordering::SeqCst);
            opened.unwrap().0
        }
    };
    note_list_read(losses_now());
    load_messages(chat.into(), false, false, row())
        .await
        .unwrap();
    assert_eq!(pages(), 1);

    // Made ready during the read-horizons request (the first merge).
    let json = open_with_push_at(&horizons_gate, "edited once", 2).await;
    assert!(json.contains("edited once"), "the first merge: {json}");
    // Made ready while the pictures loaded (the merge as it is kept).
    let json = open_with_push_at(&picture_gate, "edited twice", 3).await;
    assert!(json.contains("edited twice"), "the kept merge: {json}");
    assert_eq!(pages(), 1);

    // Edited again while it was open (in place), then opened warm again:
    // the pushes since the read are merged again, the newest last.
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let now = std::time::Instant::now();
    assert!(
        apply_pushed_to_open(chat, &[(edited("edited three times"), Some(4))], None, now).is_some()
    );
    kept_pages().lock().unwrap().remove(chat);
    let json = load_messages(chat.into(), false, false, row())
        .await
        .unwrap()
        .0;
    assert!(json.contains("edited three times"), "{json}");
    assert!(
        !json.contains("edited twice") && !json.contains("edited once"),
        "{json}"
    );
    assert_eq!(pages(), 1);

    pushed_messages().lock().unwrap().remove(chat);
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
        read_at: list_read_at(),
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

/// TASK-0917 (Codex on #824): a chat dropped from this run's kept timelines
/// (32 others opened since) and opened again shows its copy from disk first;
/// that copy is its newest messages only, so the open reads in full and the
/// older link is there again, not a warm open that ends at the copy's last.
#[tokio::test]
async fn a_chat_dropped_from_the_kept_timelines_opens_in_full() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    let _client = server.sign_in();
    let chat = "19:kept-dropped-net0917@thread.v2";
    let seg = "19%3Akept-dropped-net0917%40thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}");
    let thread = format!("{CHAT_SVC}/v1/threads/{seg}");
    let older = format!("{conv}/messages?startTime=1&syncState=older-dropped0917");
    // (What OST keeps of that link: its syncState token.)
    let older_token = "older-dropped0917";
    // (More messages than a copy on disk keeps, newest first.)
    let keep = crate::timeline_cache::KEEP_MESSAGES as u64;
    let messages: Vec<_> = (0..keep + 5)
        .rev()
        .map(|i| {
            let id = (1_797_800_100_000 + i).to_string();
            json!({ "id": id, "messagetype": "RichText/Html", "content": format!("<p>m{id}</p>"),
                    "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "Bee",
                    "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": id })
        })
        .collect();
    let newest = Some((1_797_800_100_000 + keep + 4).to_string());
    server.json(
        "GET",
        &format!("{conv}/messages"),
        200,
        json!({ "messages": messages, "_metadata": { "backwardLink": older } }),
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
    let dir = std::env::temp_dir().join(format!(
        "ost-kept-dropped-{}",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    *crate::timeline_cache::TEST_DIR.lock().unwrap() = Some(dir.clone());
    let owner = format!("8:orgid:{ME_OID}");
    let pages = || {
        server
            .requests_to(&format!("{conv}/messages"))
            .iter()
            .filter(|r| r.method == "GET")
            .count()
    };
    let older_link = || {
        older_pages()
            .lock()
            .unwrap()
            .get(chat)
            .and_then(|(_, o)| o.clone())
    };
    let row = || RowNow {
        last: newest.clone(),
        thread: None,
        read_at: list_read_at(),
    };
    note_list_read(losses_now());

    // The first open reads in full, with the older link, kept on disk.
    load_messages(chat.into(), false, false, row())
        .await
        .unwrap();
    assert_eq!(pages(), 1);
    assert_eq!(older_link().as_deref(), Some(older_token));
    let kept_on_disk =
        || crate::timeline_cache::load_open(chat, &owner).is_some_and(|(_, open)| open.is_some());
    for _ in 0..50 {
        if kept_on_disk() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(kept_on_disk());

    // 32 other chats opened since: this one's timeline goes from this run.
    for i in 0..=KEPT_TIMELINES {
        keep_timeline(&format!("19:kept-dropped-other{i}-net0917@thread.v2"));
    }
    assert!(!server_timelines().lock().unwrap().contains_key(chat));
    // Opened again, unchanged: its copy from disk shown first, as
    // select_chat does (the newest KEEP_MESSAGES only)...
    let preview = crate::timeline_cache::load(chat, &owner).unwrap();
    assert_eq!(preview.len(), crate::timeline_cache::KEEP_MESSAGES);
    server_timelines()
        .lock()
        .unwrap()
        .entry(chat.to_string())
        .or_insert(preview);
    kept_pages().lock().unwrap().remove(chat);
    // ... and the open reads in full: the older link is there again.
    let json = load_messages(chat.into(), false, false, row())
        .await
        .unwrap()
        .0;
    assert_eq!(pages(), 2, "read in full, not warm from the copy on disk");
    assert_eq!(older_link().as_deref(), Some(older_token));
    assert!(
        json.contains(&format!("m{}", 1_797_800_100_000u64)),
        "the oldest read"
    );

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

/// TASK-0917's request counts, held in CI: three chats (an ordinary group
/// chat, a 1:1 whose thread answers 404, and a chat whose list row names a
/// message no page returns), each read in full in an earlier run, then
/// opened cold (the first open after a start) and warm (again in the run).
/// Exactly these go out: cold, the messages delta and the read horizons
/// (the 1:1 its pins too: its thread version can't be trusted), then, its
/// messages on screen, the conversation and the saved marks; warm, only the
/// read horizons. No page either time. (A later change that brings the page
/// read back fails here.) And what the group's cold open asks once pushes were
/// lost: whether the list was read again since, and for whose row (TASK-1376).
#[tokio::test]
async fn cold_and_warm_opens_send_exactly_these_requests() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    let _client = server.sign_in();
    let one_to_one = format!("19:{ME_OID}_c0c0c0c0-0917-0917-0917-c0c0c0c0c0c0@unq.gbl.spaces");
    let chats: [(&str, String, &str, &str); 3] = [
        (
            "group",
            "19:counts-group-net0917@thread.v2".into(),
            "1797800000101",
            "3/3",
        ),
        ("1:1", one_to_one, "1797800000101", ""),
        (
            "hidden last",
            "19:counts-hidden-net0917@thread.v2".into(),
            "1797800000999",
            "4/4",
        ),
    ];
    let enc = |id: &str| id.replace(':', "%3A").replace('@', "%40");
    let message = |id: &str| {
        json!({ "id": id, "messagetype": "RichText/Html", "content": format!("<p>m{id}</p>"),
                "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "Bee",
                "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": id })
    };
    for (_, chat, _, _) in &chats {
        let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{}", enc(chat));
        let thread = format!("{CHAT_SVC}/v1/threads/{}", enc(chat));
        let delta = format!(
            "{CHAT_SVC}/v1/users/ME/conversations/{chat}/messages?startTime=1&syncState=counts"
        );
        server.json(
            "GET",
            &format!("{conv}/messages"),
            200,
            json!({ "messages": [message("1797800000101"), message("1797800000100")],
                    "_metadata": { "syncState": delta } }),
        );
        server.json(
            "GET",
            &delta,
            200,
            json!({ "messages": [], "_metadata": { "syncState": delta } }),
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
        if chat.ends_with("@unq.gbl.spaces") {
            server.json(
                "GET",
                &format!("{thread}?"),
                404,
                json!({ "errorCode": 404 }),
            );
        } else {
            server.json(
                "GET",
                &format!("{thread}?"),
                200,
                json!({ "members": [{ "id": "8:orgid:bbbb" }, { "id": format!("8:orgid:{ME_OID}") }], "properties": {} }),
            );
        }
    }
    let dir =
        std::env::temp_dir().join(format!("ost-open-counts-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    *crate::timeline_cache::TEST_DIR.lock().unwrap() = Some(dir.clone());
    let owner = format!("8:orgid:{ME_OID}");
    // (Each chat's requests by kind, reads only.)
    let reads = |chat: &str| {
        let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{}", enc(chat));
        let thread = format!("{CHAT_SVC}/v1/threads/{}", enc(chat));
        let n = |p: &str| {
            server
                .requests_to(p)
                .iter()
                .filter(|r| r.method == "GET")
                .count()
        };
        [
            ("page", n(&format!("{conv}/messages"))),
            (
                "delta",
                n(&format!(
                    "{CHAT_SVC}/v1/users/ME/conversations/{chat}/messages"
                )),
            ),
            ("conversation", n(&format!("{conv}?"))),
            ("thread", n(&format!("{thread}?"))),
            ("read horizons", n(&format!("{thread}/consumptionhorizons"))),
            ("saved marks", n(&format!("{conv}/rcmetadata"))),
        ]
    };
    let sent = |before: [(&str, usize); 6], chat: &str| {
        let after = reads(chat);
        before
            .iter()
            .zip(after.iter())
            .filter(|(b, a)| a.1 > b.1)
            .map(|(b, a)| format!("{} {}", b.0, a.1 - b.1))
            .collect::<Vec<_>>()
    };
    let row = |last: &str, thread: &str| RowNow {
        last: Some(last.into()),
        thread: (!thread.is_empty()).then(|| thread.to_string()),
        read_at: list_read_at(),
    };
    let new_start = |chat: &str| {
        server_timelines().lock().unwrap().remove(chat);
        open_extras().lock().unwrap().remove(chat);
        older_pages().lock().unwrap().remove(chat);
        newest_seen().lock().unwrap().remove(chat);
        forget_run_loads(chat);
    };
    note_list_read(losses_now());

    // An earlier run's full reads, kept on disk with their syncStates.
    for (_, chat, last, thread) in &chats {
        load_messages(chat.clone(), false, false, row(last, thread))
            .await
            .unwrap();
    }
    for _ in 0..50 {
        if chats.iter().all(|(_, chat, _, _)| {
            crate::timeline_cache::load_open(chat, &owner).is_some_and(|(_, o)| o.is_some())
        }) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    // (Every load's own copy written: a later one can't be overtaken.)
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    for (kind, chat, last, thread) in &chats {
        new_start(chat.as_str());
        // Cold: the first open after a start.
        // (Selected: select_chat forgets where it was read to, which the
        // start's list read gives.)
        read_at_open().lock().unwrap().remove(chat);
        api::messages::remember_read_position(chat, 1);
        let before = reads(chat.as_str());
        load_messages(chat.clone(), false, false, row(last, thread))
            .await
            .unwrap();
        let cold = sent(before, chat.as_str());
        let pins: &[&str] = if thread.is_empty() {
            &["thread 1"]
        } else {
            &[]
        };
        let mut want = vec!["delta 1"];
        want.extend(pins);
        want.push("read horizons 1");
        assert_eq!(cold, want, "{kind}: cold");
        let before = reads(chat.as_str());
        assert!(open_kept::loaded(chat));
        open_kept::after_load(chat).await;
        let late = sent(before, chat.as_str());
        assert_eq!(
            late,
            ["conversation 1", "saved marks 1"],
            "{kind}: cold, on screen"
        );
        // Warm: again in this run.
        let before = reads(chat.as_str());
        load_messages(chat.clone(), false, false, row(last, thread))
            .await
            .unwrap();
        assert_eq!(
            sent(before, chat.as_str()),
            ["read horizons 1"],
            "{kind}: warm"
        );
    }

    // The push service's report of lost pushes, after the start's list read
    // (TASK-1376): nothing kept of the group counts until the list is read
    // again, and then by the new list's stamp, not by a row from before it.
    let (_, chat, last, thread) = &chats[0];
    let all = [
        "delta 1",
        "conversation 1",
        "thread 1",
        "read horizons 1",
        "saved marks 1",
    ];
    let kept = ["delta 1", "read horizons 1"];
    let read_again = ["delta 1", "thread 1", "read horizons 1"];
    // (What, the row's stamp, whether the list is read again before the row
    // is taken, or after it, or an older read's rows come last; what goes out.)
    let cases: [(&str, &str, [bool; 3], &[&str]); 5] = [
        ("not read again", thread, [false, false, false], &all),
        (
            "a row from before the new list",
            thread,
            [false, true, false],
            &all,
        ),
        (
            "the new list, nothing changed",
            thread,
            [true, false, false],
            &kept,
        ),
        (
            "an older list's rows after it",
            thread,
            [true, false, true],
            &all,
        ),
        (
            "the new list, changed",
            "3/4",
            [true, false, false],
            &read_again,
        ),
    ];
    for (what, stamp, [before, after, older], want) in cases {
        new_start(chat);
        read_at_open().lock().unwrap().remove(chat);
        api::messages::remember_read_position(chat, 1);
        note_pushes_lost();
        if before {
            note_list_read(losses_now());
        }
        if older {
            note_list_read(losses_now() - 1);
        }
        let r = row(last, stamp);
        if after {
            note_list_read(losses_now());
        }
        let then = reads(chat);
        Box::pin(load_messages(chat.clone(), false, false, r))
            .await
            .unwrap();
        assert_eq!(sent(then, chat), want, "after lost pushes: {what}");
        // (Its late reads made, and its copy on disk written, before the next
        // one's start.)
        if open_kept::loaded(chat) {
            open_kept::after_load(chat).await;
        }
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    }
    note_list_read(losses_now());

    *crate::timeline_cache::TEST_DIR.lock().unwrap() = None;
    let _ = std::fs::remove_dir_all(&dir);
}

/// TASK-1376: the chat list's read more after lost pushes asks for the list
/// once and for nothing of your settings, which the service gives an account
/// only so many times; your favorites stay as last read.
#[tokio::test]
async fn the_list_read_after_lost_pushes_reads_no_settings() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    let _client = server.sign_in();
    let chat = "19:after-loss-net1376@thread.v2";
    let list = format!("{CHAT_SVC}/v1/users/ME/conversations?view=mychats");
    let settings = format!("{CHAT_SVC}/v1/users/ME/properties");
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me",
        200,
        json!({ "id": ME_OID, "displayName": "Test Me" }),
    );
    server.json(
        "GET",
        &list,
        200,
        json!({ "conversations": [{
            "id": chat,
            "threadProperties": { "threadType": "chat", "topic": "After a loss", "version": "3", "rosterVersion": "2" },
            "properties": {},
            "lastMessage": {
                "id": "1797900000100", "messagetype": "Text", "content": "hello",
                "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "Bee",
                "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": "1797900000100"
            }
        }] }),
    );
    server.json(
        "GET",
        &settings,
        200,
        json!({ "favorites": format!("{{\"{chat}\":1}}") }),
    );
    let asked = || {
        (
            server.requests_to(&list).len(),
            server.requests_to(&settings).len(),
        )
    };
    let row = |o: &Overview| {
        let c = o.chats.iter().find(|c| c["id"] == chat).expect("its row");
        (c["favorite"].clone(), c["threadVersion"].clone())
    };
    let want = (json!(true), json!("3/2"));
    let start = load_overview().await.unwrap();
    assert_eq!(row(&start), want);
    assert_eq!(asked(), (1, 1));
    note_pushes_lost();
    let again = load_overview_as(true).await.unwrap();
    assert_eq!(row(&again), want);
    assert_eq!(asked(), (2, 1), "the list alone");
    // (Which read each list's rows are of.)
    assert_eq!(again.losses, Some(losses_now()));
    assert_eq!(start.losses, Some(losses_now() - 1));
}

/// 0.6.1 (S4): a rich message goes to the chat it was sent in, with what
/// its box set then (quote, delivery option, schedule), though another
/// chat is clicked while its pictures upload. (Before: the upload's end
/// read the chat shown and the box again: the message went to the other
/// chat, and a scheduled one at once.)
#[tokio::test]
async fn a_rich_message_goes_to_the_chat_it_was_sent_in() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let a = "19:rich-a-net061@thread.v2";
    let b = "19:rich-b-net061@thread.v2";
    let url = |c: &str| {
        format!(
            "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
            c.replace(':', "%3A").replace('@', "%40")
        )
    };
    for c in [a, b] {
        server.json("POST", &url(c), 201, json!({ "OriginalArrivalTime": 1 }));
    }
    let later = teams_cli::clock::now_ms() + 3_600_000;
    let quote = api::messages::Quote {
        message_id: "1797900000001".into(),
        sender_mri: "8:orgid:bbbb".into(),
        sender_name: "Bee".into(),
        preview: "the question".into(),
    };
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    chat.reply_quote = Some(quote.clone());
    chat.next_importance = "urgent".into();
    chat.next_schedule_ms = Some(later);
    // Send, in chat A: a pasted picture starts uploading...
    let send = chat.rich_send("<p>hello A</p>".into(), Vec::new()).unwrap();
    // ... chat B is clicked meanwhile ...
    chat.select_for_tests(b);
    // ... and the upload ends (its references set for the message).
    chat.next_ams_refs = vec!["0-pic-net061".into()];
    let (o, schedule) = chat.finish_rich(send, &[]).unwrap();
    assert_eq!(o.conversation_id, a);
    assert_eq!(schedule, Some(later), "its schedule kept");
    let _ = api::outbox::post(&o).await;
    assert!(server.requests_to(&url(b)).is_empty(), "nothing to B");
    let sent = server.requests_to(&url(a));
    assert_eq!(sent.len(), 1);
    let body = sent[0].json();
    assert_eq!(
        body["content"],
        format!("{}<p>hello A</p>", api::messages::quote_html(&quote))
    );
    assert_eq!(body["properties"]["importance"], "urgent");
    assert_eq!(body["amsreferences"], json!(["0-pic-net061"]));
}

/// 0.6.1 (S5, S6): a notification banner's quick reply to another chat
/// takes nothing the compose box set for the open one (its quote, delivery
/// option, schedule, Loop component, link preview, app card, post fields):
/// its text alone, to that chat; and the box keeps what it set. (Before:
/// enqueue took them all, and outgoing() cloned the preview and card.)
#[tokio::test]
async fn a_banner_reply_takes_nothing_the_compose_box_set() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let a = "19:banner-a-net061@thread.v2";
    let x = "19:banner-x-net061@thread.v2";
    let url = |c: &str| {
        format!(
            "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
            c.replace(':', "%3A").replace('@', "%40")
        )
    };
    for c in [a, x] {
        server.json("POST", &url(c), 201, json!({ "OriginalArrivalTime": 1 }));
    }
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    chat.reply_quote = Some(api::messages::Quote {
        message_id: "1797900000002".into(),
        sender_mri: "8:orgid:bbbb".into(),
        sender_name: "Bee".into(),
        preview: "for A".into(),
    });
    chat.next_importance = "urgent".into();
    chat.next_schedule_ms = Some(teams_cli::clock::now_ms() + 3_600_000);
    chat.next_url_preview = Some(teams_cli::api::url_preview::UrlPreview {
        url: "https://example.com/for-a".into(),
        title: "For A".into(),
        enabled: true,
        ..Default::default()
    });
    chat.next_app_card = Some(teams_cli::api::link_unfurl::AppCard {
        url: "https://example.com/card-for-a".into(),
        app_id: "app-for-a".into(),
        ..Default::default()
    });
    let o = chat.banner_outgoing(x, "on my way").unwrap();
    assert_eq!(o.conversation_id, x);
    assert!(o.quote.is_none() && o.importance.is_empty() && o.loop_component.is_none());
    assert!(o.url_preview.is_none() && !o.url_preview_on_send && o.app_card.is_none());
    let _ = api::outbox::post(&o).await;
    assert!(server.requests_to(&url(a)).is_empty(), "nothing to A");
    let sent = server.requests_to(&url(x));
    assert_eq!(sent.len(), 1);
    let body = sent[0].json();
    assert_eq!(body["content"], api::outbox::plain_html("on my way"));
    assert_eq!(body["properties"]["importance"], "");
    assert_eq!(body["properties"]["links"], "[]");
    // The box keeps what it set for its own chat.
    let kept = chat.take_compose();
    assert!(kept.quote.is_some() && kept.importance == "urgent" && kept.schedule_ms.is_some());
    assert!(kept.url_preview.is_some() && kept.app_card.is_some());
}

/// 0.6.1 (S5): a channel window's new post takes the post fields its
/// composer set, and no link preview or app card of the main window's.
#[tokio::test]
async fn a_channel_window_post_takes_no_preview_of_the_main_window() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let channel = "19:post-net061@thread.tacv2";
    let url = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
        channel.replace(':', "%3A").replace('@', "%40")
    );
    server.json("POST", &url, 201, json!({ "OriginalArrivalTime": 1 }));
    let mut chat = super::super::chat::ChatRust::showing_for_tests("19:main-net061@thread.v2");
    chat.next_url_preview = Some(teams_cli::api::url_preview::UrlPreview {
        url: "https://example.com/main".into(),
        title: "Main".into(),
        enabled: true,
        ..Default::default()
    });
    chat.next_app_card = Some(teams_cli::api::link_unfurl::AppCard {
        url: "https://example.com/main-card".into(),
        app_id: "app-main".into(),
        ..Default::default()
    });
    let o = chat.channel_post_outgoing(channel, "<p>news</p>".into(), String::new(), None);
    assert!(o.url_preview.is_none() && !o.url_preview_on_send && o.app_card.is_none());
    let _ = api::outbox::post(&o).await;
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    let body = sent[0].json();
    assert_eq!(body["content"], "<p>news</p>");
    assert_eq!(body["properties"]["links"], "[]");
}

/// A listed legacy channel (#404) through 0.6.1's outgoing builders: a
/// post there is the channel's (in_channel, which the outbox needs to send
/// its post fields and its other channels), keeps its post fields, and
/// goes to channels only among its others; the same suffix the teams list
/// doesn't name is a group chat, with none; a reply in the channel's
/// thread is the channel's too.
#[test]
fn a_listed_legacy_channels_post_keeps_its_post_fields() {
    let legacy = "19:legacy-net061@thread.skype";
    let other = "19:other-net061@thread.skype";
    let unlisted = "19:group-net061@thread.skype";
    let modern = "19:modern-net061@thread.tacv2";
    let post = || {
        super::super::NextPost::from_json(
            &json!({
                "subject": "News",
                "replyPermission": "AuthorAndOwners",
                "crossPost": [legacy, other, unlisted, modern],
            })
            .to_string(),
        )
    };
    let mut chat = super::super::chat::ChatRust::showing_for_tests("19:main-net061@thread.v2");
    chat.teams_for_tests(&json!([{ "channels": [{ "id": legacy }, { "id": other }] }]));
    chat.next_post = post();
    let o = chat.channel_post_outgoing(legacy, "<p>news</p>".into(), String::new(), None);
    assert!(o.in_channel);
    assert_eq!(o.subject, "News");
    assert_eq!(o.reply_permission, "AuthorAndOwners");
    assert_eq!(o.cross_post_channels, [other, modern]);
    chat.next_post = post();
    let o = chat.channel_post_outgoing(unlisted, "<p>news</p>".into(), String::new(), None);
    assert!(!o.in_channel);
    assert!(o.subject.is_empty() && o.reply_permission.is_empty());
    assert!(o.cross_post_channels.is_empty());
    let reply = chat
        .banner_outgoing(&format!("{legacy};messageid=1797900000001"), "thanks")
        .unwrap();
    assert!(reply.in_channel);
    assert!(reply.subject.is_empty());
}

/// 0.6.1 (S4): a rich message whose pictures couldn't upload goes back to
/// the chat it was sent in, never to the one clicked meanwhile: its HTML,
/// pictures, quote, delivery option and schedule as at Send, into that
/// chat's kept draft (it isn't shown), with a draft typed there since after
/// it; and nothing is posted anywhere.
#[tokio::test]
async fn a_rich_message_that_cant_upload_goes_back_to_its_own_chat() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let a = "19:back-a-net061@thread.v2";
    let b = "19:back-b-net061@thread.v2";
    let later = teams_cli::clock::now_ms() + 3_600_000;
    let quote = api::messages::Quote {
        message_id: "1797900000003".into(),
        sender_mri: "8:orgid:bbbb".into(),
        sender_name: "Bee".into(),
        preview: "the question".into(),
    };
    let picture = json!({ "src": "file:///tmp/pasted-net061.png", "kind": "pasted",
        "path": "file:///tmp/pasted-net061.png" });
    let html =
        "<html><body><p>see this</p><img src=\"file:///tmp/pasted-net061.png\" /></body></html>";
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    chat.reply_quote = Some(quote.clone());
    chat.next_importance = "high".into();
    chat.next_schedule_ms = Some(later);
    let send = chat.rich_send(html.into(), vec![picture.clone()]).unwrap();
    chat.select_for_tests(b);
    // B's own box state stays B's.
    chat.next_importance = "urgent".into();
    let back = chat.rich_back(send);
    assert_eq!(back.chat, a);
    assert!(!back.open, "A isn't shown: it goes to A's kept draft");
    let d = back.draft;
    assert_eq!(d["html"], html);
    assert_eq!(d["media"], json!([picture]));
    assert_eq!(d["quote"], serde_json::to_value(&quote).unwrap());
    assert_eq!(d["scheduleAt"], later);
    assert_eq!(d["importance"], "high");
    assert_eq!(chat.next_importance, "urgent");
    // Over the draft typed in A since (formatted, with a picture of its
    // own): the message first, then that draft whole, both pictures kept.
    let newer = json!({ "src": "file:///tmp/newer-net061.png", "kind": "pasted" });
    let kept = Draft {
        text: "and another thing".into(),
        html: "<p>and <b>another</b> thing</p><img src=\"file:///tmp/newer-net061.png\" />".into(),
        media: vec![newer.clone()],
        ..Default::default()
    };
    let draft = super::super::chat::returned_draft(d, kept);
    assert_eq!(draft.text, "see this\nand another thing");
    assert_eq!(
        draft.html,
        "<html><body><p>see this</p><img src=\"file:///tmp/pasted-net061.png\" />\
         <p>and <b>another</b> thing</p><img src=\"file:///tmp/newer-net061.png\" />\
         </body></html>"
    );
    // (RichText's export, as the box sends it: back through the importer,
    // TASK-1020.)
    assert!(!draft.qt_html);
    assert_eq!(draft.quote, Some(quote.clone()));
    assert_eq!(draft.schedule_ms, later);
    assert_eq!(draft.importance, "high");
    assert_eq!(draft.media, vec![picture, newer]);
    // Its quote, delivery option and schedule stay through the box's own
    // saves of it (edited, saved in RichText's form), as after a restart.
    let saved = super::super::chat::saved_draft(
        draft,
        "see this, edited".into(),
        "<p>see this, edited</p>".into(),
        Vec::new(),
        7,
    );
    assert!(!saved.qt_html);
    assert_eq!(saved.quote, Some(quote));
    assert_eq!(saved.schedule_ms, later);
    assert_eq!(saved.importance, "high");
    assert_eq!(saved.html, "<p>see this, edited</p>");
    assert!(
        server
            .requests()
            .iter()
            .all(|r| !(r.method == "POST" && r.url.contains("/messages"))),
        "nothing sent"
    );
    // Still shown when it comes back: to its box (QML's onComposeReturned).
    let mut shown = super::super::chat::ChatRust::showing_for_tests(a);
    let send = shown.rich_send("<p>x</p>".into(), Vec::new()).unwrap();
    assert!(shown.rich_back(send).open);
}

/// 0.6.1 (S4): signed out, or in as another account, while a rich
/// message's pictures upload: the rest of the send doesn't go out under the
/// new sign-in, and nothing goes back into a draft.
#[tokio::test]
async fn a_rich_message_doesnt_go_under_another_sign_in() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let a = "19:session-a-net061@thread.v2";
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    let mut send = chat
        .rich_send("<p>for the first account</p>".into(), Vec::new())
        .unwrap();
    assert_eq!(send.session, teams_cli::auth::session());
    // (The session moved on since Send, as sign-out or sign-in renews it.)
    send.session = send.session.wrapping_sub(1);
    chat.next_ams_refs = vec!["0-pic-session-net061".into()];
    assert!(chat.finish_rich(send.clone(), &[]).is_none());
    assert!(
        chat.next_ams_refs.is_empty(),
        "the upload's references aren't left for the next send"
    );
    // Back with its Send's session: under another sign-in it goes nowhere
    // (back_goes; the state kept here isn't the window's account's).
    let back = chat.rich_back(send);
    assert_ne!(back.session, teams_cli::auth::session());
    assert_eq!(
        super::super::chat::back_goes(false, back.session == teams_cli::auth::session(), || false),
        super::super::chat::BackGoes::Nowhere
    );
    assert!(
        server
            .requests()
            .iter()
            .all(|r| !(r.method == "POST" && r.url.contains("/messages"))),
        "nothing sent"
    );
}

/// 0.6.1: with files and a Loop component in the box, the files message
/// takes its quote and delivery option, and the Loop component goes in the
/// message QML sends after it (`sendRich("")`), to the same chat. (Before
/// the fix, the files send took the component too, and it was lost.)
#[tokio::test]
async fn a_loop_component_goes_after_the_files_in_its_own_message() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let a = "19:files-loop-net061@thread.v2";
    let url = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
        a.replace(':', "%3A").replace('@', "%40")
    );
    server.json("POST", &url, 201, json!({ "OriginalArrivalTime": 1 }));
    let quote = api::messages::Quote {
        message_id: "1797900000005".into(),
        sender_mri: "8:orgid:bbbb".into(),
        sender_name: "Bee".into(),
        preview: "about the files".into(),
    };
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    chat.reply_quote = Some(quote.clone());
    chat.next_importance = "high".into();
    chat.next_loop = Some(api::outbox::LoopEmbed {
        component_url: "https://loop.example/files-net061".into(),
        card_client_id: "card-files-net061".into(),
    });
    // The files message: its quote and delivery option.
    let (files_quote, files_importance) = chat.take_files_compose();
    assert_eq!(files_quote, Some(quote));
    assert_eq!(files_importance, "high");
    // Then the Loop component, on its own.
    let send = chat.rich_send(String::new(), Vec::new()).unwrap();
    let (o, schedule) = chat.finish_rich(send, &[]).unwrap();
    assert_eq!(schedule, None);
    assert_eq!(o.conversation_id, a);
    let _ = api::outbox::post(&o).await;
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    let body = sent[0].json();
    assert_eq!(
        body["content"],
        api::outbox::loop_embed_span("card-files-net061")
    );
    assert!(
        body["properties"]["cards"]
            .as_str()
            .unwrap_or_default()
            .contains("https://loop.example/files-net061")
    );
    // (Its quote and delivery option went with the files.)
    assert_eq!(body["properties"]["importance"], "");
}

/// 0.6.1: a returned message's quote, delivery option and schedule, each
/// cleared in the box, stay cleared in its kept draft (the box's options go
/// with each save: switching away and back keeps them cleared); a draft
/// that never carried any takes none from the box.
#[test]
fn a_returned_drafts_options_cleared_in_the_box_stay_cleared() {
    use super::super::chat::{draft_options_from_box, saved_draft};
    let quote = api::messages::Quote {
        message_id: "1797900000006".into(),
        sender_mri: "8:orgid:bbbb".into(),
        sender_name: "Bee".into(),
        preview: "q".into(),
    };
    let returned = || Draft {
        text: "later".into(),
        quote: Some(quote.clone()),
        schedule_ms: 1_900_000_000_000,
        importance: "urgent".into(),
        ..Default::default()
    };
    let shown =
        json!({ "quote": quote, "importance": "urgent", "scheduleAt": 1_900_000_000_000_i64 });
    // As loaded: nothing changes.
    let mut d = returned();
    assert!(!draft_options_from_box(&mut d, &shown));
    // Each removed in the box, then the chat left (its save) and opened
    // again (the save of that draft as the box keeps it): gone.
    for (cleared, check) in [
        (
            "quote",
            (|d: &Draft| d.quote.is_none()) as fn(&Draft) -> bool,
        ),
        ("importance", |d: &Draft| d.importance.is_empty()),
        ("scheduleAt", |d: &Draft| d.schedule_ms == 0),
    ] {
        let mut d = returned();
        let mut box_now = shown.clone();
        box_now[cleared] = match cleared {
            "quote" => serde_json::Value::Null,
            "importance" => "".into(),
            _ => 0.into(),
        };
        assert!(draft_options_from_box(&mut d, &box_now), "{cleared}");
        let d = saved_draft(d, "later".into(), "<p>later</p>".into(), Vec::new(), 9);
        assert!(check(&d), "{cleared} stays cleared");
        // The other two stay.
        let left = [
            d.quote.is_some(),
            !d.importance.is_empty(),
            d.schedule_ms > 0,
        ];
        assert_eq!(left.iter().filter(|x| **x).count(), 2, "{cleared}");
    }
    // A draft that never carried any takes none of the box's.
    let mut plain = Draft {
        text: "plain".into(),
        ..Default::default()
    };
    assert!(!draft_options_from_box(&mut plain, &shown));
    assert!(plain.quote.is_none() && plain.importance.is_empty() && plain.schedule_ms == 0);
}

/// TASK-0978: a message whose pictures couldn't upload while its chat is
/// open comes back in the box, and its quote, delivery option and schedule
/// go into its chat's draft too (as the closed chat's path keeps them):
/// the box's text saves keep them, so switching chats or a restart brings
/// them back. Before, only the box had them, and a scheduled retry sent at
/// once after switching chats.
#[test]
fn an_open_chats_returned_message_keeps_its_options_in_its_draft() {
    use super::super::chat::{draft_options_from_box, returned_options_kept, saved_draft};
    use std::collections::HashMap;
    let quote = api::messages::Quote {
        message_id: "1797900000007".into(),
        sender_mri: "8:orgid:bbbb".into(),
        sender_name: "Bee".into(),
        preview: "q".into(),
    };
    let back = json!({
        "text": "with a picture", "html": "<p>with a picture</p>", "qtHtml": true, "media": [],
        "quote": quote, "scheduleAt": 1_900_000_000_000_i64, "importance": "urgent",
    });
    let has_all = |d: &Draft| {
        d.quote.as_ref().map(|q| q.message_id.as_str()) == Some("1797900000007")
            && d.schedule_ms == 1_900_000_000_000
            && d.importance == "urgent"
    };
    // Its draft went when the box emptied at Send: a draft of the message.
    let mut drafts = HashMap::new();
    assert!(returned_options_kept(&mut drafts, "19:a@thread.v2", &back));
    assert!(has_all(&drafts["19:a@thread.v2"]));
    assert_eq!(drafts["19:a@thread.v2"].text, "with a picture");
    // The box's saves as you leave and come back: the options stay, and
    // one cleared in the box goes.
    let d = drafts.remove("19:a@thread.v2").unwrap();
    let mut d = saved_draft(
        d,
        "with a picture".into(),
        "<p>with a picture</p>".into(),
        Vec::new(),
        9,
    );
    assert!(has_all(&d));
    let shown = json!({ "quote": quote, "importance": "urgent", "scheduleAt": 0 });
    assert!(draft_options_from_box(&mut d, &shown));
    assert_eq!(d.schedule_ms, 0);
    // Text typed there since, saved: it stays, and takes the options.
    let mut drafts = HashMap::from([(
        "19:a@thread.v2".to_string(),
        Draft {
            text: "typed since".into(),
            ..Default::default()
        },
    )]);
    assert!(returned_options_kept(&mut drafts, "19:a@thread.v2", &back));
    assert_eq!(drafts["19:a@thread.v2"].text, "typed since");
    assert!(has_all(&drafts["19:a@thread.v2"]));
    // A message that set none: no draft made, none changed.
    let plain = json!({ "text": "x", "html": "<p>x</p>", "media": [], "quote": null, "scheduleAt": 0, "importance": "" });
    let mut drafts = HashMap::new();
    assert!(!returned_options_kept(
        &mut drafts,
        "19:a@thread.v2",
        &plain
    ));
    assert!(drafts.is_empty());
}

/// TASK-0978: a message kept in its box (refused at Send, or held with its
/// clip) has its quote, delivery option and schedule kept in its chat's
/// draft, which carried none before (keep_draft_options): the box's saves
/// keep them from then on, and clear what the box clears.
#[test]
fn a_kept_messages_options_go_into_a_plain_draft() {
    use super::super::chat::{draft_options_from_box, keep_options_in_draft, saved_draft};
    let mut d = Draft {
        text: "too long".into(),
        ..Default::default()
    };
    let options =
        json!({ "quote": null, "importance": "important", "scheduleAt": 1_900_000_000_000_i64 });
    assert!(keep_options_in_draft(&mut d, &options));
    assert!(!keep_options_in_draft(&mut d, &options));
    let mut d = saved_draft(d, "shorter".into(), String::new(), Vec::new(), 9);
    assert_eq!(
        (d.schedule_ms, d.importance.as_str()),
        (1_900_000_000_000, "important")
    );
    assert!(draft_options_from_box(
        &mut d,
        &json!({ "quote": null, "importance": "", "scheduleAt": 1_900_000_000_000_i64 })
    ));
    assert!(d.importance.is_empty() && d.schedule_ms == 1_900_000_000_000);
}

/// 0.6.4: a chat opened while the chat service holds calls (a 429 seconds
/// into a first sign-in) is asked for again when the hold ends, and loads:
/// 0.6.3 left it empty until another chat was opened. Asked before then,
/// it isn't sent.
#[tokio::test]
async fn a_chat_opened_while_throttled_loads_when_the_hold_ends() {
    use super::super::chat::messages_retry_wait;
    use std::time::Duration;
    let server = MockServer::start();
    let client = server.sign_in();
    let chat = "19:retry-064@thread.v2";
    let url = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
        api::path_segment(chat)
    );
    server.sequence(
        "GET",
        &url,
        vec![
            Reply::json(429, json!({})).header("retry-after", "4"),
            Reply::json(200, json!({ "messages": [] })),
        ],
    );
    let e = api::messages::read_timeline_page(&client, chat, 20, None)
        .await
        .unwrap_err();
    let wait = messages_retry_wait(&e, 1).expect("throttled: asked again");
    assert!(
        wait > Duration::from_secs(4) && wait <= Duration::from_secs(6),
        "{wait:?}"
    );
    // Asked again during the hold (more than the 2 s the gate waits out):
    // refused here, before it goes, its own wait the hold's end too.
    let e = api::messages::read_timeline_page(&client, chat, 20, None)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("throttled"), "{e:#}");
    assert!(
        messages_retry_wait(&e, 2)
            .is_some_and(|w| w > Duration::from_secs(3) && w <= Duration::from_secs(6))
    );
    assert_eq!(server.requests_to(&url).len(), 1);
    tokio::time::sleep(wait).await;
    assert!(
        api::messages::read_timeline_page(&client, chat, 20, None)
            .await
            .is_ok()
    );
    assert_eq!(server.requests_to(&url).len(), 2);
}

/// How long before the open chat is asked for again (issue #671, with
/// 0.6.4's): a throttle's own wait (at most its 144 s hold) and a little
/// more; an error that may pass 5, 15, 30, then every 60 s; never for one
/// waiting won't change (forbidden, not found, a bad request: a chat left
/// was asked for every 60 s for ever).
#[test]
fn a_chats_failed_load_is_asked_again_only_when_it_may_pass() {
    use super::super::chat::messages_retry_wait;
    use std::time::Duration;
    let http = |status: u16, retry_after: Option<u64>| -> anyhow::Error {
        teams_cli::api::client::HttpError {
            status,
            url: format!("{CHAT_SVC}/v1/users/ME/conversations/c/messages"),
            body: String::new(),
            retry_after: retry_after.map(Duration::from_secs),
        }
        .into()
    };
    let within = |w: Option<Duration>, lo: u64, hi: u64| {
        w.is_some_and(|w| w >= Duration::from_secs(lo) && w <= Duration::from_secs(hi))
    };
    assert!(within(messages_retry_wait(&http(429, Some(20)), 1), 21, 22));
    assert!(within(messages_retry_wait(&http(429, None), 1), 11, 12));
    assert!(within(
        messages_retry_wait(&http(429, Some(900)), 1),
        145,
        146
    ));
    for status in [400, 401, 403, 404, 410] {
        assert_eq!(
            messages_retry_wait(&http(status, None), 1),
            None,
            "{status}"
        );
    }
    for (failures, secs) in [(1, 5), (2, 15), (3, 30), (4, 60)] {
        assert_eq!(
            messages_retry_wait(&http(503, None), failures),
            Some(Duration::from_secs(secs))
        );
    }
    assert_eq!(
        messages_retry_wait(&http(408, None), 1),
        Some(Duration::from_secs(5))
    );
    assert_eq!(
        messages_retry_wait(&anyhow::anyhow!("operation timed out"), 2),
        Some(Duration::from_secs(15))
    );
    // (No limit on the rest: the pane says why and offers Retry, and asks
    // again every 60 s, issue #671.)
    assert_eq!(
        messages_retry_wait(&http(503, None), 9),
        Some(Duration::from_secs(60))
    );
    assert!(within(messages_retry_wait(&http(429, Some(3)), 9), 4, 5));
}

/// TASK-1031 (put back after the merge of 0.6.4 into main dropped it):
/// the names a hold left are read once, a few seconds after the hold ends,
/// never together with the open chat's own retry after the same hold; both
/// the start's read and every list read hand it to that one timer, which
/// reads again only under the sign-in it was armed under.
#[test]
fn the_names_a_hold_left_are_read_after_the_open_chats_retry() {
    use super::super::chat::{
        arm_names_read, messages_retry_wait, names_read_after, names_read_goes,
    };
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;
    let http = |retry: u64| -> anyhow::Error {
        teams_cli::api::client::HttpError {
            status: 429,
            url: format!("{CHAT_SVC}/v1/users/ME/conversations/c/messages"),
            body: String::new(),
            retry_after: Some(Duration::from_secs(retry)),
        }
        .into()
    };
    for hold in [0, 3, 20, 140] {
        let retry = messages_retry_wait(&http(hold), 1).unwrap();
        let names = names_read_after(Duration::from_secs(hold));
        assert!(
            names >= retry + Duration::from_secs(2),
            "hold {hold} s: the names at {names:?}, the open chat's retry at {retry:?}"
        );
    }
    // Once per hold: armed by the first list read that left names, the
    // next ones (the start's read, a push's) wait with it; none when none
    // were left. (No timer here: the wait is what arming gives.)
    let armed = AtomicBool::new(false);
    assert_eq!(arm_names_read(&armed, None), None);
    assert_eq!(
        arm_names_read(&armed, Some(Duration::from_secs(3))),
        Some(Duration::from_secs(8))
    );
    assert_eq!(
        arm_names_read(&armed, Some(Duration::from_secs(9))),
        None,
        "once per hold"
    );
    // Its time come, the same sign-in: read, and armed again for the next.
    assert!(names_read_goes(&armed, 7, 7));
    assert_eq!(
        arm_names_read(&armed, Some(Duration::ZERO)),
        Some(Duration::from_secs(5))
    );
    // Another sign-in (an account changed, or signed out) meanwhile: no
    // read, and that sign-in's own list read can arm it.
    assert!(!names_read_goes(&armed, 7, 8), "another sign-in");
    assert!(arm_names_read(&armed, Some(Duration::ZERO)).is_some());
    let chat = include_str!("backend_chat.rs");
    let qobject = include_str!("backend_qobject.rs");
    assert_eq!(
        chat.matches("this.as_mut().reload_chats_after_hold();")
            .count(),
        2
    );
    assert!(qobject.contains("CHAT.with(|c| c.reload_chats_after_hold());"));
    assert!(!chat.contains("if api::chat_names_left() {"));
    assert!(!qobject.contains("if api::chat_names_left() {"));
    let timer = chat
        .split("pub(super) fn reload_chats_after_hold(")
        .nth(1)
        .and_then(|b| b.split("\n    }\n").next())
        .unwrap();
    assert!(timer.contains("arm_names_read(&ARMED, api::chat_names_hold())"));
    assert!(timer.contains("tokio::time::sleep(wait).await;"));
    assert!(timer.contains("if names_read_goes(&ARMED, session, teams_cli::auth::session()) {"));
}

/// 0.6.4: a retry goes only for the chat still open, the newest one asked
/// for, under the sign-in it was asked under: not after another chat was
/// opened, a sign-out or another account's sign-in.
#[test]
fn a_chats_retry_goes_only_while_it_is_open_under_the_same_sign_in() {
    use super::super::chat::{ChatRust, messages_retry_due};
    let chat = "19:retry-due-064@thread.v2";
    let mut c = ChatRust::showing_for_tests(chat);
    c.messages_retry_seq = 3;
    assert!(messages_retry_due(&c, chat, 3, 7, 7));
    // A newer retry (or another chat's) replaced it.
    assert!(!messages_retry_due(&c, chat, 2, 7, 7));
    // Signed out, or signed in again (as anyone), while it waited.
    assert!(!messages_retry_due(&c, chat, 3, 7, 8));
    // The chat left while it waited.
    c.select_for_tests("19:retry-other-064@thread.v2");
    assert!(!messages_retry_due(&c, chat, 3, 7, 7));
    c.select_for_tests("");
    assert!(!messages_retry_due(&c, "", 3, 7, 7));
}

/// 0.6.4 (TASK-1029, put back after the merge of 0.6.4 into main): a chat
/// opened during a hold whose load failed asks again by itself, and
/// switching away cancels that retry; coming back before it was due
/// doesn't bring it back (the chat's own load at the open serves).
#[test]
fn a_chats_retry_stops_when_another_chat_is_opened() {
    use super::super::chat::{ChatRust, messages_retry_due};
    let chat = "19:retry-hold-064@thread.v2";
    let mut c = ChatRust::showing_for_tests(chat);
    // The failed load's retry, the first asked.
    c.messages_retry_seq = 1;
    assert!(messages_retry_due(&c, chat, 1, 7, 7));
    // Another chat opened (select_chat: clear_messages_error), then this
    // one again before the retry's time.
    c.select_for_tests("19:retry-other-064@thread.v2");
    c.drop_messages_retry();
    c.select_for_tests(chat);
    c.drop_messages_retry();
    assert!(!messages_retry_due(&c, chat, 1, 7, 7), "cancelled");
    // A retry asked after that goes.
    let seq = c.messages_retry_seq + 1;
    c.messages_retry_seq = seq;
    assert!(messages_retry_due(&c, chat, seq, 7, 7));
    // The pane's own Retry, and a load that works, cancel it too.
    c.drop_messages_retry();
    assert!(!messages_retry_due(&c, chat, seq, 7, 7));
    let src = include_str!("backend_chat.rs");
    let body = |f: &str| {
        src.split(f)
            .nth(1)
            .and_then(|b| b.split("\n    }\n").next())
            .unwrap_or_default()
            .to_string()
    };
    let select = body("pub fn select_chat(");
    assert!(
        select.contains("self.as_mut().clear_messages_error();"),
        "select_chat cancels the last chat's retry"
    );
    assert!(body("pub(super) fn clear_messages_error(").contains(".drop_messages_retry();"));
    assert!(body("pub fn retry_messages(").contains(".drop_messages_retry();"));
    assert_eq!(src.matches("messages_retry_seq += 1").count(), 1);
}

/// 0.6.4 (TASK-1029, put back after the merge of 0.6.4 into main): a chat
/// load that works clears only its own error, never what something else
/// said since (a send's "Couldn't confirm"). On main the open chat's load
/// error is the pane's own line (`messagesError`, issue #671), never the
/// app's status line, so the load can't clear another's status line text.
#[test]
fn a_chats_load_clears_only_its_own_error_from_the_status_line() {
    let src = include_str!("backend_chat.rs");
    let load = src
        .split("fn start_messages_load_as(")
        .nth(1)
        .and_then(|b| b.split("\n    }\n").next())
        .unwrap();
    assert!(
        !load.contains("core_status("),
        "the load says nothing on the status line"
    );
    assert!(load.contains(".set_messages_error(QString::from(text.as_str()));"));
    assert!(load.contains("this.as_mut().clear_messages_error();"));
    let clear = src
        .split("pub(super) fn clear_messages_error(")
        .nth(1)
        .and_then(|b| b.split("\n    }\n").next())
        .unwrap();
    assert!(!clear.contains("core_status("));
    assert!(clear.contains("self.as_mut().set_messages_error(QString::default());"));
}

/// TASK-1024: a channel post with only its subject (or headline, banner,
/// reply setting or other channels) and no text yet is kept when you leave
/// the channel, as a draft of its own: an empty box keeps no draft, and
/// 0.6.4's first build lost it there. An untouched post composer makes
/// none; one whose fields are cleared, or closed, leaves none behind. Such
/// a draft is its channel's box's alone: not in Drafts, not roamed.
#[test]
fn a_posts_fields_alone_are_kept_when_you_leave_its_channel() {
    use super::super::chat::{
        box_options_into_drafts, options_into_drafts, post_fields_only, post_set, saved_draft,
    };
    use std::collections::HashMap;
    let chan = "19:post-fields-1024@thread.tacv2";
    let fields = |subject: &str| {
        json!({ "subject": subject, "title": "", "theme": "", "image": "", "imageWidth": 0,
                "imageHeight": 0, "replyPermission": "", "crossPost": [] })
    };
    let leaving = |post: serde_json::Value| json!({ "quote": null, "importance": "", "scheduleAt": 0, "post": post });
    let mut drafts: HashMap<String, Draft> = HashMap::new();
    // The composer opened and left untouched: no draft.
    assert_eq!(
        options_into_drafts(&mut drafts, chan, &leaving(fields("")), 5),
        (false, false)
    );
    assert_eq!(
        options_into_drafts(&mut drafts, chan, &leaving(fields("  ")), 5),
        (false, false)
    );
    assert!(drafts.is_empty());
    // Each field alone counts.
    for (k, v) in [
        ("subject", json!("Plans")),
        ("title", json!("Headline")),
        ("theme", json!("0")),
        ("image", json!("/tmp/banner.png")),
        ("replyPermission", json!("AuthorAndOwners")),
        ("crossPost", json!([{ "id": "19:other@thread.tacv2" }])),
    ] {
        let mut p = fields("");
        p[k] = v;
        assert!(post_set(Some(&p)), "{k}");
    }
    assert!(!post_set(Some(&fields(""))) && !post_set(None));
    // A subject alone, the body empty: kept, and brought back whole.
    assert_eq!(
        options_into_drafts(&mut drafts, chan, &leaving(fields("Plans")), 5),
        (true, true)
    );
    let d = &drafts[chan];
    assert_eq!(d.post.as_ref().unwrap()["subject"], "Plans");
    assert!(d.text.is_empty() && d.time == 5);
    assert!(post_fields_only(d), "not in Drafts, not roamed");
    assert_eq!(
        options_into_drafts(&mut drafts, chan, &leaving(fields("Plans")), 6),
        (true, false)
    );
    // A body typed: a draft as any other (listed, roamed), its fields kept.
    let typed = saved_draft(
        drafts.remove(chan).unwrap(),
        "the plan".into(),
        String::new(),
        Vec::new(),
        7,
    );
    assert!(!post_fields_only(&typed));
    assert_eq!(typed.post.as_ref().unwrap()["subject"], "Plans");
    // ...then cleared: the save removes the draft (store_draft), and the
    // box's options keep the fields again.
    drafts.clear();
    assert_eq!(
        options_into_drafts(&mut drafts, chan, &leaving(fields("Plans")), 8),
        (true, true)
    );
    assert!(post_fields_only(&drafts[chan]));
    // Its subject cleared: nothing left, the draft goes.
    assert_eq!(
        options_into_drafts(&mut drafts, chan, &leaving(fields("")), 9),
        (true, true)
    );
    assert!(drafts.is_empty());
    // The composer closed (no post): the box's save leaves none either.
    options_into_drafts(&mut drafts, chan, &leaving(fields("Plans")), 10);
    assert!(box_options_into_drafts(
        &mut drafts,
        chan,
        &leaving(serde_json::Value::Null)
    ));
    assert!(drafts.is_empty());
    // A draft with text keeps its text whatever the composer holds.
    drafts.insert(
        chan.into(),
        Draft {
            text: "words".into(),
            ..Default::default()
        },
    );
    options_into_drafts(&mut drafts, chan, &leaving(fields("")), 11);
    assert_eq!(drafts[chan].text, "words");
    assert!(
        box_options_into_drafts(&mut drafts, chan, &leaving(serde_json::Value::Null))
            && drafts[chan].text == "words"
    );
}

/// 0.6.1: a rich message's finished send clears only the draft its chat had
/// at Send, as it was then. A newer message typed there while its pictures
/// uploaded, saved when you left the chat, stays (Codex on #851: the
/// finished send cleared it, and with it that newer message).
#[test]
fn a_finished_rich_send_leaves_a_draft_written_since() {
    let a = "19:since-a-net061@thread.v2";
    let b = "19:since-b-net061@thread.v2";
    let picture = json!({ "src": "file:///tmp/since-net061.png", "kind": "pasted" });
    let draft = |text: &str, time: u64| Draft {
        text: text.into(),
        html: format!("<p>{text}</p>"),
        time,
        ..Default::default()
    };
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    // The message as the box's typing kept it, then sent.
    chat.drafts = Some(std::collections::HashMap::from([(
        a.to_string(),
        draft("see this", 5),
    )]));
    let send = chat
        .rich_send("<p>see this</p>".into(), vec![picture.clone()])
        .unwrap();
    // Still that draft when it goes: done with it.
    assert!(chat.sent_draft_is_done(&send));
    // The box's save after Send dropped it, a newer message was typed and
    // the chat left (its save) before the picture was up: it stays.
    chat.drafts.as_mut().unwrap().remove(a);
    chat.drafts
        .as_mut()
        .unwrap()
        .insert(a.to_string(), draft("and another thing", 9));
    chat.select_for_tests(b);
    assert!(!chat.sent_draft_is_done(&send));
    // Nothing kept at Send, one written since: it stays too.
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    chat.drafts = Some(std::collections::HashMap::new());
    let send = chat
        .rich_send("<p>see this</p>".into(), vec![picture])
        .unwrap();
    chat.drafts
        .as_mut()
        .unwrap()
        .insert(a.to_string(), draft("and another thing", 9));
    assert!(!chat.sent_draft_is_done(&send));
}

/// New chat's first message into a chat with a kept draft isn't that draft
/// (the box said so, set_next_keeps_draft): its finished send leaves the
/// draft, though nothing wrote it since Send; the next message is the box's
/// again (TASK-1071).
#[test]
fn a_rich_send_that_isnt_the_chats_draft_leaves_it() {
    let a = "19:keeps-a-net1071@unq.gbl.spaces";
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    chat.drafts = Some(std::collections::HashMap::from([(
        a.to_string(),
        Draft {
            text: "kept".into(),
            html: "<p>kept</p>".into(),
            time: 5,
            ..Default::default()
        },
    )]));
    chat.next_keeps_draft = true;
    let first = chat.rich_send("<p>hello</p>".into(), Vec::new()).unwrap();
    assert!(first.compose.keeps_draft);
    assert!(!chat.sent_draft_is_done(&first), "the draft stays");
    assert!(!chat.next_keeps_draft, "taken with that message");
    let own = chat.rich_send("<p>kept</p>".into(), Vec::new()).unwrap();
    assert!(!own.compose.keeps_draft);
    assert!(
        chat.sent_draft_is_done(&own),
        "the box's own is done with it"
    );
}

/// 0.6.1: a rich message with a Loop component whose pictures can't upload
/// comes back with the component's link after its text, on its own line
/// (the box can't take the component back: it would make a new one), so
/// sending it again doesn't silently drop it (Codex on #851).
#[test]
fn a_returned_messages_loop_component_comes_back_as_its_link() {
    let a = "19:loopback-a-net061@thread.v2";
    let picture = json!({ "src": "file:///tmp/loopback-net061.png", "kind": "pasted" });
    let html = "<html><body><p>see this</p></body></html>";
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    chat.next_loop = Some(api::outbox::LoopEmbed {
        component_url: "https://contoso.sharepoint.com/:fl:/g/x?a=1&b=2".into(),
        card_client_id: "card-loopback-net061".into(),
    });
    let send = chat.rich_send(html.into(), vec![picture]).unwrap();
    let back = chat.rich_back(send);
    assert!(back.loop_as_link);
    assert_eq!(
        back.draft["html"],
        "<html><body><p>see this</p>\
         <p><a href=\"https://contoso.sharepoint.com/:fl:/g/x?a=1&amp;b=2\">\
         https://contoso.sharepoint.com/:fl:/g/x?a=1&amp;b=2</a></p></body></html>"
    );
    let text = back.draft["text"].as_str().unwrap_or_default();
    assert!(text.contains("see this"), "{text}");
    assert!(
        text.contains("https://contoso.sharepoint.com/:fl:/g/x?a=1&b=2"),
        "{text}"
    );
    // Without one, the message as it was.
    let mut chat = super::super::chat::ChatRust::showing_for_tests(a);
    let send = chat.rich_send(html.into(), Vec::new()).unwrap();
    let back = chat.rich_back(send);
    assert!(!back.loop_as_link);
    assert_eq!(back.draft["html"], html);
}

/// A scheduled message Teams didn't take (offline, throttled, refused)
/// comes back as typed, into its chat's or thread's kept draft when no box
/// shows it: its text, pictures, quote, delivery option and time, ahead
/// of a draft typed there since. Its box and draft were cleared at Send:
/// TASK-1024: an announcement whose banner picture can't upload. Nothing of
/// it is posted (the upload comes first, and its failure stops there), so
/// it can't go twice; it goes back to its own channel's box or draft whole,
/// with its subject, headline, banner, reply setting, text, pictures and
/// time. In 0.6.3 it was lost, with only the error in the status bar.
#[tokio::test]
async fn a_post_whose_banner_cant_upload_posts_nothing_and_comes_back() {
    use super::super::chat::{apply_post, needs_banner_upload, new_outgoing, upload_banner};
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "POST",
        "https://us-api.asm.skype.com/v1/objects",
        500,
        json!({}),
    );
    let channel = "19:banner-back-1024@thread.tacv2";
    let dir = std::env::temp_dir().join(format!("ost-banner-1024-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let banner = dir.join("banner.png");
    std::fs::write(&banner, b"\x89PNG\r\n\x1a\nnot really").unwrap();
    let fields = json!({ "subject": "Quarterly plan", "title": "All hands", "theme": "3",
        "image": banner.to_string_lossy(), "imageWidth": 1200, "imageHeight": 300,
        "replyPermission": "AuthorAndOwners", "crossPost": [] });
    let mut o = new_outgoing(
        &cxx_qt_lib::QString::default(),
        channel,
        channel.into(),
        "<p>see the plan</p>".into(),
        String::new(),
        None,
        String::new(),
    );
    apply_post(
        &mut o,
        NextPost::from_json(&fields.to_string()).unwrap(),
        &cxx_qt_lib::QString::default(),
    );
    assert!(needs_banner_upload(&o));
    let failed = upload_banner(&client, &mut o).await;
    assert!(failed.is_err(), "the upload failed");
    assert!(
        o.banner_image.as_ref().is_some_and(|i| i.id.is_empty()),
        "not marked uploaded"
    );
    assert!(
        !server
            .requests_to("https://us-api.asm.skype.com")
            .is_empty()
    );
    assert!(
        server.requests_to(CHAT_SVC).is_empty(),
        "nothing posted before or after the banner's upload"
    );
    std::fs::remove_dir_all(&dir).unwrap();

    // Its box's copy goes along to submit_outgoing_back, which hands it
    // back on that failure (both send paths: plain and with pictures).
    let src = include_str!("backend_chat.rs");
    let at = src.find("pub(super) fn submit_outgoing_back(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    let upload = body.find("upload_banner(&client, &mut o)").unwrap();
    let submit = body.rfind("outbox().submit(o);").unwrap();
    assert!(upload < submit, "posted only after the upload");
    // (Posted at once only when it has no banner picture to upload.)
    assert!(body.contains(
        "if !needs_banner_upload(&o) {\n            self.as_mut().picture_told_over(&o.conversation_id);\n            let _rt = runtime().enter();\n            outbox().submit(o);\n            return;\n        }"
    ));
    let err = body.find("Err(e) => {").unwrap();
    assert!(body[err..].contains("back.is_some_and(|b| this.as_mut().give_back(b))"));
    assert!(src.contains("let back = (schedule.is_some() || banner).then(|| {"));
    assert!(src.contains("None => self.submit_outgoing_back(o, back),"));
    assert_eq!(
        src.matches("None => self.submit_outgoing_back(o, back),")
            .count(),
        2
    );
    assert!(src.contains(".then(|| self.rust().rich_back(refused_back))"));
    assert!(src.contains("let back = (schedule.is_some() || needs_banner_upload(&o))"));
}

/// TASK-1025: a scheduled announcement's banner picture is uploaded before
/// it is scheduled, and the scheduled draft references it (before, it was
/// never uploaded: the post arrived with a colour banner and nobody was
/// told). When the upload fails, nothing is scheduled.
#[tokio::test]
async fn a_scheduled_announcement_uploads_its_banner_first() {
    use super::super::chat::{apply_post, needs_banner_upload, new_outgoing, schedule_with_banner};
    const AMS: &str = "https://us-api.asm.skype.com";
    let channel = "19:banner-sched-1025@thread.tacv2";
    let dir = std::env::temp_dir().join(format!("ost-banner-1025-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let banner = dir.join("banner.png");
    std::fs::write(&banner, b"\x89PNG banner").unwrap();
    let fields = json!({ "subject": "Quarterly plan", "title": "All hands", "theme": "3",
        "image": banner.to_string_lossy(), "imageWidth": 1200, "imageHeight": 300,
        "replyPermission": "", "crossPost": [] });
    let post = || {
        let mut o = new_outgoing(
            &cxx_qt_lib::QString::default(),
            channel,
            channel.into(),
            "<p>see the plan</p>".into(),
            String::new(),
            None,
            String::new(),
        );
        apply_post(
            &mut o,
            NextPost::from_json(&fields.to_string()).unwrap(),
            &cxx_qt_lib::QString::default(),
        );
        o
    };
    let at = teams_cli::clock::now_ms() + 3_600_000;

    // Uploaded, then scheduled with it.
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("POST", AMS, 201, json!({ "id": "0-wus-d1-ban" }));
    server.on("PUT", AMS, |_| Reply::status(201));
    server.json(
        "POST",
        &format!("{CHAT_SVC}/v1/users/ME/drafts"),
        201,
        json!({ "id": "1797900001025" }),
    );
    let mut o = post();
    assert!(needs_banner_upload(&o));
    schedule_with_banner(&client, &mut o, at).await.unwrap();
    assert!(!needs_banner_upload(&o));
    let all = server.requests();
    let put = all.iter().position(|r| r.method == "PUT").unwrap();
    assert_eq!(all[put].body, b"\x89PNG banner");
    let draft = all
        .iter()
        .position(|r| r.url.starts_with(&format!("{CHAT_SVC}/v1/users/ME/drafts")))
        .unwrap();
    assert!(
        put < draft,
        "the picture is up before the post is scheduled"
    );
    let body = all[draft].json();
    assert_eq!(body["message"]["amsreferences"], json!(["0-wus-d1-ban"]));
    assert!(
        body["message"]["properties"]["cards"]
            .as_str()
            .is_some_and(|c| c.contains("0-wus-d1-ban") && c.contains("croppedImage")),
        "{}",
        body["message"]["properties"]["cards"]
    );

    // The upload refused: nothing scheduled, and the post still has its
    // picture to upload (it goes back to its box whole, TASK-1024).
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("POST", AMS, 403, json!({}));
    let mut o = post();
    assert!(schedule_with_banner(&client, &mut o, at).await.is_err());
    assert!(needs_banner_upload(&o));
    assert!(server.requests_to(CHAT_SVC).is_empty(), "nothing scheduled");
    std::fs::remove_dir_all(&dir).unwrap();
    let src = include_str!("backend_chat.rs");
    let at = src.find("pub(super) fn schedule_outgoing(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    assert!(body.contains("schedule_with_banner(&client, &mut o, at_ms).await"));
    assert!(body.contains("back.is_some_and(|b| this.as_mut().give_back(b))"));
}

/// TASK-1024: a channel post that comes back to its box (Teams refused it
/// scheduled, or its pictures couldn't upload) or is left as a draft keeps
/// the post composer's fields: its subject, an announcement's headline,
/// banner colour and picture, who can reply and the other channels. In
/// 0.6.3 only its text, pictures, quote, Urgent and time came back.
#[tokio::test]
async fn a_channel_post_that_comes_back_keeps_its_post_fields() {
    use super::super::chat::{
        back_draft, draft_options_from_box, keep_options_in_draft, returned_draft,
        returned_options_kept, saved_draft,
    };
    let server = MockServer::start();
    let _client = server.sign_in();
    let channel = "19:post-back-1024@thread.tacv2";
    let other = "19:post-other-1024@thread.tacv2";
    let banner = "/tmp/ost-1024-banner.png";
    let fields = json!({ "subject": "Quarterly plan", "title": "All hands on Friday",
        "theme": "3", "image": banner, "imageWidth": 1200, "imageHeight": 300,
        "replyPermission": "AuthorAndOwners", "crossPost": [other] });
    let later = teams_cli::clock::now_ms() + 3_600_000;
    // The box's postFields, as setNextPost takes them, come back the same.
    let post = NextPost::from_json(&fields.to_string()).unwrap();
    assert_eq!(post.to_json(), Some(fields.clone()));
    // A Threads-layout channel's message has no post composer: its subject.
    let threads = NextPost::from_json(r#"{"threads":true,"subject":" "}"#).unwrap();
    assert_eq!(threads.to_json(), None);
    let subject = json!({ "threads": true, "subject": "Plans" });
    let threads = NextPost::from_json(&subject.to_string()).unwrap();
    assert_eq!(threads.to_json(), Some(subject));

    // The picture path (rich_back): a refused scheduled post or one whose
    // pictures couldn't upload.
    let mut chat = super::super::chat::ChatRust::showing_for_tests(channel);
    chat.next_post = Some(post);
    chat.next_schedule_ms = Some(later);
    let html = "<html><body><p>see the plan</p></body></html>";
    let send = chat.rich_send(html.into(), Vec::new()).unwrap();
    let back = chat.rich_back(send);
    assert_eq!(back.draft["post"], fields, "rich_back's draft");
    let draft = returned_draft(back.draft, Draft::default());
    assert_eq!(draft.post, Some(fields.clone()));
    assert_eq!(draft.schedule_ms, later);

    // The plain-text scheduled path (send_composed's back_draft).
    let plain = back_draft(
        &teams_cli::api::outbox::plain_html("see the plan"),
        json!([]),
        json!(null),
        later,
        "",
        Some(fields.clone()),
    );
    assert_eq!(plain["post"], fields);
    let src = include_str!("backend_chat.rs");
    let at = src
        .find("let back = (schedule.is_some() || banner).then(|| {")
        .unwrap();
    let end = at + src[at..].find("let o = compose_outgoing(").unwrap();
    assert!(
        src[at..end].contains("compose.post.as_ref().and_then(NextPost::to_json)"),
        "send_composed's scheduled back carries the post fields"
    );
    // A post kept with its draft only (no quote, flag or time) is kept.
    let mut drafts = std::collections::HashMap::new();
    assert!(returned_options_kept(&mut drafts, channel, &plain));
    assert_eq!(drafts[channel].post, Some(fields.clone()));

    // Through the box's saves, a restart (drafts.json) and draft_json.
    let saved = saved_draft(
        draft.clone(),
        "see the plan".into(),
        String::new(),
        Vec::new(),
        9,
    );
    assert_eq!(saved.post, Some(fields.clone()));
    let stored: Draft = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    assert_eq!(stored.post, Some(fields.clone()));
    let mut kept = Draft {
        text: "see the plan".into(),
        ..Default::default()
    };
    // The box's own post fields kept with its draft (keepOptions, saveDraft),
    // whatever else it set; cleared there, they go.
    assert!(keep_options_in_draft(&mut kept, &json!({ "post": fields })));
    assert_eq!(kept.post, Some(fields.clone()));
    assert!(draft_options_from_box(&mut kept, &json!({ "post": null })));
    assert_eq!(kept.post, None);
    // A plain draft with none takes none from the box.
    assert!(!draft_options_from_box(
        &mut kept,
        &json!({ "post": fields })
    ));
    assert_eq!(kept.post, None);
    let src = include_str!("backend_chat.rs");
    let at = src.find("pub fn draft_json(").unwrap();
    let given = src[at..].find(r#"j["post"] = json!(d.post);"#);
    assert!(given.is_some_and(|i| i < 3000), "draft_json gives it");
    // The box: its composer opens again with them, kept with its channel's
    // draft as you leave it (then emptied and closed for the next chat).
    let conv = include_str!("../qml/Conversation.qml");
    assert!(conv.contains(
        "if (d.post && !(keep && root.posting)) { compose.restorePost(d.post); root.posting = true }"
    ));
    let leave = conv
        .find("if (draftChat) composeSend.keepOptions(draftChat, root.composeState())")
        .unwrap();
    // (By order, not distance: after keepOptions and before leaveBox, both
    // looked up from keepOptions on.)
    let reset = conv[leave..].find("compose.resetPost(); root.posting = false");
    let left = conv[leave..].find("if (draftChat) root.leaveBox(draftChat");
    assert!(
        matches!((reset, left), (Some(r), Some(l)) if r < l),
        "{reset:?} {left:?}"
    );
    assert!(conv.contains("scheduleAt: compose.scheduleAt, post: post }))"));
    assert!(conv.contains("postKept: root.postKept(),"));
}

/// TASK-1024: each of a new post's fields (every property the box's
/// postFields reads) restarts the draft's save, as the text, quote,
/// delivery option and schedule do, and so does opening or closing the post
/// composer: changed alone before a quit, they were lost (Codex on #901).
#[test]
fn a_posts_fields_changed_alone_are_saved_before_a_quit() {
    let box_src = include_str!("../qml/ComposeBox.qml");
    let at = box_src.find("    function postFields() {").unwrap();
    let body = &box_src[at..at + box_src[at..].find("\n    }").unwrap()];
    let conv = include_str!("../qml/Conversation.qml");
    let fields = [
        "subject",
        "headline",
        "announcement",
        "bannerTheme",
        "bannerImage",
        "replyPermission",
        "crossPost",
        "crossChannels",
    ];
    for f in fields {
        assert!(body.contains(f), "postFields no longer reads {f}");
        let mut on = String::from("on");
        on.push_str(&f[..1].to_uppercase());
        on.push_str(&f[1..]);
        on.push_str("Changed: draftSave.restart()");
        assert!(conv.contains(&on), "{on}");
    }
    // (postFields reads nothing else of the box's that a change could miss:
    // its sizes go with its picture.)
    for word in body
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty() && w.chars().next().is_some_and(char::is_lowercase))
    {
        assert!(
            fields.contains(&word)
                || [
                    "function",
                    "postFields",
                    "return",
                    "stringify",
                    "subject",
                    "title",
                    "theme",
                    "image",
                    "imageWidth",
                    "imageHeight",
                    "replace",
                    "file",
                    "bannerImageW",
                    "bannerImageH",
                ]
                .contains(&word),
            "postFields reads {word}: does a change of it restart the save?"
        );
    }
    assert!(conv.contains("onPostingChanged: {\n        draftSave.restart()"));
}

/// before, it was lost.
#[test]
fn a_message_that_couldnt_be_scheduled_comes_back_whole() {
    use super::super::chat::{back_draft, returned_draft};
    let quote = teams_cli::api::messages::Quote {
        message_id: "1797900000001".into(),
        sender_mri: "8:orgid:00000000-0000-0000-0000-0000000009a1".into(),
        sender_name: "OST Test 2".into(),
        preview: "the plan".into(),
    };
    let picture = json!({ "src": "file:///tmp/pasted-sched.png", "kind": "pasted", "path": "/tmp/pasted-sched.png" });
    let at = 1_798_561_020_000_i64;
    // The box's RichText export (a chat's message or a thread's reply),
    // back through the importer with its code block (TASK-1020).
    let d = back_draft(
        "<p>see this</p><p><img src=\"file:///tmp/pasted-sched.png\" width=\"64\" height=\"48\"></p><pre class=\"language-rust\"><code>let x = 1;</code></pre>",
        json!([picture]),
        json!(quote),
        at,
        "urgent",
        None,
    );
    let draft = returned_draft(d, Draft::default());
    // (Its text with the code block's.)
    assert!(
        draft.text.starts_with("see this") && draft.text.contains("let x = 1;"),
        "{}",
        draft.text
    );
    assert!(!draft.qt_html && draft.html.contains("pasted-sched.png"));
    assert!(
        draft
            .html
            .contains("<pre class=\"language-rust\"><code>let x = 1;</code></pre>")
    );
    assert_eq!(draft.media, vec![picture.clone()]);
    assert_eq!(draft.quote, Some(quote.clone()));
    assert_eq!(draft.schedule_ms, at);
    assert_eq!(draft.importance, "urgent");
    // Plain text as sent, over a draft typed since: both kept, it first.
    let kept = Draft {
        text: "and more".into(),
        ..Default::default()
    };
    let plain = back_draft(
        &teams_cli::api::outbox::plain_html("hello <there>"),
        json!([]),
        json!(null),
        at,
        "",
        None,
    );
    let draft = returned_draft(plain, kept);
    assert!(
        draft.text.starts_with("hello") && draft.text.ends_with("\nand more"),
        "{}",
        draft.text
    );
    assert!(
        draft.html.contains("hello &lt;there&gt;") && draft.html.contains("and more"),
        "{}",
        draft.html
    );
    assert_eq!(draft.schedule_ms, at);
    assert_eq!(draft.quote, None);
}

/// TASK-1177: the messaging policy comes after the first chat is open.
/// "None" takes its Seen away with no reload and no request, and a chat
/// opened from its kept copy, or loaded again, shows none; "Everyone", with
/// the own switch off, reads the horizons once and shows it.
#[tokio::test]
async fn the_open_chats_seen_follows_a_messaging_policy_that_comes_later() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:policy-open-net1177@thread.v2";
    let seg = "19%3Apolicy-open-net1177%40thread.v2";
    let thread = open_chat_mocks(&server, seg, chat);
    server.json(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}/messages"),
        200,
        json!({ "messages": [{ "id": "100", "messagetype": "RichText/Html", "content": "<p>mine</p>",
                "from": format!("https://x/v1/users/ME/contacts/8:orgid:{ME_OID}"),
                "imdisplayname": "Test User", "originalarrivaltime": "2026-12-20T10:00:00.000Z",
                "version": "100" }], "_metadata": {} }),
    );
    let asked = || {
        server
            .requests_to(&format!("{thread}/consumptionhorizons"))
            .len()
    };
    let policy = |value: &str| {
        server.json(
            "POST",
            &format!("{MT}/beta/users/effectivePolicies"),
            200,
            json!({ "teamsMessagingPolicy": { "value": { "readReceiptsEnabledType": value } } }),
        );
    };
    let seen_in = |timeline: Vec<api::messages::MessageView>| {
        with_lies(chat, timeline)
            .iter()
            .any(|m| m.id == "100" && m.seen)
    };
    let shown = || seen_in(server_timelines().lock().unwrap()[chat].clone());
    let load = || async {
        let (json, ..) = load_messages(chat.into(), false, false, RowNow::default())
            .await
            .unwrap();
        json.contains("\"seen\":true")
    };
    assert!(load().await, "Seen before the policy is known");
    assert_eq!(asked(), 1);
    let before = server_timelines().lock().unwrap()[chat].clone();

    policy("None");
    api::custom_emoji::messaging_policy(&client).await.unwrap();
    assert!(api::receipts_policy::take_changed(&client));
    chat::seen_after_policy(&client, chat).await;
    assert!(chat::apply_kept_seen(chat), "the open chat didn't change");
    assert!(!shown(), "Seen still shown under None");
    assert!(!seen_in(before), "a copy from before still shows Seen");
    assert!(!load().await, "a load under None shows Seen");
    assert_eq!(asked(), 1, "read horizons asked under None");

    // Your own switch off, then a policy for everyone.
    let props = format!("{CHAT_SVC}/v1/users/ME/properties");
    server.json("PUT", &props, 200, json!({}));
    api::messages::set_read_receipts_enabled(&client, false)
        .await
        .unwrap();
    policy("Everyone");
    api::custom_emoji::messaging_policy(&client).await.unwrap();
    assert!(api::receipts_policy::take_changed(&client));
    chat::seen_after_policy(&client, chat).await;
    assert!(chat::apply_kept_seen(chat), "the open chat didn't change");
    assert!(shown(), "no Seen under Everyone");
    assert_eq!(asked(), 2);
    server_timelines().lock().unwrap().remove(chat);
}

/// TASK-1263: your own switch turned off takes the open chat's Seen away
/// at once, and a kept copy's, with no request; on again, the horizons are
/// read once and it's back. Where the policy decides for everyone the
/// switch turns nothing on or off, and nothing follows it.
#[tokio::test]
async fn the_open_chats_seen_follows_your_own_switch() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:switch-open-net1263@thread.v2";
    let seg = "19%3Aswitch-open-net1263%40thread.v2";
    let thread = open_chat_mocks(&server, seg, chat);
    server.json(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}/messages"),
        200,
        json!({ "messages": [{ "id": "100", "messagetype": "RichText/Html", "content": "<p>mine</p>",
                "from": format!("https://x/v1/users/ME/contacts/8:orgid:{ME_OID}"),
                "imdisplayname": "Test User", "originalarrivaltime": "2026-12-20T10:00:00.000Z",
                "version": "100" }], "_metadata": {} }),
    );
    let props = format!("{CHAT_SVC}/v1/users/ME/properties");
    server.json("PUT", &props, 200, json!({}));
    let asked = || {
        server
            .requests_to(&format!("{thread}/consumptionhorizons"))
            .len()
    };
    let seen_in = |timeline: Vec<api::messages::MessageView>| {
        with_lies(chat, timeline)
            .iter()
            .any(|m| m.id == "100" && m.seen)
    };
    let shown = || seen_in(server_timelines().lock().unwrap()[chat].clone());
    load_messages(chat.into(), false, false, RowNow::default())
        .await
        .unwrap();
    assert!(shown(), "Seen with receipts on");
    assert_eq!(asked(), 1);
    let before = server_timelines().lock().unwrap()[chat].clone();

    assert!(settings::save_read_receipts(&client, false).await.unwrap());
    assert!(!seen_in(before), "a copy from before still shows Seen");
    chat::seen_after_policy(&client, chat).await;
    assert!(chat::apply_kept_seen(chat), "the open chat didn't change");
    assert!(!shown(), "Seen still shown with receipts off");
    assert!(
        !settings::save_read_receipts(&client, false).await.unwrap(),
        "off already"
    );
    assert_eq!(asked(), 1, "read horizons asked with receipts off");

    assert!(settings::save_read_receipts(&client, true).await.unwrap());
    chat::seen_after_policy(&client, chat).await;
    assert!(chat::apply_kept_seen(chat), "the open chat didn't change");
    assert!(shown(), "no Seen with receipts on again");
    assert_eq!(asked(), 2);
    server_timelines().lock().unwrap().remove(chat);

    server.json(
        "POST",
        &format!("{MT}/beta/users/effectivePolicies"),
        200,
        json!({ "teamsMessagingPolicy": { "value": { "readReceiptsEnabledType": "Everyone" } } }),
    );
    api::custom_emoji::messaging_policy(&client).await.unwrap();
    let turned = settings::save_read_receipts(&client, false).await.unwrap();
    assert!(!turned, "on for everyone, whatever your switch says");
    // Not saved: nothing is told, and the switch is as it was.
    server.json("PUT", &props, 400, json!({}));
    assert!(settings::save_read_receipts(&client, true).await.is_err());

    // The switch in Settings saves this way, and the open chat follows.
    let src = include_str!("backend_settings.rs");
    let at = src.find("pub fn change_read_receipts(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    let saves = body.find("save_read_receipts(&client, on).await").unwrap();
    let turned = body.find("if result.is_ok_and(|turned| turned) {").unwrap();
    let follows = body.find("follow_receipts_policy()").unwrap();
    assert!(saves < turned && turned < follows, "{body}");
}

/// TASK-0998 #3: a chat file opened in its desktop app is a copy on this
/// device, and the toast says so, whether the message brought the file's
/// item or only its link; one that can't be downloaded opens nothing and
/// says why.
#[tokio::test]
async fn opening_a_document_in_its_app_says_it_is_a_copy() {
    let home = teams_cli::private_fs::test_home::TestHome::new("open-copy");
    let server = MockServer::start();
    let _client = server.sign_in();
    let link = "https://contoso-my.sharepoint.com/personal/a/Documents/Plan.docx";
    let content = |id: &str| format!("{GRAPH}/drives/b!d998/items/{id}/content");
    for id in ["01ITEM", "01LINK"] {
        server.on("GET", &content(id), move |_| {
            Reply::bytes(200, "application/octet-stream", id.as_bytes().to_vec())
        });
    }
    server.on("GET", &content("01DENIED"), |_| Reply::text(403, "denied"));
    server.json(
        "GET",
        &format!("{GRAPH}/shares/"),
        200,
        json!({ "id": "01LINK", "name": "Plan.docx", "webUrl": link, "file": {},
                "parentReference": { "driveId": "b!d998" } }),
    );
    let item = |id: &str| api::drive::DriveItem {
        id: id.into(),
        drive_id: "b!d998".into(),
        name: "Plan.docx".into(),
        ..Default::default()
    };
    for (item, copy) in [
        (Some(item("01ITEM")), Some("01ITEM")),
        (None, Some("01LINK")),
        (Some(item("01DENIED")), None),
    ] {
        let mut opened = None;
        let (msg, intent) =
            super::super::files::open_office_copy(link, "Plan.docx", item, |path| {
                assert!(path.starts_with(home.path()), "{}", path.display());
                opened = Some(std::fs::read_to_string(path).unwrap());
            })
            .await;
        assert_eq!(opened.as_deref(), copy);
        if copy.is_some() {
            let says = "You're editing a copy. Changes you save don't go to Teams.";
            assert_eq!((msg.as_str(), intent), (says, "success"));
        } else {
            assert!(msg.starts_with("Plan.docx didn't open: "), "{msg}");
            assert_eq!(intent, "error");
        }
    }
}

/// TASK-0683 (Codex on #1237): Settings' bindings follow Teams' live
/// settings however they are put in place: the count they read is the
/// installs' own, and nothing else counts.
#[test]
fn settings_count_every_install_of_the_live_settings() {
    let src = include_str!("backend_settings.rs");
    let at = src.find("fn initialize(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    assert!(
        body.contains("api::ecs::on_install(ecs_installed);"),
        "{body}"
    );
    assert_eq!(src.matches("set_ecs_loads(").count(), 1);
}

/// TASK-1177: every reader of the messaging policy goes through the one
/// that lets the open chat follow it, which tells it only after a change.
#[test]
fn every_messaging_policy_read_lets_the_open_chat_follow_it() {
    let direct = "api::custom_emoji::messaging_policy(";
    let through = "super::messaging_policy(&client).await";
    for (name, src) in [
        ("backend_chat.rs", include_str!("backend_chat.rs")),
        ("backend_settings.rs", include_str!("backend_settings.rs")),
    ] {
        assert!(!src.contains(direct), "{name} reads the policy itself");
        assert_eq!(src.matches(through).count(), 1, "{name}");
    }
    let src = include_str!("backend.rs");
    assert_eq!(src.matches(direct).count(), 1);
    let at = src.find("async fn messaging_policy(").unwrap();
    let body = &src[at..at + src[at..].find("\n}\n").unwrap()];
    assert!(body.contains("take_changed(client)") && body.contains("follow_receipts_policy()"));
}

/// An urgent message's reminders on the mock server, the clock stepped: the
/// loop runs beside the test, which counts its reminders.
struct Urgent {
    reminded: std::rc::Rc<std::cell::RefCell<Vec<Option<bool>>>>,
    task: tokio::task::JoinHandle<()>,
}

/// An unread urgent message `id` in `chat` as the service has it.
fn urgent_message(server: &MockServer, chat: &str, id: &str, props: serde_json::Value) {
    let conv = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}",
        api::path_segment(chat)
    );
    server.json(
        "GET",
        &format!("{conv}/messages/{id}"),
        200,
        json!({ "id": id, "messagetype": "RichText/Html", "content": "<p>now, please</p>",
                "from": "https://x/v1/users/ME/contacts/8:orgid:pat", "imdisplayname": "Pat",
                "originalarrivaltime": "2026-12-20T10:00:00.000Z", "properties": props }),
    );
}

/// How far you've read `chat`, as the service has it.
fn read_up_to(server: &MockServer, chat: &str, id: &str) {
    let conv = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}",
        api::path_segment(chat)
    );
    server.json(
        "GET",
        &format!("{conv}?"),
        200,
        json!({ "id": chat, "properties": { "consumptionhorizon": format!("{id};{id};c") } }),
    );
}

/// The reminders of `id` in `chat` for the sign-in now, as the app runs them
/// (a reminder goes out unless the service says it's read).
fn urgent_reminders(chat: &str, id: &str) -> Urgent {
    let reminded = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let (seen, chat, id) = (reminded.clone(), chat.to_string(), id.to_string());
    let sign_in = teams_cli::auth::sign_in();
    let task = tokio::task::spawn_local(async move {
        chat::urgent_repeats(sign_in, &chat, &id, |read| {
            let due = chat::urgent_reminder_due(read, false, false, false);
            if due {
                seen.borrow_mut().push(read);
            }
            std::future::ready(due)
        })
        .await;
    });
    Urgent { reminded, task }
}

impl Urgent {
    fn count(&self) -> usize {
        self.reminded.borrow().len()
    }

    /// The round begun is over: reminded `n` times in all, or it ended.
    /// (The bound only ends a deadlock; it measures nothing.)
    async fn until(&self, n: usize) {
        let bound = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while self.count() < n && !self.task.is_finished() {
            assert!(std::time::Instant::now() < bound, "the round never ended");
            tokio::task::yield_now().await;
        }
    }
}

/// Step the clock by `by`: the reminders waiting are let to wait first, and
/// the network then runs in real time.
async fn step_clock(by: std::time::Duration) {
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    tokio::time::pause();
    tokio::time::advance(by).await;
    tokio::time::resume();
}

/// TASK-1069: an urgent message comes to one account; after a switch to
/// another (in the same chat) before the next round, or a sign-out and in
/// again of the same one, the reminders are over: nothing is asked under
/// the sign-in there now, and nobody is notified.
#[tokio::test]
async fn urgent_reminders_end_with_the_sign_in_they_came_to() {
    let local = tokio::task::LocalSet::new();
    let test = async {
        let server = MockServer::start();
        let _first = server.sign_in();
        let (chat, id) = ("19:urgent-switch-net1069@thread.v2", "1797800000500");
        urgent_message(&server, chat, id, json!({ "importance": "urgent" }));
        read_up_to(&server, chat, "1797800000100");
        for same_account in [false, true] {
            let _first = server.sign_in();
            let reminders = urgent_reminders(chat, id);
            step_clock(chat::URGENT_REPEAT_EVERY).await;
            reminders.until(1).await;
            assert_eq!(*reminders.reminded.borrow(), [Some(false)]);
            let asked = server.requests().len();
            server.sign_out();
            let mut config = teams_cli::test_support::signed_in_config();
            // (Lapsed: a client made for a round now would renew it.)
            config.access_token = Some(teams_cli::auth::StoredToken::new("old".into(), Some(0)));
            if !same_account {
                config.set_identity(teams_cli::identity::AccountIdentity::work(
                    "99999999-0000-0000-0000-000000001069",
                    Some(teams_cli::test_support::TENANT.into()),
                    Some("Other User".into()),
                    Some("other.user@example.test".into()),
                ));
            }
            server.sign_in_with(config);
            step_clock(chat::URGENT_REPEAT_EVERY).await;
            reminders.until(2).await;
            let case = format!("the same account again: {same_account}");
            assert_eq!(server.requests().len(), asked, "a read after it, {case}");
            assert_eq!(reminders.count(), 1, "a reminder after it, {case}");
            assert!(reminders.task.is_finished(), "{case}");
        }
    };
    local.run_until(test).await;
}

/// TASK-1069: a sign-out while a round's own requests are on their way, at
/// each of them in turn (the tokens' renewal, how far you've read, the
/// message): the chat service is asked nothing after it and nobody is
/// notified. Without one each of these rounds asks both and reminds.
#[tokio::test]
async fn a_switch_during_an_urgent_round_ends_it() {
    let local = tokio::task::LocalSet::new();
    let test = async {
        let (chat, id) = ("19:urgent-during-net1069@thread.v2", "1797800000500");
        let conv = format!(
            "{CHAT_SVC}/v1/users/ME/conversations/{}",
            api::path_segment(chat)
        );
        let token =
            json!({ "token_type": "Bearer", "access_token": "renewed", "expires_in": 3600 });
        let read = json!({ "id": chat, "properties": {
            "consumptionhorizon": "1797800000100;1797800000100;c" } });
        let message = json!({ "id": id, "messagetype": "RichText/Html",
            "content": "<p>now, please</p>", "from": "https://x/v1/users/ME/contacts/8:orgid:pat",
            "imdisplayname": "Pat", "originalarrivaltime": "2026-12-20T10:00:00.000Z",
            "properties": { "importance": "urgent" } });
        // Each request, its answer, and how many the chat service had by then.
        let held = [
            (
                "POST",
                "https://login.microsoftonline.com/".to_string(),
                token,
                0,
            ),
            ("GET", format!("{conv}?"), read, 1),
            ("GET", format!("{conv}/messages/{id}"), message, 2),
        ];
        for (at, (_, held_at, _, asked_by_then)) in held.iter().enumerate() {
            for signs_out in [false, true] {
                let case = format!("at {held_at}, signed out: {signs_out}");
                let server = MockServer::start();
                let mut config = teams_cli::test_support::signed_in_config();
                config.access_token =
                    Some(teams_cli::auth::StoredToken::new("old".into(), Some(0)));
                server.sign_in_with(config);
                let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
                let (release, released) = std::sync::mpsc::channel::<()>();
                let gate = std::sync::Mutex::new(Some((entered_tx, released)));
                let gate = std::sync::Arc::new(gate);
                for (i, (method, url, answer, _)) in held.iter().enumerate() {
                    let (gate, answer) = (gate.clone(), answer.clone());
                    server.on(method, url, move |_| {
                        // (Its first request only.)
                        let first = (i == at).then(|| gate.lock().unwrap().take()).flatten();
                        if let Some((entered, released)) = first {
                            let _ = entered.send(());
                            let _ = released.recv();
                        }
                        Reply::json(200, answer.clone())
                    });
                }
                let reminders = urgent_reminders(chat, id);
                step_clock(chat::URGENT_REPEAT_EVERY).await;
                while entered.try_recv().is_err() {
                    assert!(!reminders.task.is_finished(), "{case}");
                    tokio::task::yield_now().await;
                }
                if signs_out {
                    server.sign_out();
                }
                release.send(()).unwrap();
                reminders.until(1).await;
                let asked = server.requests_to(CHAT_SVC).len();
                if signs_out {
                    assert_eq!(reminders.count(), 0, "a reminder after it, {case}");
                    assert_eq!(asked, *asked_by_then, "asked after it, {case}");
                    assert!(reminders.task.is_finished(), "{case}");
                } else {
                    assert_eq!((reminders.count(), asked), (1, 2), "{case}");
                    reminders.task.abort();
                }
            }
        }
    };
    local.run_until(test).await;
}

/// TASK-1262: an urgent message its sender deleted reminds no more, nor does
/// one that is gone or whose chat you were taken out of. While it can't be
/// read (offline, a token refused, the service failing) it may still be
/// there: the reminders go on.
#[tokio::test]
async fn urgent_reminders_end_when_the_sender_deletes_the_message() {
    let local = tokio::task::LocalSet::new();
    let test = async {
        let (chat, id) = ("19:urgent-deleted-net1262@thread.v2", "1797800000500");
        let message = format!(
            "{CHAT_SVC}/v1/users/ME/conversations/{}/messages/{id}",
            api::path_segment(chat)
        );
        let unread = [
            ("offline", Reply::hang_up()),
            ("a token refused", Reply::json(401, json!({}))),
            ("the service failing", Reply::json(500, json!({}))),
        ];
        // (Deleted: the service has it, with nothing left of it but when.)
        let deleted = json!({ "id": id, "messagetype": "RichText/Html", "content": "",
            "from": "https://x/v1/users/ME/contacts/8:orgid:pat", "imdisplayname": "Pat",
            "originalarrivaltime": "2026-12-20T10:00:00.000Z",
            "properties": { "deletetime": "1797800300000" } });
        let gone = [
            ("deleted", Reply::json(200, deleted)),
            ("gone", Reply::json(404, json!({}))),
            ("out of the chat", Reply::json(403, json!({}))),
        ];
        for ((why, answer), (what, last)) in unread.into_iter().zip(gone) {
            let server = MockServer::start();
            server.sign_in();
            read_up_to(&server, chat, "1797800000100");
            server.on("GET", &message, move |_| answer.clone());
            let reminders = urgent_reminders(chat, id);
            step_clock(chat::URGENT_REPEAT_EVERY).await;
            reminders.until(1).await;
            assert_eq!(reminders.count(), 1, "{why}");
            assert!(!reminders.task.is_finished(), "{why}");

            server.on("GET", &message, move |_| last.clone());
            step_clock(chat::URGENT_REPEAT_EVERY).await;
            reminders.until(2).await;
            assert_eq!(reminders.count(), 1, "a reminder of a message {what}");
            assert!(reminders.task.is_finished(), "{what}");
        }
    };
    local.run_until(test).await;
}

/// TASK-1069: under the sign-in they came to, each urgent message's
/// reminders go on as before, over its silent renewal too: two in one chat
/// each their own, one read elsewhere (or answered, which reads it) and one
/// no longer urgent stop, a PC that slept an hour gets one, not a burst, and
/// ten are all.
#[tokio::test]
async fn urgent_reminders_go_on_until_read_or_withdrawn() {
    let local = tokio::task::LocalSet::new();
    let test = async {
        let server = MockServer::start();
        server.sign_in();
        let chat = "19:urgent-two-net1069@thread.v2";
        let (one, two) = ("1797800000500", "1797800000600");
        let urgent = json!({ "importance": "urgent" });
        urgent_message(&server, chat, one, urgent.clone());
        urgent_message(&server, chat, two, urgent.clone());
        read_up_to(&server, chat, "1797800000100");
        let (first, second) = (urgent_reminders(chat, one), urgent_reminders(chat, two));
        step_clock(std::time::Duration::from_secs(3600)).await;
        first.until(1).await;
        second.until(1).await;
        // (Asleep for thirty rounds: one each, and no more until the next.)
        step_clock(chat::URGENT_REPEAT_EVERY / 2).await;
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }
        assert_eq!((first.count(), second.count()), (1, 1), "a burst");
        // The sign-in renewed itself meanwhile: a new session, the same one.
        let (session, sign_in) = (teams_cli::auth::session(), teams_cli::auth::sign_in());
        server.renew_sign_in();
        assert_ne!(teams_cli::auth::session(), session);
        assert_eq!(teams_cli::auth::sign_in(), sign_in);
        // The first read on another device.
        read_up_to(&server, chat, one);
        step_clock(chat::URGENT_REPEAT_EVERY).await;
        first.until(2).await;
        second.until(2).await;
        assert_eq!((first.count(), second.count()), (1, 2));
        assert!(first.task.is_finished() && !second.task.is_finished());
        // The second edited: no longer urgent.
        urgent_message(&server, chat, two, json!({ "importance": "" }));
        step_clock(chat::URGENT_REPEAT_EVERY).await;
        second.until(3).await;
        assert_eq!(second.count(), 2);
        assert!(second.task.is_finished());

        // Never read: ten, then none.
        let three = "1797800000800";
        urgent_message(&server, chat, three, urgent);
        let third = urgent_reminders(chat, three);
        for n in 1..=chat::URGENT_REPEATS as usize {
            step_clock(chat::URGENT_REPEAT_EVERY).await;
            third.until(n).await;
            assert_eq!(third.count(), n);
        }
        step_clock(chat::URGENT_REPEAT_EVERY).await;
        third.until(11).await;
        assert_eq!(third.count(), 10);
    };
    local.run_until(test).await;
}

/// A request held at the server, its first one only, until the test lets it
/// go: what happens meanwhile happens while the app waits for the answer.
struct Held {
    come: std::sync::mpsc::Receiver<()>,
    go: std::sync::mpsc::Sender<()>,
}

/// Holds the next `method` request to `url`, answered with `answer`.
fn hold(server: &MockServer, method: &str, url: &str, answer: serde_json::Value) -> Held {
    let (come_tx, come) = std::sync::mpsc::channel::<()>();
    let (go, go_rx) = std::sync::mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(Some((come_tx, go_rx)));
    server.on(method, url, move |_| {
        let first = gate.lock().unwrap().take();
        if let Some((come, go)) = first {
            let _ = come.send(());
            let _ = go.recv();
        }
        Reply::json(200, answer.clone())
    });
    Held { come, go }
}

/// What may happen to a sign-in while something asked in it is on its way,
/// and whether the answer still counts.
const MEANWHILE: [(&str, bool); 3] = [("nothing", true), ("renewed", true), ("signed out", false)];

impl Held {
    /// Once the request has come, `what` ([`MEANWHILE`]) happens, and it's
    /// let go.
    async fn meanwhile(&self, server: &MockServer, what: &str) {
        while self.come.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        match what {
            "renewed" => server.renew_sign_in(),
            "signed out" => server.sign_out(),
            _ => {}
        }
        self.go.send(()).unwrap();
    }
}

/// TASK-1264: the presence poll's answer is applied while the sign-in it
/// was asked in goes on, over its silent renewal too, and not after a
/// sign-out: it's about the chats of an account that is gone.
#[tokio::test]
async fn a_presence_answer_stays_with_the_sign_in_it_was_asked_in() {
    for (what, applied) in MEANWHILE {
        let server = MockServer::start();
        server.sign_in();
        server.mint_tokens();
        let held = hold(
            &server,
            "POST",
            &format!("{UPS}/v1/presence/getpresence/"),
            json!([{"mri": "8:orgid:pat", "presence":
                {"availability": "Busy", "activity": "InACall"}}]),
        );
        let http = teams_cli::auth::token_hosts::http_client();
        let (sign_in, mris) = (teams_cli::auth::sign_in(), ["8:orgid:pat".to_string()]);
        let mut got = Vec::new();
        let round = chat::presence_round(&http, sign_in, &mris, |list| {
            got.extend(list.into_iter().map(|p| (p.mri, p.availability)));
        });
        tokio::join!(round, held.meanwhile(&server, what));
        let busy = [("8:orgid:pat".to_string(), "Busy".to_string())];
        assert_eq!(got, if applied { &busy[..] } else { &[] }, "{what}");
    }
}

/// TASK-1264: so do your priority access list and the people you're told
/// about when they become available; after a sign-out neither is even asked
/// for.
#[tokio::test]
async fn the_presence_lists_stay_with_the_sign_in_they_were_asked_in() {
    for (what, counts) in MEANWHILE {
        let server = MockServer::start();
        server.sign_in();
        server.mint_tokens();
        server.json(
            "GET",
            &format!("{MT}/beta/userSettings/breakthroughlist"),
            200,
            json!({ "value": ["8:orgid:Boss"] }),
        );
        let held = hold(
            &server,
            "GET",
            &format!("{MT}/beta/contactsv3/"),
            json!({ "contacts": [{ "mri": "8:orgid:Pat", "id": "c1",
                "systemTags": [{ "displayName": "Tagged" }] }] }),
        );
        let sign_in = teams_cli::auth::sign_in();
        let (lists, ()) =
            tokio::join!(chat::presence_lists(sign_in), held.meanwhile(&server, what));
        let both = (
            Some(vec!["8:orgid:boss".to_string()]),
            Some(vec!["8:orgid:pat".to_string()]),
        );
        assert_eq!(lists, counts.then_some(both), "{what}");

        server.sign_out();
        let asked = server.requests().len();
        assert_eq!(chat::presence_lists(sign_in).await, None);
        assert_eq!(server.requests().len(), asked, "asked after a sign-out");
    }
}

/// TASK-1264: a Premium trial being set up is asked about, and the licence
/// renewed once it's active, for the sign-in it was started in: over its
/// silent renewal too, and after a sign-out nothing more is asked, whether
/// that comes before the trial is active or with it.
#[tokio::test]
async fn a_premium_trial_is_waited_for_in_its_own_sign_in_only() {
    const TRIAL: &str = "https://teams.microsoft.com/api/authsvc/v1.0/lfts/TeamsPremium";
    const AUTHZ: &str = "https://teams.microsoft.com/api/authsvc/v1.0/authz";
    let trial = |state: i64| json!({ "lowFrictionEntityDetails": { "state": state } });
    for held_at in ["acquire/", "entity"] {
        for (what, goes_on) in MEANWHILE {
            let case = format!("{what} during {held_at}");
            let server = MockServer::start();
            server.sign_in();
            server.mint_tokens();
            server.json("POST", &format!("{TRIAL}/acquire/"), 202, trial(0));
            server.json("GET", &format!("{TRIAL}/entity"), 200, trial(1));
            server.json(
                "POST",
                AUTHZ,
                200,
                json!({ "tokens": { "skypeToken": "s", "expiresIn": 3600 } }),
            );
            let (method, state) = if held_at == "entity" {
                ("GET", 1)
            } else {
                ("POST", 0)
            };
            let held = hold(&server, method, &format!("{TRIAL}/{held_at}"), trial(state));
            let http = teams_cli::auth::token_hosts::http_client();
            let sign_in = teams_cli::auth::sign_in();
            let (active, ()) = tokio::join!(
                start_trial(&http, sign_in, std::time::Duration::ZERO),
                held.meanwhile(&server, what)
            );
            assert_eq!(active.unwrap(), goes_on, "{case}");
            let asked = |url: &str| server.requests_to(url).len();
            assert_eq!(asked(AUTHZ), usize::from(goes_on), "licence, {case}");
            let trials = usize::from(goes_on || held_at == "entity");
            assert_eq!(asked(&format!("{TRIAL}/entity")), trials, "{case}");
        }
    }

    // Another account signed in before anything was asked: no trial for it.
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    server.json("POST", &format!("{TRIAL}/acquire/"), 202, trial(1));
    let http = teams_cli::auth::token_hosts::http_client();
    let sign_in = teams_cli::auth::sign_in();
    server.sign_out();
    server.sign_in();
    let active = start_trial(&http, sign_in, std::time::Duration::ZERO).await;
    let started = server.requests_to(TRIAL).len();
    assert_eq!(started, 0, "a trial for the next account");
    assert!(!active.unwrap());
}
