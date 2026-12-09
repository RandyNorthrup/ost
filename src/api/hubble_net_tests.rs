// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An AugLoop session against the test WebSocket server (test_support):
//! the messages Stream's panels send and how the answers are read.

use std::sync::{Arc, Mutex};

use super::*;
use crate::test_support::{MockServer, WsPeer};

fn search_for(query: &str, pivot: &str) -> Search {
    Search {
        query: query.into(),
        pivot: pivot.into(),
        category: None,
        page_size: 50,
        page_offset: 0,
    }
}

fn result_body(correlation: &str, id: &str, desc: &str) -> Value {
    json!({"correlationId": correlation, "data": {"Result": {"PartGroups": [{
        "ImageParts": [
            {"ImageCategory": "Image", "SourceUrl": format!("https://cdn.hubblecontent.osi.office.net/{id}.jpg"), "Width": 640, "Height": 480},
            {"ImageCategory": "MediumThumbnail", "SourceUrl": format!("https://cdn.hubblecontent.osi.office.net/{id}_m.jpg")}
        ],
        "TextParts": [{"TextCategory": "Id", "Text": id}, {"TextCategory": "Description", "Text": desc}]
    }]}}})
}

/// The search signals' correlation ids, in order, from the last sync.
fn correlations(sync: &Value) -> Vec<String> {
    sync["ops"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|op| op["items"][0]["body"]["correlationId"].as_str())
        .map(str::to_string)
        .collect()
}

#[tokio::test]
async fn a_session_runs_every_search_and_answers_the_service() {
    let server = MockServer::start();
    let seen: Arc<Mutex<Vec<Value>>> = Arc::default();
    let pong: Arc<Mutex<Option<String>>> = Arc::default();
    let url: Arc<Mutex<(String, Option<String>)>> = Arc::default();
    {
        let (seen, pong, url) = (seen.clone(), pong.clone(), url.clone());
        server.websocket(move |mut peer: WsPeer| {
            *url.lock().unwrap() = (peer.url.clone(), peer.header("origin").map(str::to_string));
            let init = peer.recv_json().unwrap();
            seen.lock().unwrap().push(init);
            // Something else first, then the session.
            peer.send_json(&json!({"H_": {"T_": "AugLoop_Session_Protocol_Notice"}}));
            peer.send_text("not json");
            peer.send_json(&json!({"sessionKey": "k1"}));
            for _ in 0..3 {
                let m = peer.recv_json().unwrap();
                seen.lock().unwrap().push(m);
            }
            let sync = seen.lock().unwrap()[3].clone();
            let ids = correlations(&sync);
            // The keep-alive is echoed.
            peer.send_text("~");
            *pong.lock().unwrap() = peer.recv_text();
            // A server message (acknowledged) with the second search's
            // answer, a stranger's and one still without a result.
            peer.send_json(&json!({"messageId": "s7", "ops": [{"items": [
                {"body": result_body(&ids[1], "b", "Waves")},
                {"body": {"correlationId": "someone-else", "data": {"Result": {}}}},
                {"body": {"correlationId": ids[0]}},
                {"body": {}}
            ]}]}));
            let ack = peer.recv_json().unwrap();
            seen.lock().unwrap().push(ack);
            peer.send_json(&json!({"messageId": "c9", "ops": [{"items": [
                {"body": result_body(&ids[0], "a", "Stones")}
            ]}]}));
            // The client closes the session when it has everything.
            while peer.recv_text().is_some() {}
        });
    }
    let got = search(
        &[
            search_for("beach", STOCK_IMAGES),
            Search {
                category: Some("Animals".into()),
                ..search_for("", EMOJI)
            },
        ],
        "en-us",
    )
    .await
    .unwrap();

    assert_eq!(got.len(), 2);
    assert_eq!(
        (
            got[0][0].id.as_str(),
            got[0][0].name.as_str(),
            got[0][0].width
        ),
        ("a", "Stones", 640)
    );
    assert_eq!(
        got[0][0].thumb,
        "https://cdn.hubblecontent.osi.office.net/a_m.jpg"
    );
    assert_eq!(got[1][0].name, "Waves");

    let (asked, origin) = url.lock().unwrap().clone();
    assert_eq!(asked, "wss://augloop.svc.cloud.microsoft/");
    assert_eq!(origin.as_deref(), Some("https://teams.microsoft.com"));
    assert_eq!(pong.lock().unwrap().as_deref(), Some("~"));
    let seen = seen.lock().unwrap();
    assert_eq!(
        seen[0]["H_"]["T_"],
        "AugLoop_Session_Protocol_SessionInitMessage"
    );
    assert_eq!(seen[0]["clientMetadata"]["appName"], "Testing");
    assert_eq!(seen[0]["clientMetadata"]["uiLanguage"], "en-us");
    assert_eq!(
        seen[1]["annotationType"],
        "AugLoop_Hubble_ProviderContentAnnotation"
    );
    assert_eq!(seen[2]["groupId"], "Seed");
    assert_eq!(seen[2]["ops"][0]["items"][0]["id"], "doc");
    // One signal per search, under the seeded document.
    let ops = seen[3]["ops"].as_array().unwrap();
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0]["parentPath"], json!(["session", "doc"]));
    assert_eq!(ops[0]["items"][0]["body"]["query"], "beach");
    assert_eq!(ops[1]["items"][0]["contextId"], "C4");
    assert_eq!(
        ops[1]["items"][0]["body"]["contentProviders"][0]["queryParams"][1]["value"],
        "pivotNames/any(p: p eq 'Animals')"
    );
    // Messages count up in one group; the server's is acknowledged.
    let cv: Vec<&str> = seen[..4].iter().filter_map(|m| m["cv"].as_str()).collect();
    assert_eq!(cv.len(), 4);
    assert!(cv[0].ends_with(".1") && cv[3].ends_with(".4"));
    assert_eq!(cv[0][..22], cv[3][..22]);
    assert_eq!(seen[4]["messageId"], "s7");
    assert_eq!(seen[4]["H_"]["T_"], "AugLoop_Session_Protocol_Response");
}

