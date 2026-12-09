// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Breakout rooms' requests against the local test server.

use super::*;
use crate::test_support::{ME_OID, MINTED_TOKEN, MockServer, Reply, TENANT};

const BR: &str = "https://teams.microsoft.com/api/mt/amer/beta/breakoutRoom/";

fn main_coords() -> Coords {
    Coords::new(TENANT, ME_OID, "19:meeting_MAIN@thread.v2", "0").unwrap()
}

fn main_path() -> String {
    format!("{TENANT}/{ME_OID}/19_meeting_MAIN@thread.v2/0")
}

fn room(n: u32, people: usize) -> Value {
    json!({
        "roomName": format!("Room {n}"),
        "threadId": format!("19_meeting_R{n}@thread.v2"),
        "participants": (0..people).map(|i| json!({"mri": format!("8:orgid:{i}")})).collect::<Vec<_>>(),
        "restrictChatAccess": false,
        "meetingJoinUrl": format!("https://teams.microsoft.com/l/meetup-join/r{n}"),
        "meetingUpdateUrl": format!("https://api.scheduler.teams.microsoft.com/teams/r{n}"),
    })
}

fn reply(key: &str, rooms: Vec<Value>) -> Value {
    json!({"tenantId": TENANT, "organizerId": ME_OID, key: rooms})
}

fn bearer() -> String {
    format!("Bearer {MINTED_TOKEN}")
}

#[tokio::test]
async fn create_posts_the_rooms_and_reads_them_back() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        &format!("{BR}{}", main_path()),
        200,
        reply("breakoutMeetings", vec![room(1, 0), room(2, 1)]),
    );
    let settings = Settings {
        allow_select: true,
        room_duration: Some(15),
        ..Default::default()
    };
    let rooms = create(
        &client,
        &main_coords(),
        &[
            NewRoom {
                name: "Room 1".into(),
                participants: vec![],
            },
            NewRoom {
                name: "Room 2".into(),
                participants: vec![json!({"mri": "8:orgid:0"})],
            },
        ],
        Some(&settings),
        "me_v1",
    )
    .await
    .unwrap();
    assert_eq!(rooms.len(), 2);
    // The reply's tenant and organizer fill each room's coordinates.
    assert_eq!(rooms[0].coords.tenant, TENANT);
    assert_eq!(rooms[0].coords.organizer, ME_OID);
    assert_eq!(rooms[0].coords.message, "0");
    assert_eq!(rooms[1].coords.thread, "19:meeting_R2@thread.v2");
    assert!(!rooms[0].open, "no one in it");
    assert!(rooms[1].open);

    let sent = &server.requests_to(BR)[0];
    assert_eq!(sent.method, "POST");
    assert_eq!(
        sent.path(),
        format!("/api/mt/amer/beta/breakoutRoom/{}", main_path())
    );
    assert_eq!(sent.query("newVersion").as_deref(), Some("me_v1"));
    assert_eq!(sent.header("authorization"), Some(bearer().as_str()));
    let body = sent.json();
    assert_eq!(body["breakoutRoomConfigurations"]["roomCount"], 2);
    assert_eq!(
        body["preconfiguration"],
        json!([
            {"name": "Room 1", "participants": []},
            {"name": "Room 2", "participants": [{"mri": "8:orgid:0"}]},
        ])
    );
    assert_eq!(body["settings"], settings.body());
}

#[tokio::test]
async fn list_and_errors() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{BR}bulk/{}", main_path());
    server.json(
        "GET",
        &url,
        200,
        reply(
            "breakoutRoomMeetings",
            vec![room(1, 2), json!({"roomName": "no thread"})],
        ),
    );
    let rooms = list(&client, &main_coords()).await.unwrap();
    // A room without valid coordinates is left out.
    assert_eq!(rooms.len(), 1);
    assert_eq!(rooms[0].name, "Room 1");
    assert_eq!(rooms[0].participants.len(), 2);
    assert_eq!(
        rooms[0].update_url,
        "https://api.scheduler.teams.microsoft.com/teams/r1"
    );
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].method, "GET");
    assert_eq!(sent[0].query("newVersion"), None);

    // An error names the action and the status.
    server.on("GET", &url, |_| Reply::text(403, "Forbidden by policy"));
    let e = list(&client, &main_coords()).await.unwrap_err();
    let e = format!("{e:#}");
    assert!(e.contains("Breakout rooms: HTTP 403"), "{e}");
    assert!(e.contains("Forbidden by policy"), "{e}");
    // A reply that isn't JSON reads as no rooms.
    server.on("GET", &url, |_| Reply::text(200, "ok"));
    assert!(list(&client, &main_coords()).await.unwrap().is_empty());
}

