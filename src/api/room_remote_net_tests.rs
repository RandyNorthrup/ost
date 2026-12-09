// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The room remote's session requests through the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

#[tokio::test]
async fn session_requests_carry_the_skype_token_and_chain() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("POST", SESSIONS_URL, |req| {
        assert_eq!(req.json()["sessionInvitation"]["sessionType"], SESSION_TYPE);
        Reply::json(
            201,
            json!({ "links": { "outgoingSession": "https://api.cc.skype.com/cc/v1/outgoingSession/abc/x" } }),
        )
    });
    let debug = Debug {
        chain_id: "chain-1".into(),
        cause_id: teams_id(),
    };
    let links = SessionLinks::on(
        "https://pub-ent-usea-01-t.trouter.teams.microsoft.com:443/v4/f/abc/",
        "s1",
    );
    let body = invitation_body(
        "8:orgid:me",
        "Me",
        "ep-me",
        "8:orgid:room",
        &links,
        "19:meeting@thread.v2",
        &debug,
    );
    let (status, text) = post(client.http(), "skype-tok", SESSIONS_URL, &body, "chain-1")
        .await
        .unwrap();
    assert_eq!(status, 201);
    let link = outgoing_link_in(&text).unwrap();
    assert_eq!(session_id_of(&link).as_deref(), Some("abc"));

    let sent = &server.requests_to(SESSIONS_URL)[0];
    assert_eq!(sent.header("x-skypetoken"), Some("skype-tok"));
    assert_eq!(sent.header("x-microsoft-skype-chain-id"), Some("chain-1"));
    assert_eq!(sent.header("content-type"), Some("application/json"));
    assert!(sent.header("ms-cv").is_some_and(|c| c.ends_with(".1")));
    let b = sent.json();
    assert_eq!(b["sessionInvitation"]["from"]["endpointId"], "ep-me");
    assert_eq!(b["sessionInvitation"]["to"]["id"], "8:orgid:room");
    assert_eq!(
        b["sessionInvitation"]["links"]["receive"],
        "https://pub-ent-usea-01-t.trouter.teams.microsoft.com:443/v4/f/abc/bettertogether/session/s1/receive"
    );
    assert_eq!(b["command"], SESSION_START);
    assert_eq!(b["commandSequenceNumber"], 1);
    assert_eq!(
        b["commandDetails"]["meetingInfo"]["threadId"],
        "19:meeting@thread.v2"
    );
    assert_eq!(b["debugContent"]["chainId"], "chain-1");
    assert!(debug.cause_id.starts_with('t'));
}

#[tokio::test]
async fn other_methods_and_refusals_come_back_as_they_are() {
    let server = MockServer::start();
    let client = server.sign_in();
    let end = "https://api.cc.skype.com/cc/v1/sessions/s9/end";
    server.on("DELETE", end, |_| Reply::text(404, "gone"));
    let debug = Debug::default();
    let (status, text) = send(
        client.http(),
        reqwest::Method::DELETE,
        "tok",
        end,
        &end_body("ep", 4, &debug),
        "c",
    )
    .await
    .unwrap();
    assert_eq!((status, text.as_str()), (404, "gone"));
    let b = server.requests_to(end)[0].json();
    assert_eq!(b["sessionEnd"]["reason"], "noError");
    assert_eq!(b["commandSequenceNumber"], 4);
}

#[tokio::test]
async fn a_link_outside_teams_is_never_sent_the_token() {
    let server = MockServer::start();
    let client = server.sign_in();
    for url in [
        "https://evil.example/cc/v1/sessions".to_string(),
        plain_http("https://api.cc.skype.com/x"),
    ] {
        let err = post(client.http(), "tok", &url, &json!({}), "c")
            .await
            .unwrap_err();
        assert!(
            err.to_string().contains("not a Teams service link"),
            "{err}"
        );
    }
    assert!(server.requests().is_empty());
}

