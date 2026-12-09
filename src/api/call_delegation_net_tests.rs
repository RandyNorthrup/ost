// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Delegates, intelligent call delegation and its Bookings page through the
//! local test server.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply, signed_in_config};

const MT: &str = "https://teams.microsoft.com/api/mt/amer";

fn me_mri() -> String {
    format!("8:orgid:{ME_OID}")
}

/// Azure AD mints the middle tier's token from the stored refresh token.
fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "mt-token", "token_type": "Bearer", "expires_in": 3600 }),
    );
}

#[tokio::test]
async fn delegates_are_added_edited_and_removed_as_teams_does() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let base = format!("{MT}/beta/usersettings/{}/delegate", me_mri());
    server.json("POST", &base, 200, json!({}));
    server.json("PATCH", &base, 200, json!({}));
    server.on("DELETE", &base, |_| Reply::status(204));

    add_delegate(&client, "8:orgid:del").await.unwrap();
    let body = edit_body(&default_allowed_actions(), "joinActiveCalls", true);
    edit_delegate(&client, "8:orgid:del", &body).await.unwrap();
    remove_delegate(&client, "8:orgid:del").await.unwrap();

    let sent = server.requests_to(&base);
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].method, "POST");
    assert_eq!(sent[0].url, base);
    let add = sent[0].json();
    assert_eq!(add["userMri"], "8:orgid:del");
    assert_eq!(add["isActive"], true);
    assert_eq!(add["allowedActions"], default_allowed_actions());
    assert!(add["createdDate"].as_str().is_some_and(|d| d.contains('T')));
    assert!(
        sent[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
    assert_eq!(sent[1].method, "PATCH");
    assert_eq!(sent[1].url, format!("{base}/8:orgid:del"));
    assert_eq!(sent[1].json()["allowedActions"]["joinActiveCalls"], true);
    assert_eq!(sent[2].method, "DELETE");
    assert_eq!(sent[2].url, format!("{base}/8:orgid:del"));
    assert!(sent[2].body.is_empty());
}

#[tokio::test]
async fn the_warning_tone_and_refusals() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let tone = format!("{MT}/beta/usersettings/{}/delegationWarningTone", me_mri());
    server.json("PATCH", &tone, 200, json!(null));
    set_warning_tone(&client, false).await.unwrap();
    assert_eq!(
        server.requests_to(&tone)[0].json(),
        json!({ "playWarningTone": false })
    );
    server.on("PATCH", &tone, |_| Reply::status(403));
    let err = format!("{:#}", set_warning_tone(&client, true).await.unwrap_err());
    assert!(err.contains("HTTP 403"), "{err}");
    assert!(err.contains("delegationWarningTone"), "{err}");
}

#[tokio::test]
async fn without_a_middle_tier_or_an_account_nothing_is_sent() {
    let server = MockServer::start();
    let mut cfg = signed_in_config();
    cfg.set_region_gtms(json!({}));
    let client = server.sign_in_with(cfg);
    let err = format!("{:#}", set_warning_tone(&client, true).await.unwrap_err());
    assert!(err.contains("No middle-tier address"), "{err}");
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn the_attendant_settings_go_whole_without_apollos_fields() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let url = format!("{MT}/beta/usersettings/personalAttendantSettings");
    server.json("PUT", &url, 200, json!({ "isEnabled": true }));
    let got = set_attendant(
        &client,
        &json!({ "__typename": "PersonalAttendantSettings", "isEnabled": true, "language": "en-US" }),
    )
    .await
    .unwrap();
    assert_eq!(got, json!({ "isEnabled": true }));
    let body = server.requests_to(&url)[0].json();
    assert_eq!(
        body,
        json!({ "isEnabled": true, "language": "en-US", "id": "personalAttendantSettingsId" })
    );
    // Not an object: just the id.
    assert_eq!(
        attendant_body(&json!(null)),
        json!({ "id": "personalAttendantSettingsId" })
    );
}

