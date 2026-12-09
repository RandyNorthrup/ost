// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Channel Agent's requests, against the local test server.

use super::*;
use crate::test_support::{self, MockServer, Reply};

const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const TCA: &str = "https://teams.cloud.microsoft/api/tca/api/v1/agents";
const APP: &str = "5ebb964d-4dd7-4ea6-acd5-a5f310390c5b";
const TEAM: &str = "19:team-agent@thread.tacv2";

fn offers_the_agent(server: &MockServer) {
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/templatedApps"),
        200,
        json!({"value": [{"id": "other"}, {"id": APP.to_uppercase()}]}),
    );
}

#[tokio::test]
async fn adds_the_agent_to_a_new_teams_first_channel() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    offers_the_agent(&server);
    server.json("POST", TCA, 201, json!({"agentId": "agent-1"}));

    let made = add_to_new_team(&client, "Planning", TEAM, "group-1", "Weekly status")
        .await
        .unwrap();
    assert!(made);

    let templated = server.requests_to(&format!("{MT}/beta/users/apps/templatedApps"));
    assert_eq!(templated.len(), 1);
    assert!(
        templated[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
    let sent = server.requests_to(TCA);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].query("agentType").as_deref(), Some("0"));
    assert_eq!(
        sent[0].header("content-type"),
        Some("application/json;charset=UTF-8")
    );
    assert_eq!(
        sent[0].header("x-ringoverride"),
        Some(crate::api::ecs::ring().as_str())
    );
    for h in ["x-ms-correlation-id", "ms-cv"] {
        let v = sent[0].header(h).unwrap();
        assert!(uuid::Uuid::parse_str(v).is_ok(), "{h}: {v}");
    }
    let body = sent[0].json();
    assert_eq!(body["agentName"], "Planning Agent");
    assert_eq!(body["agentType"], "StatusReportAgent");
    assert_eq!(body["descriptionPrompt"], "Weekly status");
    assert_eq!(body["groupId"], "group-1");
    assert_eq!(body["botId"], APP);
    assert_eq!(body["approvalList"], json!([test_support::ME_OID]));
    assert_eq!(
        body["threadListInformation"]["channelList"],
        json!([{"teamId": TEAM, "channelId": TEAM}])
    );
    assert!(
        body["imageUrl"]
            .as_str()
            .unwrap()
            .starts_with("https://teams.cloud.microsoft/")
    );
}

#[tokio::test]
async fn stops_quietly_when_the_tenant_doesnt_offer_the_agent() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/templatedApps"),
        200,
        json!({"value": [{"id": "something-else"}]}),
    );
    let made = add_to_new_team(&client, "General", TEAM, "g", "p")
        .await
        .unwrap();
    assert!(!made);
    assert!(server.requests_to(TCA).is_empty());
}

#[tokio::test]
async fn a_refused_templated_apps_request_is_an_error() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/templatedApps"),
        403,
        json!({}),
    );
    assert!(
        add_to_new_team(&client, "General", TEAM, "g", "p")
            .await
            .is_err()
    );
    assert!(server.requests_to(TCA).is_empty());
}

