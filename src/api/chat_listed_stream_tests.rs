// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! When 48:saved needn't be read (TASK-0909): only while the chat list, as
//! this sign-in read it, has the row the kept count was read with. Each way
//! that can't be told is a read.

use super::net_tests::{CHAT_SVC, chat_list_turn};
use super::*;
use crate::api::quick_views::{ReadOf, StreamRow, saved_read, stream_changed};
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const SAVED: &str = "48:saved";

/// The list as this sign-in read it, `ago` seconds after its older slices
/// were, holding these rows.
fn listed_as(client: &TeamsClient, ago: u64, rows: serde_json::Value) {
    *OLDER.lock().unwrap() = Some(Older {
        mri: client.self_mri().unwrap(),
        read_at: unix_now() - ago,
        conversations: rows.as_array().unwrap().clone(),
        pages: 1,
        whole: true,
        session: client.session(),
    });
    note_listed(client, Some(Default::default()));
}

fn rows(version: serde_json::Value) -> serde_json::Value {
    json!([{"id": "19:other0909@thread.v2", "version": 1},
           {"id": SAVED, "version": version, "lastMessage": {"id": "5", "version": "5"}}])
}

fn kept(version: &str) -> ReadOf {
    let row = StreamRow {
        id: SAVED.into(),
        version: version.into(),
    };
    ReadOf::kept(SAVED, Some(row))
}

#[tokio::test]
async fn saved_stands_while_its_row_has_the_same_id_and_version() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    listed_as(&client, 60, rows(json!(1797300000001_u64)));
    assert!(kept("1797300000001").stands(&client));
    // (The service writes a version as a number or as text.)
    listed_as(&client, 60, rows(json!("1797300000001")));
    assert!(kept("1797300000001").stands(&client));
    // A save, or an un-save, elsewhere: another version, its last message
    // the same.
    listed_as(&client, 60, rows(json!(1797300000002_u64)));
    assert!(!kept("1797300000001").stands(&client), "another version");
    let other = ReadOf::kept(
        SAVED,
        Some(StreamRow {
            id: "48:Saved".into(),
            version: "1797300000002".into(),
        }),
    );
    assert!(!other.stands(&client), "another id");
    assert!(server.requests().is_empty(), "nothing is fetched to tell");
}

#[tokio::test]
async fn saved_is_read_when_its_row_cant_be_told() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    let of = kept("7");
    let stands = || of.stands(&client);

    listed_as(&client, 60, rows(json!(7)));
    assert!(stands());
    assert!(!ReadOf::kept(SAVED, None).stands(&client), "no kept row");

    listed_as(
        &client,
        60,
        json!([{"id": "19:other0909@thread.v2", "version": 7}]),
    );
    assert!(!stands(), "no row");
    for none in [json!(null), json!(""), json!(0), json!("0")] {
        listed_as(&client, 60, rows(none.clone()));
        assert!(!stands(), "no version: {none}");
        let nothing = ReadOf::kept(
            SAVED,
            Some(StreamRow {
                id: SAVED.into(),
                version: String::new(),
            }),
        );
        assert!(!nothing.stands(&client), "no version, twice: {none}");
    }
    listed_as(
        &client,
        60,
        json!([{"id": SAVED, "version": 7}, {"id": SAVED, "version": 8}]),
    );
    assert!(!stands(), "two slices that disagree");

    // Slices a day old.
    listed_as(&client, 24 * 3600 + 1, rows(json!(7)));
    assert!(!stands(), "slices older than a day");
    // The last run's slices, not brought up to date by this run's list.
    listed_as(&client, 60, rows(json!(7)));
    note_listed(&client, None);
    assert!(!stands(), "no list read yet");
    // Another account's, and another sign-in's.
    listed_as(&client, 60, rows(json!(7)));
    OLDER.lock().unwrap().as_mut().unwrap().mri = "8:orgid:someone-else".into();
    assert!(!stands(), "another account's list");
    listed_as(&client, 60, rows(json!(7)));
    OLDER.lock().unwrap().as_mut().unwrap().session = client.session() + 1;
    assert!(!stands(), "another sign-in's list");
    assert!(server.requests().is_empty());
    forget_older_in_run();
}

/// The other streams' rows weren't measured with a change: they are read
/// whatever their row says.
#[tokio::test]
async fn a_stream_not_measured_never_stands() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    for conv in ["48:threads", "48:mentions", "48:reminders"] {
        listed_as(&client, 60, json!([{"id": conv, "version": 7}]));
        let row = StreamRow {
            id: conv.into(),
            version: "7".into(),
        };
        assert!(!ReadOf::kept(conv, Some(row)).stands(&client), "{conv}");
    }
    forget_older_in_run();
}

/// The row is the one from before the read; a push that names the stream
/// while the read is on its way, or after it, makes it nobody's.
#[tokio::test]
async fn a_push_or_a_write_here_ends_what_a_read_stands_for() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT_SVC}/v1/users/ME/conversations/{SAVED}/messages");
    let answer = json!({"messages": [{"id": "1", "originalarrivaltime": "2026-11-01T00:00:00Z",
        "properties": {"activity": {"sourceThreadId": "19:a@thread.v2", "sourceMessageId": "100",
            "activitySubtype": "saved"}}}]});
    let (at, body) = (client.detached(), answer.clone());
    // (The list moves on while the read is on its way.)
    server.on("GET", &url, move |_| {
        listed_as(&at, 60, rows(json!(8)));
        Reply::json(200, body.clone())
    });
    listed_as(&client, 60, rows(json!(7)));
    let (items, of) = saved_read(&client).await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(of.row().unwrap().version, "7", "the row before the read");
    assert!(!of.stands(&client), "the list has a newer one");

    // Read again with the list as it is now: it stands.
    let (_, of) = saved_read(&client).await.unwrap();
    assert!(of.stands(&client));
    // A save here (its reply chain's metadata written): not until the next
    // read, which begins after it.
    crate::api::quick_views::streams_may_exist(&client);
    assert!(!of.stands(&client), "saved here since");
    let (_, of) = saved_read(&client).await.unwrap();
    assert!(of.stands(&client));
    // A push after the read.
    stream_changed(SAVED);
    assert!(!of.stands(&client), "a push since");
    assert_eq!(of.row(), None, "nor is its row kept for the next start");

    // A push during the read.
    server.on("GET", &url, move |_| {
        stream_changed(SAVED);
        Reply::json(200, answer.clone())
    });
    let (items, of) = saved_read(&client).await.unwrap();
    assert_eq!(items.len(), 1, "the count is the read's");
    assert_eq!(of.row(), None, "a push during the read");
    assert!(!of.stands(&client));
    forget_older_in_run();
}
