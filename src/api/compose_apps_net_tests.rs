// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Compose apps' requests, against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};

const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";

fn def(id: &str, name: &str, bot: &str, context: Value) -> Value {
    json!({
        "id": id, "shortName": name, "largeImageUrl": format!("https://cdn.example.test/{id}.png"),
        "color": "#123456",
        "inputExtensions": [{"botId": bot, "commands": [
            {"id": "search", "type": "query", "title": "Search", "context": context},
        ]}],
    })
}

#[tokio::test]
async fn installed_lists_yours_and_the_chats_apps_with_compose_commands() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {"personal": [
            {"id": "Compose-Zeta", "state": "Installed"},
            {"id": "compose-cmdbox", "state": "InstalledAndPermanent"},
            {"id": "compose-gone", "state": "NotInstalled"},
        ]}}}),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/chats/19%3Acompose-installed%40thread.v2/apps/chatentitlements"),
        200,
        json!({"value": [
            {"id": "compose-beta", "state": "Installed"},
            {"id": "compose-zeta", "state": "Installed"},
        ]}),
    );
    server.on(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        |req| {
            // Lowercase ids, sorted, each once.
            assert_eq!(
                req.json(),
                json!(["compose-beta", "compose-cmdbox", "compose-zeta"])
            );
            Reply::json(
                200,
                json!({"value": [
                    def("compose-zeta", "Zeta", "bot-z", json!(["compose"])),
                    def("compose-cmdbox", "Alpha", "bot-a", json!(["commandBox"])),
                    def("compose-beta", "Beta", "bot-b", json!(null)),
                ]}),
            )
        },
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/usage"),
        200,
        json!({"value": {"appsMru": [{"appId": "COMPOSE-ZETA"}]}}),
    );

    let apps = installed(&client, "19:compose-installed@thread.v2")
        .await
        .unwrap();
    let ids: Vec<&str> = apps.iter().map(|a| a["id"].as_str().unwrap()).collect();
    // Zeta was used last; Alpha has no compose command.
    assert_eq!(ids, ["compose-zeta", "compose-beta"]);
    assert_eq!(apps[0]["name"], "Zeta");
    assert_eq!(apps[0]["botId"], "bot-z");
    assert_eq!(apps[0]["icon"], "https://cdn.example.test/compose-zeta.png");
    assert_eq!(apps[0]["commands"][0]["type"], "query");
    let ents = server.requests_to(&format!("{MT}/beta/users/apps/aggregatedEntitlements"));
    assert_eq!(ents[0].query("appbarview").as_deref(), Some("userpinned"));
    assert_eq!(ents[0].json(), json!([]));
}

#[tokio::test]
async fn a_one_on_one_chat_asks_only_for_your_apps() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {}}}),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/usage"),
        200,
        json!({}),
    );
    let apps = installed(&client, "19:a_b@unq.gbl.spaces.other")
        .await
        .unwrap();
    assert!(apps.is_empty());
    assert!(server.requests_to(&format!("{MT}/beta/chats/")).is_empty());
    assert!(
        server
            .requests_to(&format!("{MT}/beta/users/apps/batchedDefinitions"))
            .is_empty()
    );
}

#[tokio::test]
async fn installed_fails_when_your_apps_cant_be_read() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        503,
        json!({}),
    );
    assert!(installed(&client, "19:x@thread.v2").await.is_err());
}

#[tokio::test]
async fn using_an_app_puts_it_first_where_teams_keeps_usage() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let usage = format!("{MT}/beta/users/apps/usage");
    server.json(
        "GET",
        &usage,
        200,
        json!({"value": {"appsMru": [{"appId": "a"}, {"appId": "B", "lastUsedTimeStamp": "old"}],
                         "apps": ["a", "b"], "appActions": [{"actionId": "unread"}]}}),
    );
    server.on("POST", &usage, |_| Reply::status(204));
    record_usage(&client, "b").await.unwrap();
    let sent = server.requests_to(&usage);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].method, "POST");
    assert!(
        sent[1]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
    let body = sent[1].json();
    assert_eq!(body["appsMru"][0]["appId"], "b");
    assert_eq!(body["appsMru"][1]["appId"], "a");
    assert_eq!(body["appsMru"].as_array().unwrap().len(), 2);
    assert_eq!(body["apps"], json!(["b", "a"]));
    assert_eq!(body["appActions"], json!([{"actionId": "unread"}]));
    assert_eq!(body["appCommands"], json!([]));
}

