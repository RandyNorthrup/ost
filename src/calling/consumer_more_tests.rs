// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which token, tenant and conversation service a work and a personal
//! account's calls use.

use super::*;
use crate::test_support::{MockServer, signed_in_config};

fn personal() -> crate::config::Config {
    let mut c = signed_in_config();
    c.auth_flow = Some(crate::auth::TEAMS_LIVE_FLOW.into());
    c
}

/// `c` with no tenant anywhere.
fn without_tenant(mut c: crate::config::Config) -> crate::config::Config {
    c.tenant_id = None;
    c.set_identity(crate::identity::AccountIdentity::work(
        crate::test_support::ME_OID,
        None,
        None,
        None,
    ));
    assert_eq!(c.tenant_id(), None);
    c
}

#[test]
fn a_work_account_calls_with_its_ic3_token_at_the_regions_service() {
    let work = signed_in_config();
    assert!(!is_personal_config(&work));
    assert_eq!(calling_token(&work).as_deref(), Some("test-ic3"));
    assert!(!calling_token_stale(&work));
    assert_eq!(tenant_or_none(&work).unwrap(), crate::test_support::TENANT);
    assert!(tenant_or_none(&without_tenant(work.clone())).is_err());
    let epconv = "https://api.flightproxy.teams.microsoft.com/api/v2/epconv";
    let gtms = serde_json::json!({ "calling_conversationServiceUrl": epconv });
    assert_eq!(
        conversation_service_url(&work, Some(&gtms)).as_deref(),
        Some(epconv)
    );
    assert_eq!(conversation_service_url(&work, None), None);
    // No IC3 token: stale, so the tokens are renewed first.
    let mut without = work;
    without.ic3_token = None;
    assert!(calling_token(&without).is_none());
    assert!(calling_token_stale(&without));
}

#[test]
fn a_personal_account_calls_with_its_skype_token_at_cpconv() {
    let p = personal();
    assert!(is_personal_config(&p));
    assert_eq!(calling_token(&p).as_deref(), Some("test-skype"));
    assert!(!calling_token_stale(&p));
    assert_eq!(tenant_or_none(&without_tenant(p.clone())).unwrap(), "");
    assert_eq!(
        conversation_service_url(&p, None).as_deref(),
        Some(CPCONV_URL)
    );
}

#[test]
fn requests_are_marked_for_the_signed_in_account() {
    let server = MockServer::start();
    server.sign_in();
    assert!(!is_personal());
    let mut work = serde_json::json!({ "conversationRequest": {} });
    mark_application(&mut work);
    assert!(work["conversationRequest"].get("applicationType").is_none());
    assert_eq!(
        auth_headers("tok").get("Authorization").unwrap(),
        "Bearer tok"
    );

    server.sign_in_with(personal());
    assert!(is_personal());
    let mut p = serde_json::json!({
        "conversationRequest": {},
        "meetingInfo": { "organizerId": "o", "tenantId": "" },
    });
    mark_application(&mut p);
    assert_eq!(p["conversationRequest"]["applicationType"], "TFL");
    // No tenant: no meetingInfo of its own.
    assert!(p["meetingInfo"].is_null());
    let mut tenanted = serde_json::json!({ "meetingInfo": { "tenantId": "t" } });
    mark_application_for(&mut tenanted);
    assert_eq!(tenanted["meetingInfo"]["tenantId"], "t");
    assert_eq!(auth_headers("tok").get("X-Skypetoken").unwrap(), "tok");
    // A header value that can't be sent is left out.
    assert!(auth_headers_for(false, "bad\ntoken").is_empty());
}
