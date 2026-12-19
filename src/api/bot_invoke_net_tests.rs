// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Bot invokes against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};

const AGENTS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/agents/";

fn target() -> Target {
    Target {
        thread_id: "19:chat@thread.v2".into(),
        server_message_id: "1794621026819".into(),
        client_message_id: String::new(),
        bot_mri: "28:fd931076-bbfb-4a38-a85c-1f0fb5b61bee".into(),
        app_id: String::new(),
        message_type: String::new(),
    }
}

#[tokio::test]
async fn an_invoke_goes_to_the_bots_agent_endpoint() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let url = format!("{AGENTS}28%3Afd931076-bbfb-4a38-a85c-1f0fb5b61bee/invoke");
    server.json(
        "POST",
        &url,
        200,
        json!({"statusCode": 200, "type": "application/vnd.microsoft.activity.message", "value": "Thanks"}),
    );
    let value = json!({"choice": "1"});
    let reply = invoke(&client, &target(), None, None, value.clone(), false)
        .await
        .unwrap();
    assert_eq!(outcome(&reply), Outcome::Message("Thanks".into()));
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
    assert_eq!(sent[0].header("content-type"), Some("application/json"));
    assert_eq!(sent[0].header("x-ms-autorefreshrequestinthread"), None);
    let b = sent[0].json();
    assert_eq!(b["value"], value);
    assert_eq!(b["messageType"], "RichText/Media_Card");
    assert_eq!(b["imdisplayname"], "Test User");
    assert_eq!(b["conversation"]["id"], "19:chat@thread.v2");
    assert!(b["userAadToken"].as_str().is_some_and(|t| !t.is_empty()));
    // Teams leaves out what it doesn't have.
    for k in ["name", "text", "appId", "clientMessageId"] {
        assert!(b.get(k).is_none(), "{k}");
    }

    // An automatic refresh says which thread it's for; an empty reply is
    // nothing to show.
    server.on("POST", &url, |_| Reply::status(200));
    let mut t = target();
    t.app_id = "0e3bedea-4720-48b5-9e13-5a1ce1387d45".into();
    let action = json!({"verb": "refresh", "type": "Action.Execute"});
    let reply = invoke(
        &client,
        &t,
        Some("adaptiveCard/action"),
        None,
        execute_value(&action, &json!({}), true),
        true,
    )
    .await
    .unwrap();
    assert_eq!(reply, Value::Null);
    assert_eq!(outcome(&reply), Outcome::Sent);
    let sent = &server.requests_to(&url)[1];
    assert_eq!(
        sent.header("x-ms-autorefreshrequestinthread"),
        Some("19:chat@thread.v2")
    );
    let b = sent.json();
    assert_eq!(b["name"], "adaptiveCard/action");
    assert_eq!(b["appId"], "0e3bedea-4720-48b5-9e13-5a1ce1387d45");
    assert_eq!(b["value"]["trigger"], "automatic");
    assert_eq!(b["value"]["action"]["verb"], "refresh");
}

#[tokio::test]
async fn a_refused_invoke_is_an_error() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.on("POST", AGENTS, |_| Reply::status(502));
    let e = invoke(&client, &target(), None, None, json!({}), false)
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "The app didn't answer");
}

#[test]
fn values_and_replies_cover_teams_other_shapes() {
    // Data that isn't an object: kept under `data`; none: the inputs.
    assert_eq!(
        submit_value(&json!("text"), &json!({"x": 1})),
        json!({"data": "text", "x": 1})
    );
    assert_eq!(
        submit_value(&Value::Null, &json!({"x": 1})),
        json!({"x": 1})
    );
    // An Action.Execute without data, with an id: inputs over {}.
    assert_eq!(
        execute_value(&json!({"id": "a1", "verb": "v"}), &json!({"i": 2}), false),
        json!({"action": {"type": "Action.Execute", "verb": "v", "data": {"i": 2}, "id": "a1"}, "trigger": "manual"})
    );
    // A submit with no data takes the inputs; an empty one has {}.
    let mb = message_back(&json!({"type": "Action.Submit"}), &json!({"q": "a"})).unwrap();
    assert_eq!(mb.value, json!({"q": "a"}));
    let mb = message_back(&json!({"type": "Action.Submit", "data": 5}), &json!({})).unwrap();
    assert_eq!(mb.value, json!({}));
    // A hero messageBack's string value that isn't an object, or none.
    let mb = message_back(&json!({"type": "messageBack", "value": "[1]"}), &json!({})).unwrap();
    assert_eq!(mb.value, json!({}));
    assert_eq!(mb.text, None);
    let mb = message_back(&json!({"type": "messageBack", "value": 3}), &json!({})).unwrap();
    assert_eq!(mb.value, json!({}));
    // `msTeams` spelling, with no value of its own.
    let mb = message_back(
        &json!({"type": "Action.Submit", "data": {"k": 1, "msTeams": {"type": "MessageBack", "text": ""}}}),
        &json!({}),
    )
    .unwrap();
    assert_eq!(mb.value, json!({"k": 1}));
    assert_eq!(mb.text, None);
    assert!(message_back(&json!({"type": "imBack"}), &json!({})).is_none());

    // A card sent as a string; a card that isn't one; a precondition error
    // without a message; replies under `body`.
    let card = json!({"type": "AdaptiveCard"});
    assert_eq!(
        outcome(
            &json!({"type": "application/vnd.microsoft.card.adaptive", "value": card.to_string()})
        ),
        Outcome::Card(card.clone())
    );
    assert_eq!(
        outcome(&json!({"type": "application/vnd.microsoft.card.adaptive", "value": "nope"})),
        Outcome::Sent
    );
    let err = outcome(
        &json!({"body": {"type": "application/vnd.microsoft.error.preconditionFailed", "value": {}}}),
    );
    assert_eq!(
        err,
        Outcome::Error("Something went wrong. Please try again.".into())
    );
    assert_eq!(err.kind(), "error");
    assert_eq!(Outcome::Sent.kind(), "sent");
    assert_eq!(Outcome::Card(card).kind(), "card");
    assert_eq!(Outcome::Message(String::new()).kind(), "message");
}