#[tokio::test]
async fn a_500_with_an_agent_id_counts_as_made_like_teams() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    offers_the_agent(&server);
    server.json("POST", TCA, 500, json!({"agentId": "agent-2"}));
    assert!(
        add_to_new_team(&client, "General", TEAM, "g", "p")
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn no_agent_id_or_a_refusal_is_an_error() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    offers_the_agent(&server);
    server.json("POST", TCA, 200, json!({"status": "pending"}));
    let err = add_to_new_team(&client, "General", TEAM, "g", "p")
        .await
        .unwrap_err();
    assert!(format!("{err:#}").contains("200"), "{err:#}");
    server.on("POST", TCA, |_| Reply::text(400, "bad request"));
    let err = add_to_new_team(&client, "General", TEAM, "g", "p")
        .await
        .unwrap_err();
    assert!(format!("{err:#}").contains("400"), "{err:#}");
    // An agent id with a 4xx still isn't made.
    server.json("POST", TCA, 409, json!({"agentId": "agent-3"}));
    assert!(
        add_to_new_team(&client, "General", TEAM, "g", "p")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn the_regions_aggregator_address_is_used_when_given() {
    let server = MockServer::start();
    let mut cfg = test_support::signed_in_config();
    let mut gtms = cfg.get_region_gtms().unwrap();
    gtms["calling_TeamsCopilotAggregatorUrl"] = json!("https://tca.teams.microsoft.com/api/v1/");
    cfg.set_region_gtms(gtms);
    let client = server.sign_in_with(cfg);
    server.mint_tokens();
    offers_the_agent(&server);
    server.json(
        "POST",
        "https://tca.teams.microsoft.com/api/v1/agents",
        200,
        json!({"agentId": "a"}),
    );
    assert!(
        add_to_new_team(&client, "General", TEAM, "g", "p")
            .await
            .unwrap()
    );
    assert!(server.requests_to(TCA).is_empty());
    let sent = server.requests_to("https://tca.teams.microsoft.com/api/v1/agents");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path(), "/api/v1/agents");
}

#[tokio::test]
async fn without_a_middle_tier_nothing_is_sent() {
    let server = MockServer::start();
    let mut cfg = test_support::signed_in_config();
    cfg.set_region_gtms(json!({"chatService": "https://amer.ng.msg.teams.microsoft.com"}));
    let client = server.sign_in_with(cfg);
    server.mint_tokens();
    assert!(
        add_to_new_team(&client, "General", TEAM, "g", "p")
            .await
            .is_err()
    );
    assert!(server.requests_to(TCA).is_empty());
}

#[tokio::test]
async fn waits_until_the_agents_welcome_appears() {
    let server = MockServer::start();
    let client = server.sign_in();
    let messages = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/";
    server.json(
        "GET",
        messages,
        200,
        json!({"messages": [
            {"properties": {"botMetadata": "{\"botTelemetryMessageType\":\"Other\"}"}},
            {"properties": {"botMetadata": "{\"botTelemetryMessageType\":\"Welcome-AddAgent\"}"}},
        ]}),
    );
    // (one look, 20 s after the start, as Teams does)
    assert!(wait_for_welcome(&client, TEAM).await.unwrap());
    let sent = server.requests_to(messages);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].query("pageSize").as_deref(), Some("10"));
    assert_eq!(sent[0].query("view").as_deref(), Some("msnp24Equivalent"));
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
    assert!(sent[0].path().ends_with("/messages"));
    assert!(sent[0].path().contains("19%3Ateam-agent%40thread.tacv2"));
}

#[test]
fn welcome_metadata_may_be_an_object_or_a_string() {
    assert!(is_welcome(&json!({"properties": {"botMetadata":
        {"botTelemetryMessageType": "Welcome-AddAgent"}}})));
    assert!(is_welcome(&json!({"properties": {"botMetadata":
        "{\"botTelemetryMessageType\":\"Welcome-AddAgent\"}"}})));
    assert!(!is_welcome(
        &json!({"properties": {"botMetadata": "not json"}})
    ));
    assert!(!is_welcome(&json!({})));
}

#[test]
fn the_team_agents_switch_may_be_a_comma_list() {
    let flags = |team: Value| {
        move |k: &str| match k {
            "enableProjectAgentAutoCreationToggle" | "enableStatusReportAgent" => Some(json!(true)),
            "enableCreateTeamAgent" => Some(team.clone()),
            _ => None,
        }
    };
    assert!(!offered(flags(json!("Chat, CreateTeam")), true, "en-us"));
    assert!(offered(flags(json!("Chat")), true, "en-us"));
    assert!(offered(flags(json!(7)), true, "en-us"));
}