#[test]
fn messages_acceptances_and_capabilities_as_teams_sends_them() {
    let m = session_message("ep-1", command::MUTE, &json!({ "x": 1 }), 7, "chain");
    assert_eq!(m["registrationId"], "ep-1");
    assert_eq!(m["command"], "mute");
    assert_eq!(m["commandSequenceNumber"], 7);
    assert_eq!(m["commandDetails"]["x"], 1);
    assert_eq!(m["debugContent"]["chainId"], "chain");
    assert!(uuid::Uuid::parse_str(m["debugContent"]["causeId"].as_str().unwrap()).is_ok());

    let debug = Debug {
        chain_id: "c".into(),
        cause_id: "k".into(),
    };
    let a = acceptance_body("https://r", "https://e", "room-ep", &debug);
    assert_eq!(a["sessionAcceptance"]["links"]["receive"], "https://r");
    assert_eq!(a["sessionAcceptance"]["links"]["end"], "https://e");
    assert_eq!(a["debugContent"]["causeId"], "k");
    assert_eq!(a["registrationId"], "room-ep");

    let links = SessionLinks::on("https://t/x/", "S");
    assert_eq!(
        links.acceptance,
        "https://t/x/bettertogether/session/S/acceptance"
    );
    assert_eq!(
        links.rejection,
        "https://t/x/bettertogether/session/S/rejection"
    );
    assert_eq!(links.end, "https://t/x/bettertogether/session/S/end");

    assert_eq!(acknowledgement("u", "b"), (200, "{}".to_string()));

    let none = Capabilities::default();
    assert_eq!(none.media(), [control::VOLUME]);
    let all = Capabilities {
        mute: true,
        camera: true,
        captions: true,
        layouts: vec![layout::GALLERY.into()],
    };
    assert_eq!(
        all.media(),
        [
            control::MUTE,
            control::CAMERA,
            control::CAPTIONS,
            control::VOLUME
        ]
    );
    assert_eq!(Capabilities::from_json(&all.to_json()), all);
    let u = all.update_from(&none).unwrap();
    assert_eq!(u[control::MUTE], "enable");
    assert_eq!(u[control::CAPTIONS], "enable");
    let back = none.update_from(&all).unwrap();
    assert_eq!(back[control::CAMERA], "disable");
    let mut copy = all.clone();
    copy.apply(&back);
    assert_eq!(copy, none);
    assert!(all.update_from(&all).is_none());

    // The room's state reads "true" text as Teams Rooms sends it.
    let s = RoomState::from_json(
        &json!({ "toggleMute": "true", "toggleCamera": true, "toggleCaptions": "no", "stageLayout": layout::FRONT_ROW }),
    );
    assert!(s.muted && s.camera && !s.captions);
    assert_eq!(s.layout, "showFrontRow");
    assert_eq!(RoomState::from_json(&s.to_json()), s);

    assert!(!is_session_message("not json"));
    assert!(is_session_message(
        &json!({ "commandDetails": "{\"sessionId\":\"s\"}" }).to_string()
    ));
    assert!(!is_session_message(
        &json!({ "command": "pair" }).to_string()
    ));
    assert_eq!(session_id_of("https://x/outgoingSession/"), None);
    assert_eq!(session_id_of("https://x/other/abc"), None);
    assert_eq!(acceptance_of(&json!({ "registrationId": "" })), None);
    assert_eq!(
        active_links(&json!({ "sessionAcceptanceResponse": { "links": { "session": "s" } } })),
        None
    );
    assert_eq!(outgoing_link_in("nope"), None);
    assert_eq!(
        outgoing_link_in(&json!({ "a": { "links": { "session": "https://s" } } }).to_string())
            .as_deref(),
        Some("https://s")
    );
    assert_eq!(outgoing_link_in("[1, \"x\"]"), None);
}

#[test]
fn pushed_details_may_come_as_objects_or_not_at_all() {
    let push = json!({
        "sessionNotification": { "from": { "id": "8:orgid:ctl" }, "to": { "id": "8:orgid:room" }, "links": { "accept": "https://a", "reject": "https://r" } },
        "registrationId": "ctl-ep", "command": SESSION_START,
        "commandDetails": { "meetingInfo": { "threadId": "19:m@thread.v2" } },
    });
    let s = incoming_session(&push.to_string()).unwrap();
    assert_eq!(s.thread_id, "19:m@thread.v2");
    assert_eq!(s.accept, "https://a");
    assert_eq!(s.controller_endpoint, "ctl-ep");
    let mut bare = push.clone();
    bare.as_object_mut().unwrap().remove("commandDetails");
    let s = incoming_session(&bare.to_string()).unwrap();
    assert_eq!(s.thread_id, "");
    assert_eq!(s.chain_id, "");
    assert!(incoming_session(&json!({ "other": 1 }).to_string()).is_none());

    assert!(is_session_message(
        &json!({ "transportDetails": { "endpointType": "RemoteControl" } }).to_string()
    ));
    assert!(is_session_message(
        &json!({ "commandDetails": { "controllerEndpointInfo": {} } }).to_string()
    ));

    let mut caps = Capabilities::default();
    caps.apply(&json!({ "stageLayoutControls": [layout::GALLERY, 3, layout::CONTENT] }));
    assert_eq!(caps.layouts, [layout::GALLERY, layout::CONTENT]);
    assert!(!caps.mute);
}

/// `https_url` as plain http: an address the code must refuse (made at
/// run time, as no request may name a plain-http address).
fn plain_http(https_url: &str) -> String {
    let mut u = url::Url::parse(https_url).unwrap();
    u.set_scheme("http").unwrap();
    u.to_string()
}