#[tokio::test]
async fn a_refused_or_closed_session_is_an_error() {
    let server = MockServer::start();
    server.websocket(|mut peer: WsPeer| {
        let _ = peer.recv_text();
        peer.send_json(&json!({"H_": {"T_": "AugLoop_Session_Protocol_ErrorMessage"}}));
        while peer.recv_text().is_some() {}
    });
    let err = search(&[search_for("x", STOCK_VIDEOS)], "en-us")
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "AugLoop refused the session");
    drop(server);

    let server = MockServer::start();
    server.websocket(|mut peer: WsPeer| {
        let _ = peer.recv_text();
        peer.close();
    });
    let err = search(&[search_for("x", STOCK_VIDEOS)], "en-us")
        .await
        .unwrap_err();
    assert!(
        err.to_string() == "AugLoop closed" || err.to_string().contains("closed"),
        "{err:#}"
    );
}

#[tokio::test]
async fn a_search_the_session_drops_comes_back_empty() {
    let server = MockServer::start();
    server.websocket(|mut peer: WsPeer| {
        let _ = peer.recv_text();
        peer.send_json(&json!({"sessionKey": "k"}));
        for _ in 0..3 {
            let _ = peer.recv_text();
        }
        // The session ends before any answer.
        peer.close();
    });
    let got = search(&[search_for("x", STOCK_IMAGES)], "de-de")
        .await
        .unwrap();
    assert_eq!(got, vec![Vec::<Item>::new()]);
}

#[test]
fn part_groups_without_their_main_part_are_skipped() {
    let data = json!({"Result": {"PartGroups": [
        {"ImageParts": [{"ImageCategory": "LargeThumbnail", "SourceUrl": "https://t"}], "TextParts": [{"TextCategory": "Id", "Text": "no-main"}]},
        {"ImageParts": [{"ImageCategory": "Image"}], "TextParts": [{"TextCategory": "Id", "Text": "no-url"}]},
        {"ImageParts": [{"ImageCategory": "Image", "SourceUrl": "https://i"}]}
    ]}});
    let items = parse_items(&data);
    assert_eq!(items.len(), 1);
    assert_eq!(
        (
            items[0].id.as_str(),
            items[0].thumb.as_str(),
            items[0].width
        ),
        ("", "", 0)
    );
    assert!(parse_items(&json!({})).is_empty());
    // A sticker category with a quote is escaped; none means Smilies.
    let b = signal_body(
        &Search {
            category: Some("Kid's".into()),
            ..search_for("", EMOJI)
        },
        "c",
    );
    assert_eq!(
        b["contentProviders"][0]["queryParams"][1]["value"],
        "pivotNames/any(p: p eq 'Kid''s')"
    );
    let b = signal_body(&search_for("", EMOJI), "c");
    assert_eq!(
        b["contentProviders"][0]["queryParams"][1]["value"],
        "pivotNames/any(p: p eq 'Smilies')"
    );
}
