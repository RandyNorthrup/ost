// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams Premium's trial service against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

fn start() -> (MockServer, reqwest::Client) {
    let server = MockServer::start();
    server.mint_tokens();
    server.sign_in();
    (server, crate::auth::token_hosts::http_client())
}

/// Teams' headers on every trial request.
fn teams_headers(req: &crate::test_support::Request, scenario: &str) {
    assert!(
        req.header("authorization")
            .is_some_and(|h| h.starts_with("Bearer ") && h.len() > 7)
    );
    assert_eq!(req.header("cache-control"), Some("no-cache, no-store"));
    assert_eq!(req.header("accept"), Some("application/json"));
    assert_eq!(
        req.header("prefer"),
        Some("exchange.behavior=\"ApplicationData,SubstrateFiles\"")
    );
    assert_eq!(req.header("scenariotag"), Some(scenario));
}

#[tokio::test]
async fn the_trial_entity_is_read_or_absent() {
    let (server, http) = start();
    let url = format!("{BASE}/entity");
    server.json(
        "GET",
        &url,
        200,
        json!({"lowFrictionEntityDetails": {"state": 1, "endDate": "2027-01-15T00:00:00Z"}}),
    );
    let e = entity(&http).await.unwrap().unwrap();
    assert_eq!(entity_state(&e), Some(1));
    teams_headers(&server.requests_to(&url)[0], "getLowFrictionTrialEntity");
    // No trial: a null entity, 404 or 409.
    server.json("GET", &url, 200, json!({"lowFrictionEntityDetails": null}));
    assert_eq!(entity(&http).await.unwrap(), None);
    server.on("GET", &url, |_| Reply::status(404));
    assert_eq!(entity(&http).await.unwrap(), None);
    server.on("GET", &url, |_| Reply::status(409));
    assert_eq!(entity(&http).await.unwrap(), None);
    // Other failures are errors.
    server.on("GET", &url, |_| Reply::status(500));
    assert!(entity(&http).await.is_err());
    server.on("GET", &url, |_| Reply::text(200, "not json"));
    assert!(entity(&http).await.is_err());
}

#[tokio::test]
async fn cancel_posts_without_a_body() {
    let (server, http) = start();
    let url = format!("{BASE}/cancel");
    server.json("POST", &url, 200, json!({"state": 2}));
    cancel(&http).await.unwrap();
    let sent = server.requests_to(&url);
    assert!(sent[0].body.is_empty());
    teams_headers(&sent[0], "cancelLowFrictionTrialLicense");
    server.on("POST", &url, |_| Reply::status(403));
    let e = cancel(&http).await.unwrap_err();
    assert_eq!(e.to_string(), "Cancel trial: HTTP 403");
}

#[tokio::test]
async fn the_self_serve_policy_is_named() {
    let (server, http) = start();
    let url = format!("{BASE}/policies/selfserve");
    for (value, name) in [
        (0, "ENABLED"),
        (1, "ONLY_TRIALS_WITHOUT_PAYMENT_METHOD"),
        (2, "DISABLED"),
    ] {
        server.json("GET", &url, 200, json!({"PolicyValue": value}));
        assert_eq!(policy(&http).await.unwrap(), name);
    }
    teams_headers(&server.requests_to(&url)[0], "getLowFrictionTrialPolicy");
    // No value, or the service saying no (Teams' FORBIDDEN, THROTTLED): none.
    server.json("GET", &url, 200, json!({}));
    assert_eq!(policy(&http).await.unwrap(), "");
    server.on("GET", &url, |_| Reply::status(403));
    assert_eq!(policy(&http).await.unwrap(), "");
    server.on("GET", &url, |_| {
        Reply::status(429).header("retry-after", "0")
    });
    assert_eq!(policy(&http).await.unwrap(), "");
    server.on("GET", &url, |_| Reply::text(200, "oops"));
    assert!(policy(&http).await.is_err());
}

