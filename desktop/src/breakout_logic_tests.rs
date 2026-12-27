// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A breakout rooms action (breakout_logic.rs, TASK-0943.11). What
//! breakout_run_at sends for each is in backend_net_tests.rs.

use super::*;
use serde_json::{Value, json};

const T: &str = "2716d134-5614-4856-a48d-2002edd9a570";
const O: &str = "4287e791-1b98-4963-8b94-281c50472683";

fn thread(n: u32) -> String {
    format!("19:meeting_BR{n}@thread.v2")
}

/// Room `n`, open, with one person in it.
fn room(n: u32) -> br::Room {
    br::Room {
        name: format!("Room {n}"),
        coords: br::Coords::new(T, O, &thread(n), "0").unwrap(),
        join_url: format!("https://join.example/{n}"),
        update_url: format!("https://update.example/{n}"),
        participants: vec![json!({"mri": format!("8:orgid:{n}")})],
        restrict_chat: false,
        open: true,
    }
}

fn threads(rooms: &[br::Coords]) -> Vec<&str> {
    rooms.iter().map(|c| c.thread.as_str()).collect()
}

fn says<T>(r: anyhow::Result<T>) -> String {
    r.err().expect("an error").to_string()
}

#[test]
fn arguments_missing_or_of_another_type_are_empty() {
    assert_eq!(text(&json!("Extra")), "Extra");
    assert_eq!(text(&json!(7)), "");
    assert_eq!(text(&Value::Null), "");
    assert_eq!(total(&json!({"total": 4})), 4);
    assert_eq!(total(&json!({"total": -1})), 0);
    assert_eq!(total(&json!({})), 0);
}

#[test]
fn rooms_open_by_thread_or_all_when_none_is_named() {
    let rooms = [room(1), room(2), room(3)];
    let some = picked(&rooms, &json!([thread(3), thread(1)])).unwrap();
    assert_eq!(
        threads(&some),
        [thread(1), thread(3)],
        "in the rooms' order"
    );
    for all in [json!([]), Value::Null] {
        assert_eq!(picked(&rooms, &all).unwrap().len(), 3, "{all}");
    }
    assert_eq!(says(picked(&rooms, &json!([thread(9)]))), "No rooms");
    assert_eq!(says(picked(&[], &Value::Null)), "No rooms");
}

#[test]
fn rooms_are_created_with_their_people() {
    let made = new_rooms(&json!({"rooms": [
        {"name": "Red", "participants": [{"mri": "8:orgid:1"}]},
        {"participants": "nobody"},
    ]}))
    .unwrap();
    assert_eq!(made.len(), 2);
    assert_eq!(made[0].name, "Red");
    assert_eq!(made[0].participants, [json!({"mri": "8:orgid:1"})]);
    assert_eq!(made[1].name, "");
    assert!(made[1].participants.is_empty());
    for none in [json!({"rooms": []}), json!({})] {
        assert_eq!(says(new_rooms(&none)), "No rooms to create", "{none}");
    }
}

#[test]
fn assigning_replaces_a_rooms_people_and_keeps_the_rest() {
    let rooms = [room(1), room(2)];
    let ann = json!({"mri": "8:orgid:ann"});
    let changed = assigned(
        &rooms,
        &json!({"rooms": [
            {"thread": thread(2), "participants": [ann], "name": "Blue"},
            {"thread": thread(1)},
        ]}),
    )
    .unwrap();
    assert_eq!(
        changed,
        [
            br::Room {
                name: "Blue".into(),
                participants: vec![ann],
                ..room(2)
            },
            // No name given: its own; no people given: emptied.
            br::Room {
                participants: vec![],
                ..room(1)
            },
        ]
    );
    // One room gone fails them all: none is changed.
    let gone = json!({"rooms": [{"thread": thread(1)}, {"thread": thread(9)}]});
    assert_eq!(says(assigned(&rooms, &gone)), "No such room");
    assert!(assigned(&rooms, &json!({})).unwrap().is_empty());
}