#[tokio::test]
async fn usage_starts_fresh_when_the_service_has_none() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let usage = format!("{MT}/beta/users/apps/usage");
    server.json("GET", &usage, 200, json!({"value": null}));
    server.on("POST", &usage, |_| Reply::status(200));
    record_usage(&client, "x").await.unwrap();
    record_action_usage(&client, "share-to-outlook")
        .await
        .unwrap();
    let posts: Vec<Value> = server
        .requests_to(&usage)
        .iter()
        .filter(|r| r.method == "POST")
        .map(|r| r.json())
        .collect();
    assert_eq!(posts[0]["apps"], json!(["x"]));
    assert_eq!(
        posts[1],
        json!({"appActions": [{"actionId": "share-to-outlook"}]})
    );
}

#[tokio::test]
async fn usage_writes_fail_with_the_service() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let usage = format!("{MT}/beta/users/apps/usage");
    server.json("GET", &usage, 500, json!({}));
    assert!(record_usage(&client, "x").await.is_err());
    assert!(record_action_usage(&client, "unread").await.is_err());
    assert!(action_usage(&client).await.is_err());
    // Read fine, write refused.
    server.json("GET", &usage, 200, json!({"value": {}}));
    server.on("POST", &usage, |_| Reply::status(409));
    assert!(record_usage(&client, "x").await.is_err());
    assert!(record_action_usage(&client, "unread").await.is_err());
}

#[tokio::test]
async fn action_usage_reads_app_and_teams_actions() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let usage = format!("{MT}/beta/users/apps/usage");
    server.json(
        "GET",
        &usage,
        200,
        json!({"value": {"appActions": [
            {"appId": "app-1", "actionId": "create"}, {"actionId": "unread"}, {"appId": ""}]}}),
    );
    server.on("POST", &usage, |_| Reply::status(204));
    assert_eq!(
        action_usage(&client).await.unwrap(),
        ["app-1/create", "unread"]
    );
    record_action_usage(&client, "unread").await.unwrap();
    let post = server
        .requests_to(&usage)
        .into_iter()
        .find(|r| r.method == "POST")
        .unwrap();
    // Teams' own action moves to the front, once; the app's stays.
    assert_eq!(
        post.json()["appActions"],
        json!([{"actionId": "unread"}, {"appId": "app-1", "actionId": "create"}, {"appId": ""}])
    );
}

#[tokio::test]
async fn invokes_the_apps_bot_through_the_chat_service() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{CHAT}/v1/agents/28:bot-1234/invoke");
    server.json(
        "POST",
        &url,
        200,
        json!({"composeExtension": {"type": "result", "attachments": []}}),
    );
    let got = invoke(
        &client,
        "bot-1234",
        "app-1",
        "query",
        "search",
        &json!({"text": "kittens", "parameter": "q", "skip": 25}),
        "19:c@thread.v2",
    )
    .await
    .unwrap();
    assert_eq!(got["composeExtension"]["type"], "result");
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
    assert_eq!(sent[0].header("content-type"), Some("application/json"));
    let body = sent[0].json();
    assert_eq!(body["name"], "composeExtension/query");
    assert_eq!(body["appId"], "app-1");
    assert_eq!(body["imdisplayname"], "Test User");
    assert_eq!(body["conversation"], json!({"id": "19:c@thread.v2"}));
    assert!(body["userAadToken"].as_str().is_some_and(|t| !t.is_empty()));
    assert_eq!(
        body["value"],
        json!({"commandId": "search", "parameters": [{"name": "q", "value": "kittens"}],
               "queryOptions": {"count": 25, "skip": 25}})
    );
}