#[tokio::test]
async fn the_follow_up_bookings_page_is_made_read_and_updated() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let url = format!("{MT}/beta/personalbookings/bookingsService");
    server.json(
        "POST",
        &url,
        200,
        json!({ "bookingUrlDetails": { "serviceId": "svc-1", "bookingCode": "code+1" } }),
    );
    let (svc, code) = create_bookings_service(&client, "a+b@example.test")
        .await
        .unwrap();
    assert_eq!((svc.as_str(), code.as_str()), ("svc-1", "code+1"));
    let made = &server.requests_to(&url)[0];
    assert_eq!(made.query("email").as_deref(), Some("a+b@example.test"));
    assert!(
        made.url.contains("email=a%2Bb%40example.test"),
        "{}",
        made.url
    );
    assert_eq!(made.query("settingsSync").as_deref(), Some("false"));
    assert_eq!(made.query("provisionMailbox").as_deref(), Some("true"));
    assert_eq!(made.json(), bookings_service_body());

    server.json(
        "GET",
        &url,
        200,
        json!({
            "title": "Personal Attendant Followup", "isPrivate": true, "defaultDuration": "PT30M",
            "webUrl": "https://outlook.office.com/book/x", "serviceId": "svc-1",
            "bookingUrlCodes": { "code+1": {} },
            "bookingsSchedulingPolicy": { "minimumLeadTime": "PT1H", "maximumAdvance": "P60D", "timeSlotInterval": "PT15M", "hasCustomServiceWindows": true, "bookingServiceWindows": [{ "day": "monday" }] }
        }),
    );
    let d = bookings_service(&client, "me@example.test", "svc-1", "code+1")
        .await
        .unwrap();
    assert_eq!(
        d["webUrl"],
        "https://outlook.office.com/book/x?bookingCode=code+1"
    );
    assert_eq!(d["maximumAdvanceTime"], "P60D");
    assert_eq!(d["hasCustomServiceWindows"], true);
    assert_eq!(d["bookingServiceWindows"], json!([{ "day": "monday" }]));
    assert_eq!(d["bookingCode"], "code+1");
    let read = server
        .requests_to(&url)
        .into_iter()
        .find(|r| r.method == "GET")
        .unwrap();
    assert_eq!(read.query("bookingServiceId").as_deref(), Some("svc-1"));
    assert_eq!(read.query("bookingCode").as_deref(), Some("code+1"));
    assert_eq!(read.query("provisionMailbox").as_deref(), Some("false"));

    server.json("PUT", &url, 200, json!({}));
    update_bookings_service(&client, "me@example.test", "svc-1", "code+1", &d)
        .await
        .unwrap();
    let put = server
        .requests_to(&url)
        .into_iter()
        .find(|r| r.method == "PUT")
        .unwrap();
    assert_eq!(
        put.json(),
        json!({ "minimumLeadTime": "PT1H", "maximumAdvance": "P60D", "defaultDuration": "PT30M", "hasCustomServiceWindows": true, "bookingServiceWindows": [{ "day": "monday" }] })
    );
    assert!(put.query("email").is_some());

    // A reply without the ids is an error.
    server.json("POST", &url, 200, json!({ "bookingUrlDetails": {} }));
    let err = create_bookings_service(&client, "me@example.test")
        .await
        .unwrap_err();
    assert!(err.to_string().contains("without its ids"), "{err}");
}

#[test]
fn an_empty_bookings_reply_reads_as_no_page() {
    let d = bookings_details(&json!({}));
    assert_eq!(d["webUrl"], "");
    assert_eq!(d["bookingCode"], "");
    assert_eq!(d["hasCustomServiceWindows"], false);
    assert_eq!(d["bookingServiceWindows"], json!([]));
    let u = bookings_update_body(&json!({}));
    assert_eq!(u["hasCustomServiceWindows"], false);
    assert_eq!(u["bookingServiceWindows"], json!([]));
}

#[test]
fn delegate_permissions_and_the_bookings_turn_on() {
    // A missing or odd permission set starts from Teams' defaults and
    // drops keys Teams doesn't send.
    let b = edit_body(&json!(null), "makeCalls", false);
    assert_eq!(b["isActive"], true);
    assert_eq!(b["allowedActions"]["makeCalls"], false);
    assert_eq!(b["allowedActions"]["receiveCalls"], true);
    let b = edit_body(
        &json!({ "makeCalls": "yes", "extra": 1 }),
        "joinActiveCalls",
        true,
    );
    assert_eq!(b["allowedActions"]["makeCalls"], true);
    assert!(b["allowedActions"].get("extra").is_none());
    assert_eq!(
        b["allowedActions"].as_object().unwrap().len(),
        ACTIONS.len()
    );

    let admin =
        json!({ "delegationSettings": { "userDelegates": { "delegates": [{ "id": "a" }] } } });
    assert_eq!(delegates_of(&admin), vec![json!({ "id": "a" })]);
    assert!(delegates_of(&json!({})).is_empty());

    let allowed = json!({ "calendarBookings": POLICY_USER_OVERRIDE });
    assert!(wants_bookings(&allowed, &json!({}), true));
    assert!(wants_bookings(
        &json!({ "calendarBookings": POLICY_ENABLED }),
        &json!({ "bookingServiceId": "" }),
        true
    ));
    assert!(!wants_bookings(&allowed, &json!({}), false));
    assert!(!wants_bookings(
        &allowed,
        &json!({ "isEnabled": true }),
        true
    ));
    assert!(!wants_bookings(
        &allowed,
        &json!({ "bookingServiceId": "svc" }),
        true
    ));
    assert!(!wants_bookings(
        &json!({ "calendarBookings": "Disabled" }),
        &json!({}),
        true
    ));
}