#[test]
fn renaming_changes_only_the_name() {
    let rooms = [room(1), room(2)];
    let r = renamed(&rooms, &json!({"thread": thread(2), "name": "Blue"})).unwrap();
    assert_eq!(
        r,
        br::Room {
            name: "Blue".into(),
            ..room(2)
        }
    );
    let gone = json!({"thread": thread(9), "name": "Blue"});
    assert_eq!(says(renamed(&rooms, &gone)), "No such room");
    assert_eq!(find(&rooms, &thread(1)).unwrap(), room(1));
    assert_eq!(says(find(&rooms, "")), "No such room");
}

#[test]
fn only_a_csv_file_is_imported() {
    let file = |p: &str| csv_file(&json!({ "path": p }));
    assert_eq!(
        file("file:///tmp/my%20rooms.CSV").unwrap(),
        std::path::Path::new("/tmp/my rooms.CSV"),
        "the dialog's URL, decoded"
    );
    assert!(file("/tmp/rooms.csv").is_ok());
    for p in ["/tmp/rooms.txt", "/tmp/rooms", "/tmp/rooms.csv.exe", ""] {
        assert_eq!(says(file(p)), CSV_REFUSED, "{p}");
    }
}

#[test]
fn a_csvs_people_are_matched_to_the_invitees_by_email() {
    let import = br::CsvImport {
        rooms: vec![
            (
                "Red".into(),
                vec!["ann@x.test".into(), "bo@x.test".into(), "who@x.test".into()],
            ),
            ("Blue".into(), vec!["cy@x.test".into(), "di@x.test".into()]),
        ],
        warnings: vec!["MALFORMED_ENTRIES"],
    };
    let invitees = [
        json!({"upn": "Ann@X.test", "mri": "8:orgid:a", "objectId": "a", "tenantId": "their-tenant"}),
        // (No sign-in name: by email.)
        json!({"email": "bo@x.test", "mri": "8:orgid:b", "objectId": "b"}),
        // (Not known fully: left out, as someone not invited is.)
        json!({"upn": "cy@x.test", "mri": "8:orgid:c"}),
        json!({"upn": "di@x.test", "objectId": "d"}),
    ];
    let (rooms, warnings) = imported(&import, &invitees, "our-tenant");
    assert_eq!(rooms.len(), 2);
    assert_eq!(rooms[0].name, "Red");
    assert_eq!(
        rooms[0].participants,
        [
            json!({"upn": "ann@x.test", "mri": "8:orgid:a", "objectId": "a",
                   "role": "admin", "tenantId": "their-tenant"}),
            json!({"upn": "bo@x.test", "mri": "8:orgid:b", "objectId": "b",
                   "role": "admin", "tenantId": "our-tenant"}),
        ]
    );
    assert_eq!(rooms[1].name, "Blue");
    assert!(rooms[1].participants.is_empty(), "the room is still made");
    // The file's own warnings, then one for all three left out.
    assert_eq!(warnings, ["MALFORMED_ENTRIES", "UNMATCHED_PARTICIPANTS"]);

    let known = br::CsvImport {
        rooms: vec![("Red".into(), vec!["ann@x.test".into()])],
        warnings: vec![],
    };
    assert!(imported(&known, &invitees, "our-tenant").1.is_empty());
}

#[test]
fn an_import_deletes_the_old_rooms_as_a_change_of_its_own() {
    let v = replaced_version("me-1_change-1");
    let (me, change) = v.split_once('_').unwrap();
    assert_eq!(me, "me-1", "still ours");
    assert_ne!(change, "change-1");
    assert!(uuid::Uuid::parse_str(change).is_ok(), "{v}");
    assert_eq!(replaced_version(""), "", "before the meeting: none");
}

#[test]
fn the_window_gets_the_rooms_settings_and_warnings() {
    let settings = br::Settings {
        allow_select: true,
        ..Default::default()
    };
    let closed = br::Room {
        open: false,
        ..room(2)
    };
    let v = state(&[room(1), closed], &settings, &["LIMIT_EXCEEDED".into()]);
    assert_eq!(
        v["rooms"][0],
        json!({"name": "Room 1", "thread": thread(1), "join_url": "https://join.example/1",
               "open": true, "participants": [{"mri": "8:orgid:1"}]})
    );
    assert_eq!(v["rooms"][1]["open"], false);
    assert_eq!(v["settings"]["allow_select"], true);
    assert_eq!(v["loaded"], true);
    assert_eq!(v["warnings"], json!(["LIMIT_EXCEEDED"]));
}