#[tokio::test]
async fn an_apps_odd_answer_is_null_and_a_refusal_an_error() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let url = format!("{CHAT}/v1/agents/28:bot-1/invoke");
    server.on("POST", &url, |_| Reply::text(200, "not json"));
    let got = invoke(
        &client,
        "bot-1",
        "app",
        "fetchCommands",
        "",
        &json!({}),
        "19:c@thread.v2",
    )
    .await
    .unwrap();
    assert!(got.is_null());
    assert_eq!(
        server.requests_to(&url)[0].json()["value"],
        json!({"commandContext": "Compose"})
    );
    server.json("POST", &url, 502, json!({"errorCode": "BotError"}));
    let err = invoke(
        &client,
        "bot-1",
        "app",
        "fetchTask",
        "c",
        &json!({}),
        "19:c@thread.v2",
    )
    .await
    .unwrap_err();
    assert!(
        format!("{err:#}").contains("Unable to reach app"),
        "{err:#}"
    );
}

#[tokio::test]
async fn bad_bots_and_kinds_are_refused_before_sending() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    for bot in ["", "28:bot", "bot/../x", "bot?x"] {
        assert!(
            invoke(
                &client,
                bot,
                "app",
                "query",
                "c",
                &json!({}),
                "19:c@thread.v2"
            )
            .await
            .is_err(),
            "{bot}"
        );
    }
    assert!(
        invoke(
            &client,
            "bot",
            "app",
            "delete",
            "c",
            &json!({}),
            "19:c@thread.v2"
        )
        .await
        .is_err()
    );
    assert!(server.requests_to(CHAT).is_empty());
}

#[test]
fn values_as_teams_sends_them() {
    assert_eq!(
        value_for("fetchTask", "poll", &json!({})),
        json!({"commandId": "poll", "commandContext": "compose", "context": {"theme": "default"}})
    );
    assert_eq!(
        value_for("submitAction", "poll", &json!({"data": {"q": 1}})),
        json!({"commandId": "poll", "commandContext": "compose", "context": {"theme": "default"}, "data": {"q": 1}})
    );
    assert_eq!(
        value_for("submitAction", "poll", &json!({}))["data"],
        Value::Null
    );
    assert_eq!(
        value_for("query", "find", &json!({}))["parameters"],
        json!([{"name": "initialRun", "value": "true"}])
    );
    assert_eq!(
        value_for("query", "find", &json!({"text": "x"}))["parameters"],
        json!([{"name": "query", "value": "x"}])
    );
}

#[test]
fn the_command_box_runs_an_app_when_every_extension_has_a_command_for_it() {
    let app = |exts: Value| json!({"id": "a", "name": "A", "inputExtensions": exts});
    let cmd = |ctx: Value, kind: &str, params: Value| json!({"id": "c", "type": kind, "context": ctx, "parameters": params});
    let text = json!([{"name": "q"}]);
    // No context means compose and the command box.
    assert!(for_command_box(&app(
        json!([{"commands": [cmd(json!(null), "query", text.clone())]}])
    )));
    assert!(for_command_box(&app(
        json!([{"commands": [cmd(json!(["Commandbox"]), "Query", json!([{"name": "q", "inputType": "Text"}]))]}])
    )));
    assert!(!for_command_box(&app(
        json!([{"commands": [cmd(json!(["compose"]), "query", text.clone())]}])
    )));
    // A search asking for more than one text, or for a date, can't run there…
    assert!(!for_command_box(&app(
        json!([{"commands": [cmd(json!(["commandBox"]), "query", json!([{"name": "a"}, {"name": "b"}]))]}])
    )));
    assert!(!for_command_box(&app(
        json!([{"commands": [cmd(json!(["commandBox"]), "query", json!([{"name": "d", "inputType": "date"}]))]}])
    )));
    // … an action can, whatever it asks.
    assert!(for_command_box(&app(
        json!([{"commands": [cmd(json!(["commandBox"]), "action", json!([{"name": "a"}, {"name": "b"}]))]}])
    )));
    // Every extension needs one.
    assert!(!for_command_box(&app(json!([
        {"commands": [cmd(json!(["commandBox"]), "query", text.clone())]},
        {"commands": [cmd(json!(["compose"]), "query", text.clone())]},
    ]))));
    assert!(!for_command_box(&app(json!([{"commands": []}]))));
    assert!(!for_command_box(&json!({"id": "a"})));
}