#[tokio::test]
async fn assign_open_and_close_send_the_rooms_coordinates() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let rooms = rooms_from(&reply("breakoutRooms", vec![room(1, 1), room(2, 2)]));
    server.json(
        "PUT",
        &format!("{BR}bulk/v2/"),
        200,
        reply("breakoutRooms", vec![room(1, 1)]),
    );
    let got = assign(&client, &main_coords(), &rooms, 3, "v2")
        .await
        .unwrap();
    assert_eq!(got.len(), 1);
    let sent = &server.requests_to(&format!("{BR}bulk/v2/"))[0];
    assert_eq!(sent.method, "PUT");
    assert_eq!(sent.query("newVersion").as_deref(), Some("v2"));
    let body = sent.json();
    assert_eq!(body["totalParticipantCount"], 3);
    assert_eq!(
        body["breakoutRooms"][1],
        json!({
            "coordinates": rooms[1].coords.json(),
            "participants": rooms[1].participants,
            "settings": {},
        })
    );

    server.on("POST", &format!("{BR}open/"), |_| Reply::status(204));
    server.on("POST", &format!("{BR}close/"), |_| Reply::status(204));
    let coords: Vec<Coords> = rooms.iter().map(|r| r.coords.clone()).collect();
    open(&client, &main_coords(), &coords, 3, "").await.unwrap();
    close(&client, &main_coords(), &coords[..1], 3, "v3")
        .await
        .unwrap();
    let o = &server.requests_to(&format!("{BR}open/"))[0];
    assert_eq!(
        o.path(),
        format!("/api/mt/amer/beta/breakoutRoom/open/{}", main_path())
    );
    assert_eq!(o.query("newVersion"), None, "no version, no query");
    assert_eq!(
        o.json(),
        json!({
            "rooms": [{"coordinates": coords[0].json()}, {"coordinates": coords[1].json()}],
            "useNewTimerFlow": true,
            "totalParticipantCount": 3,
        })
    );
    let c = &server.requests_to(&format!("{BR}close/"))[0];
    assert_eq!(c.query("newVersion").as_deref(), Some("v3"));
    assert_eq!(
        c.json(),
        json!({"rooms": [{"coordinates": coords[0].json()}], "totalParticipantCount": 3})
    );

    server.on("POST", &format!("{BR}open/"), |_| Reply::status(500));
    let e = open(&client, &main_coords(), &coords, 3, "")
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("Open rooms: HTTP 500"));
    server.on("POST", &format!("{BR}close/"), |_| Reply::status(409));
    let e = close(&client, &main_coords(), &coords, 3, "")
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("Close rooms: HTTP 409"));
    server.on("PUT", &format!("{BR}bulk/v2/"), |_| Reply::status(400));
    assert!(
        assign(&client, &main_coords(), &rooms, 3, "")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn settings_are_read_and_changed() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{BR}settings/{}", main_path());
    server.json(
        "GET",
        &url,
        200,
        json!({
            "allowUsersToSelectBreakoutRoom": true,
            "roomDuration": "00:45:00",
            "managers": [{"upn": "m@x"}],
            "extensionData": {"allowJoinBackToMainMeeting": "True", "allowMoveParticipantsAutomatically": "false"},
        }),
    );
    let s = settings(&client, &main_coords()).await.unwrap();
    assert_eq!(
        s,
        Settings {
            allow_select: true,
            room_duration: Some(45),
            allow_return: Some(true),
            auto_move: Some(false),
            managers: Some(json!([{"upn": "m@x"}])),
        }
    );

    // A change answered with the new settings, then with nothing (the
    // settings sent are kept).
    let change = Settings::from_args(&json!({
        "allow_select": false, "room_duration": 0, "allow_return": false, "auto_move": true,
    }));
    assert_eq!(change.room_duration, None);
    server.json(
        "PUT",
        &url,
        200,
        json!({"allowUsersToSelectBreakoutRoom": false, "roomDuration": 30}),
    );
    let got = set_settings(&client, &main_coords(), &change, "v")
        .await
        .unwrap();
    assert_eq!(got.room_duration, Some(30));
    assert_eq!(got.allow_return, None);
    let sent = server
        .requests_to(&url)
        .into_iter()
        .find(|r| r.method == "PUT")
        .unwrap();
    assert_eq!(sent.query("newVersion").as_deref(), Some("v"));
    assert_eq!(
        sent.json(),
        json!({
            "allowUsersToSelectBreakoutRoom": false,
            "extensionData": {"allowJoinBackToMainMeeting": "false", "allowMoveParticipantsAutomatically": "true"},
        })
    );
    server.on("PUT", &url, |_| Reply::status(204));
    let got = set_settings(&client, &main_coords(), &change, "v")
        .await
        .unwrap();
    assert_eq!(got, change);
    server.on("GET", &url, |_| Reply::status(404));
    assert!(settings(&client, &main_coords()).await.is_err());
}