#[tokio::test]
async fn the_trial_is_read_from_eligibility_or_the_entity() {
    let (server, http) = start();
    let eligibility = format!("{BASE}/eligibility/");
    server.json("GET", &eligibility, 200, json!({}));
    let t = trial(&http, false).await.unwrap().unwrap();
    assert!(t.is_eligible);
    assert_eq!(t.status, "Inactive");
    teams_headers(
        &server.requests_to(&eligibility)[0],
        "getLowFrictionTrialEligibility",
    );
    // A used-up trial: 403 with its details.
    server.json(
        "GET",
        &eligibility,
        403,
        json!({"ineligibilityReason": 0, "lowFrictionEntityDetails": {"state": 2, "endDate": "2026-01-01T00:00:00Z"}}),
    );
    let t = trial(&http, false).await.unwrap().unwrap();
    assert!(!t.is_eligible && t.is_ended());
    assert_eq!(t.ineligibility_reason.as_deref(), Some("EXPIRED_LFT"));
    // Anything else: unknown.
    server.on("GET", &eligibility, |_| Reply::status(500));
    assert_eq!(trial(&http, false).await.unwrap(), None);

    // With a licence the entity is read: active, or none (Inactive).
    let url = format!("{BASE}/entity");
    server.json(
        "GET",
        &url,
        200,
        json!({"lowFrictionEntityDetails": {"state": 1, "endDate": "2027-02-01T00:00:00Z"}}),
    );
    let t = trial(&http, true).await.unwrap().unwrap();
    assert_eq!(t.status, "Active");
    assert_eq!(t.end_date.as_deref(), Some("2027-02-01T00:00:00Z"));
    server.on("GET", &url, |_| Reply::status(404));
    let t = trial(&http, true).await.unwrap().unwrap();
    assert_eq!(t.status, "Inactive");
    assert!(!t.is_ended());
    server.on("GET", &url, |_| Reply::status(502));
    assert_eq!(trial(&http, true).await.unwrap(), None);
    // The eligibility address ends in a slash, the entity's doesn't.
    assert!(
        server
            .requests()
            .iter()
            .any(|r| r.path().ends_with("/TeamsPremium/entity"))
    );
}

#[tokio::test]
async fn start_trial_posts_an_empty_object() {
    let (server, http) = start();
    let url = format!("{BASE}/acquire/");
    server.json(
        "POST",
        &url,
        202,
        json!({"lowFrictionEntityDetails": {"state": 0}}),
    );
    let v = acquire(&http).await.unwrap();
    assert_eq!(v["lowFrictionEntityDetails"]["state"], 0);
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].text(), "{}");
    assert_eq!(sent[0].header("content-type"), Some("application/json"));
    teams_headers(&sent[0], "acquireLowFrictionTrialLicense");
    // An empty success reads as null; a refusal is an error.
    server.on("POST", &url, |_| Reply::status(202));
    assert_eq!(acquire(&http).await.unwrap(), serde_json::Value::Null);
    server.on("POST", &url, |_| Reply::status(400));
    let e = acquire(&http).await.unwrap_err();
    assert_eq!(e.to_string(), "Start trial: HTTP 400");
}

#[test]
fn trial_details_read_as_teams_reads_them() {
    // Ineligible while setting up: state 0 reads as Inactive.
    let t = Trial::from_details(
        &json!({"ineligibilityReason": 1, "lowFrictionEntityDetails": {"state": 0}}),
    );
    assert_eq!(t.status, "Inactive");
    assert_eq!(
        t.ineligibility_reason.as_deref(),
        Some("COMMERCE_HARD_BLOCK")
    );
    assert!(!t.is_ended());
    // An unknown reason number has no name.
    let t = Trial::from_details(&json!({"ineligibilityReason": 7}));
    assert_eq!(t.ineligibility_reason, None);
    // No details at all.
    let t = Trial::from_details(&json!({}));
    assert_eq!(t, Trial::default());
    // An active trial's days, none once it isn't active.
    let tz = jiff::tz::TimeZone::UTC;
    let today = jiff::civil::date(2027, 1, 10);
    let active = Trial {
        status: "Active".into(),
        end_date: Some("2027-01-15T01:42:45.9200065".into()),
        ..Default::default()
    };
    assert_eq!(active.remaining_days(today, &tz), Some(5));
    assert_eq!(
        active.remaining_days(jiff::civil::date(2027, 2, 1), &tz),
        None
    );
    let pending = Trial {
        status: "Pending".into(),
        ..active.clone()
    };
    assert_eq!(pending.remaining_days(today, &tz), None);
    assert_eq!(local_day("garbage", &tz), None);
    assert_eq!(local_day("2027/01/01", &tz), None);
    assert!(self_purchase_allowed("ENABLED"));
    assert!(!self_purchase_allowed(""));
    assert!(!self_purchase_allowed("DISABLED"));
}

#[test]
fn ecs_title_bar_config_may_be_a_string() {
    let c = EntryConfig::from_ecs(&json!({
        "enableTeamsPremiumGlobalEntry": true,
        "premiumTitleBarConfig": "{\"promoDurationInDays\": 14, \"promoStartDate\": \"2026-01-01\", \"promoEndDate\": \"2026-02-01\", \"postTrialPromoDurationInDays\": 7}",
    }));
    assert!(c.global_entry && !c.lazy_check);
    assert_eq!(c.promo_days, Some(14));
    assert_eq!(c.promo_start.as_deref(), Some("2026-01-01"));
    assert_eq!(c.post_trial_promo_days, Some(7));
    let bad = EntryConfig::from_ecs(&json!({"premiumTitleBarConfig": "not json"}));
    assert_eq!(bad.promo_days, None);
    let none = EntryConfig::from_ecs(&json!({}));
    assert!(!none.global_entry && none.promo_end.is_none());
}