#[tokio::test]
async fn slash_apps_are_yours_then_the_featured_ones_in_teams_order() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {"personal": [
            {"id": "News", "state": "Featured"},
            {"id": "praise", "state": "Installed"},
            {"id": "weather", "state": "Featured"},
            {"id": "powerbi", "state": "InstalledAndPermanent"},
            {"id": "gone", "state": "NotInstalled"},
            {"id": "asked", "state": "PreConsented"},
            {"id": "composeonly", "state": "Installed"},
        ]}}}),
    );
    server.on(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        |req| {
            // Only yours and the featured ones are looked up.
            assert_eq!(
                req.json(),
                json!(["news", "praise", "weather", "powerbi", "composeonly"])
            );
            let with = |id: &str, name: &str, short: &str, ctx: Value| {
                let mut d = def(id, name, "bot", ctx);
                d["shortDescription"] = json!(short);
                d
            };
            Reply::json(
                200,
                json!({"value": [
                    with("news", "News", "Find and share news articles", json!(null)),
                    with("praise", "Praise", "Send praise", json!(["compose", "commandBox"])),
                    with("weather", "Weather", "Share the forecast", json!(["commandBox"])),
                    with("powerbi", "Power BI", "Share reports", json!(["commandBox"])),
                    with("composeonly", "Compose only", "", json!(["compose"])),
                ]}),
            )
        },
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/usage"),
        200,
        json!({"value": {"appsMru": [{"appId": "weather"}, {"appId": "PowerBI"}]}}),
    );

    let apps = slash_apps(&client).await.unwrap();
    let ids: Vec<&str> = apps.iter().map(|a| a["id"].as_str().unwrap()).collect();
    // Yours by last use (the rest in the entitlements' order), then the
    // featured ones the same way.
    assert_eq!(ids, ["powerbi", "praise", "weather", "news"]);
    let featured: Vec<bool> = apps
        .iter()
        .map(|a| a["featured"].as_bool().unwrap())
        .collect();
    assert_eq!(featured, [false, false, true, true]);
    assert_eq!(apps[3]["name"], "News");
    assert_eq!(apps[3]["short"], "Find and share news articles");
    assert_eq!(apps[3]["icon"], "https://cdn.example.test/news.png");
}

#[test]
fn entries_need_a_bot_and_compose_commands() {
    assert!(compose_entry(&json!({"id": "a"})).is_none());
    assert!(compose_entry(&def("a", "A", "", json!(["compose"]))).is_none());
    // Only a command for the command box puts an app in the slash list.
    assert_eq!(
        compose_entry(&def("a", "A", "b", json!(["compose"]))).unwrap()["commandBox"],
        false
    );
    assert_eq!(
        compose_entry(&def("a", "A", "b", json!(["compose", "commandBox"]))).unwrap()["commandBox"],
        true
    );
    assert!(compose_entry(&def("a", "A", "b", json!(["commandBox", "message"]))).is_none());
    let e = compose_entry(&json!({"id": "m", "name": "Named", "smallImageUrl": "file:///i.png",
        "messageExtensions": [{"botId": "b", "commands": [{"id": "c", "type": "action", "fetchTask": true}]}]}))
    .unwrap();
    assert_eq!(e["name"], "Named");
    assert_eq!(e["icon"], "");
    assert_eq!(e["color"], "");
    assert_eq!(e["commands"][0]["fetchTask"], true);
    assert_eq!(e["commands"][0]["parameters"], json!([]));
}