#[tokio::test]
async fn rooms_are_added_renamed_and_deleted() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    for method in ["POST", "PUT", "DELETE"] {
        server.on(method, BR, |_| Reply::status(204));
    }
    add_room(
        &client,
        &main_coords(),
        "Room 9",
        &[json!({"mri": "8:orgid:1"})],
        "v1",
    )
    .await
    .unwrap();
    let rooms = rooms_from(&reply("breakoutRooms", vec![room(1, 1), room(2, 0)]));
    let mut renamed = rooms[0].clone();
    renamed.name = "Renamed".into();
    renamed.restrict_chat = true;
    update_room(&client, &renamed, "v2").await.unwrap();
    delete_room(&client, &rooms[1].coords, "v3").await.unwrap();
    let mut no_links = rooms[1].clone();
    no_links.join_url.clear();
    delete_all(&client, &main_coords(), &[rooms[0].clone(), no_links], "v4")
        .await
        .unwrap();

    let sent = server.requests_to(BR);
    assert_eq!(sent.len(), 4);
    assert_eq!(sent[0].method, "POST");
    assert_eq!(
        sent[0].path(),
        format!("/api/mt/amer/beta/breakoutRoom/add/{}", main_path())
    );
    assert_eq!(
        sent[0].json(),
        json!({"name": "Room 9", "participants": [{"mri": "8:orgid:1"}]})
    );
    assert_eq!(sent[1].method, "PUT");
    assert_eq!(
        sent[1].path(),
        format!("/api/mt/amer/beta/breakoutRoom/{TENANT}/{ME_OID}/19_meeting_R1@thread.v2/0")
    );
    assert_eq!(
        sent[1].json(),
        json!({"name": "Renamed", "participants": [{"mri": "8:orgid:0"}], "restrictChatAccess": true})
    );
    assert_eq!(sent[2].method, "DELETE");
    assert_eq!(
        sent[2].path(),
        format!("/api/mt/amer/beta/breakoutRoom/{TENANT}/{ME_OID}/19_meeting_R2@thread.v2/0")
    );
    assert_eq!(sent[2].query("newVersion").as_deref(), Some("v3"));
    assert!(sent[2].body.is_empty());
    assert_eq!(sent[3].method, "DELETE");
    assert_eq!(
        sent[3].path(),
        format!("/api/mt/amer/beta/breakoutRoom/rooms/all/{}", main_path())
    );
    // Only the rooms with both links.
    assert_eq!(
        sent[3].json(),
        json!([{
            "meetingJoinUrl": "https://teams.microsoft.com/l/meetup-join/r1",
            "meetingUpdateUrl": "https://api.scheduler.teams.microsoft.com/teams/r1",
        }])
    );

    for method in ["POST", "PUT", "DELETE"] {
        server.on(method, BR, |_| Reply::status(500));
    }
    assert!(
        add_room(&client, &main_coords(), "x", &[], "")
            .await
            .is_err()
    );
    assert!(update_room(&client, &renamed, "").await.is_err());
    assert!(delete_room(&client, &rooms[1].coords, "").await.is_err());
    assert!(
        delete_all(&client, &main_coords(), &rooms, "")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn announce_posts_to_the_rooms_chats() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{BR}announce/{}", main_path());
    server.on("POST", &url, |_| Reply::json(200, json!({})));
    let threads = vec!["19:meeting_R1@thread.v2".to_string()];
    announce(&client, &main_coords(), &threads, "Five minutes left")
        .await
        .unwrap();
    let sent = server.requests_to(&url);
    assert_eq!(
        sent[0].json(),
        json!({"roomThreadIds": ["19:meeting_R1@thread.v2"], "message": "Five minutes left"})
    );
    assert_eq!(sent[0].query("newVersion"), None);
    // Nothing to say: nothing sent.
    assert!(
        announce(&client, &main_coords(), &threads, "  ")
            .await
            .is_err()
    );
    assert_eq!(server.requests_to(&url).len(), 1);
    server.on("POST", &url, |_| Reply::status(502));
    let e = announce(&client, &main_coords(), &threads, "x")
        .await
        .unwrap_err();
    assert!(format!("{e:#}").starts_with("Announcement"));
}

#[tokio::test]
async fn a_client_without_a_middle_tier_sends_nothing() {
    let server = MockServer::start();
    let mut cfg = crate::test_support::signed_in_config();
    cfg.set_region_gtms(json!({}));
    let client = server.sign_in_with(cfg);
    server.mint_tokens();
    let e = list(&client, &main_coords()).await.unwrap_err();
    assert!(format!("{e:#}").contains("middle-tier"), "{e:#}");
    assert!(server.requests_to(BR).is_empty());
}

#[test]
fn durations_and_versions() {
    assert_eq!(duration_minutes(&json!(20)), Some(20));
    assert_eq!(duration_minutes(&json!(0)), None);
    assert_eq!(duration_minutes(&json!("2")), Some(120));
    assert_eq!(duration_minutes(&json!("x:10")), None);
    assert_eq!(duration_minutes(&json!(null)), None);
    let v = new_version("");
    let (me, id) = v.split_once('_').unwrap();
    assert!(uuid::Uuid::parse_str(me).is_ok());
    assert!(uuid::Uuid::parse_str(id).is_ok());
    assert_eq!(versioned("a/b".into(), ""), "a/b");
    assert_eq!(versioned("a/b".into(), "v"), "a/b?newVersion=v");
}

#[test]
fn csv_limits_and_quotes() {
    // Quoted commas and doubled quotes; a byte-order mark; no header.
    let import = parse_csv(
        "\u{feff}\"Room \"\"A\"\", 1\",a@x.com\n\nRoom B,b@x.com,extra\n,c@x.com\nRoom C,no-at\n",
    )
    .unwrap();
    assert_eq!(
        import.rooms,
        vec![
            ("Room \"A\", 1".to_string(), vec!["a@x.com".to_string()]),
            ("Room B".to_string(), vec!["b@x.com".to_string()]),
        ]
    );
    assert_eq!(import.warnings, vec!["MALFORMED_ENTRIES"]);
    // More than 100 rooms: the rest are left out.
    let many: String = (0..105).map(|i| format!("Room {i},p{i}@x.com\n")).collect();
    let import = parse_csv(&many).unwrap();
    assert_eq!(import.rooms.len(), 100);
    assert_eq!(import.warnings, vec!["LIMIT_EXCEEDED"]);
    // More than 1000 people: cut at 1000.
    let crowd: String = (0..1005).map(|i| format!("Big,p{i}@x.com\n")).collect();
    let import = parse_csv(&crowd).unwrap();
    assert_eq!(import.rooms[0].1.len(), 1000);
    assert_eq!(import.warnings, vec!["LIMIT_EXCEEDED"]);
    // Too big a file; a name too long.
    assert!(parse_csv(&"x".repeat(2 * 1024 * 1024 + 1)).is_err());
    let long = format!("{},a@x.com\n", "n".repeat(257));
    assert!(parse_csv(&long).is_err());
}