#[test]
fn usage_lists_keep_teams_sizes() {
    let mut u = json!("not an object");
    bump_usage(&mut u, "a", "t");
    assert_eq!(
        u["appsMru"],
        json!([{"appId": "a", "lastUsedTimeStamp": "t"}])
    );
    let many: Vec<Value> = (0..400).map(|i| json!(format!("app-{i}"))).collect();
    let mut u = json!({"apps": many, "appScenes": (0..100).collect::<Vec<_>>()});
    bump_usage(&mut u, "new", "t");
    assert_eq!(u["apps"].as_array().unwrap().len(), 300);
    assert_eq!(u["apps"][0], "new");
    assert_eq!(u["appScenes"].as_array().unwrap().len(), 75);
    let mut a = json!([]);
    bump_action(&mut a, "x");
    assert_eq!(a, json!({"appActions": [{"actionId": "x"}]}));
}

#[tokio::test]
async fn suggested_offers_store_apps_with_compose_commands_you_dont_have() {
    let server = MockServer::start();
    let mut cfg = crate::test_support::signed_in_config();
    let mut gtms = cfg.get_region_gtms().unwrap();
    gtms["appsSuggestionService"] = json!("https://suggestions.teams.microsoft.com/api");
    cfg.set_region_gtms(gtms);
    let client = server.sign_in_with(cfg);
    server.mint_tokens();
    let named = |id: &str, name: &str| {
        let mut d = def(id, name, &format!("bot-{id}"), json!(["compose"]));
        d["name"] = json!(name);
        d
    };
    let have = named("sug-have", "Have");
    let mut bravo = named("sug-b", "Bravo");
    bravo["privacyUrl"] = json!("https://bravo.example.test/privacy");
    bravo["termsOfUseUrl"] = json!("javascript:void(0)");
    let alpha = named("sug-a", "alpha");
    let plain = json!({"id": "sug-none", "name": "No compose"});
    // The catalog comes in two pages.
    server.on(
        "GET",
        &format!("{MT}/beta/users/apps/definitionsv2"),
        move |req| match req.header("x-ms-continuation") {
            None => Reply::json(
                200,
                json!({"value": {"appDefinitions": [have.clone(), bravo.clone()], "continuationToken": "page-2"}}),
            ),
            Some(_) => Reply::json(
                200,
                json!({"value": {"appDefinitions": [alpha.clone(), plain.clone()]}}),
            ),
        },
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {"personal": [{"id": "sug-have", "state": "Installed"}]}}}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/store"),
        200,
        json!({"appCategoriesDictionary": {"all": {"apps": [
            {"id": "SUG-B", "rating": {"average": 4.5, "count": 3}}]}}}),
    );
    server.json(
        "GET",
        "https://suggestions.teams.microsoft.com/api/v2/apps/ratings",
        200,
        json!([{"id": "SUG-A", "count": 1200, "average": 4.0}]),
    );

    let apps = suggested(&client, "8:orgid:someone").await.unwrap();
    let ids: Vec<&str> = apps.iter().map(|a| a["id"].as_str().unwrap()).collect();
    // By name as JavaScript compares (capitals first); installed and
    // compose-less apps left out.
    assert_eq!(ids, ["sug-b", "sug-a"]);
    assert_eq!(apps[0]["count"], 3);
    assert_eq!(apps[0]["averageText"], "4.5");
    assert_eq!(apps[0]["privacy"], "https://bravo.example.test/privacy");
    assert_eq!(apps[0]["terms"], "");
    // An app the ranked list doesn't name gets its rating from the list
    // of every rating.
    assert_eq!(apps[1]["count"], 1200);
    assert_eq!(apps[1]["averageText"], "4.0");
    assert_eq!(apps[1]["countText"], "1.2K");
    let pages = server.requests_to(&format!("{MT}/beta/users/apps/definitionsv2"));
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[1].header("x-ms-continuation"), Some("page-2"));
    let store = server.requests_to(&format!("{MT}/beta/users/apps/store"));
    assert_eq!(store[0].json()["appCategories"], json!(["all"]));
}
