// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Delegates, intelligent call delegation and its Bookings page through the
//! local test server.

use std::sync::{Arc, Mutex as StdMutex};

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
    let body = edit_body(&add_body("8:orgid:del", ""), "joinActiveCalls", true).unwrap();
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

const SETTINGS: &str = "https://teams.microsoft.com/api/mt/amer/beta/users/useraggregatesettings";

fn delegate_url() -> String {
    format!("{MT}/beta/usersettings/{}/delegate", me_mri())
}

/// A delegate with these of [`ACTIONS`] allowed, the others not.
fn delegate(mri: &str, allowed: &[&str]) -> Value {
    let actions: Map<String, Value> = ACTIONS
        .iter()
        .map(|a| (a.to_string(), json!(allowed.contains(a))))
        .collect();
    json!({ "userMri": mri, "isActive": true, "allowedActions": actions })
}

fn answer(delegates: &Value) -> Reply {
    let settings = json!({ "playWarningTone": true, "userDelegates": { "delegates": delegates } });
    let admin = json!({ "isEvEnabled": true, "delegationSettings": settings });
    Reply::json(200, json!({ "voiceAdminSettings": { "value": admin } }))
}

/// The service with `delegates`: it lists them, and takes a change of one.
fn service(server: &MockServer, delegates: Value) -> Arc<StdMutex<Value>> {
    mint(server);
    let kept = Arc::new(StdMutex::new(delegates));
    let list = kept.clone();
    server.on("POST", SETTINGS, move |_| answer(&list.lock().unwrap()));
    let list = kept.clone();
    server.on("PATCH", &delegate_url(), move |r| {
        let mri = r.url.rsplit('/').next().unwrap_or_default().to_string();
        let mut list = list.lock().unwrap();
        let mut all = list.as_array_mut().unwrap().iter_mut();
        let Some(d) = all.find(|d| d["userMri"] == mri.as_str()) else {
            return Reply::status(404);
        };
        for (k, v) in r.json()["allowedActions"].as_object().unwrap() {
            d["allowedActions"][k] = v.clone();
        }
        Reply::json(200, json!({}))
    });
    kept
}

/// What was asked, in order: "read" or the body of a change.
fn asked(server: &MockServer) -> Vec<Value> {
    server
        .requests()
        .iter()
        .filter(|r| r.url.starts_with(MT))
        .map(|r| match r.method.as_str() {
            "PATCH" => r.json(),
            _ => json!("read"),
        })
        .collect()
}

/// A click and its change.
async fn change(client: &TeamsClient, mri: &str, action: &str, on: bool) -> Result<Value> {
    change_permission(client, want_permission(mri, action, on).unwrap()).await
}

/// A change carries the permissions as the service has them then, not as
/// they were when Settings read them.
#[tokio::test]
async fn a_permission_taken_away_elsewhere_stays_away() {
    let server = MockServer::start();
    let client = server.sign_in();
    let mri = "8:orgid:elsewhere";
    let all = [
        "makeCalls",
        "receiveCalls",
        "manageSettings",
        "pickUpHeldCalls",
    ];
    let kept = service(&server, json!([delegate(mri, &all)]));
    let shown = change(&client, mri, "joinActiveCalls", true).await.unwrap();
    assert_eq!(
        shown["userDelegates"]["delegates"],
        json!([delegate(mri, &ACTIONS)])
    );
    // Another device.
    kept.lock().unwrap()[0]["allowedActions"]["makeCalls"] = json!(false);
    let shown = change(&client, mri, "pickUpHeldCalls", false)
        .await
        .unwrap();
    let now = delegate(mri, &["receiveCalls", "manageSettings", "joinActiveCalls"]);
    assert_eq!(
        asked(&server).last().unwrap(),
        &json!({ "isActive": true, "allowedActions": now["allowedActions"] })
    );
    assert_eq!(
        shown,
        json!({ "playWarningTone": true, "userDelegates": { "delegates": [now] } })
    );
    assert_eq!(asked(&server).len(), 4);
}

#[tokio::test]
async fn permissions_that_cant_be_read_arent_written() {
    let server = MockServer::start();
    let client = server.sign_in();
    let mri = "8:orgid:unread";
    mint(&server);
    let without = json!([{ "userMri": mri, "isActive": true, "allowedActions": null }]);
    for (reply, why) in [
        (Reply::status(500), "HTTP 500"),
        (Reply::json(200, json!({})), "No longer a delegate"),
        (answer(&without), "No permissions in the answer"),
    ] {
        server.on("POST", SETTINGS, move |_| reply.clone());
        let e = change(&client, mri, "makeCalls", false).await.unwrap_err();
        assert!(format!("{e:#}").contains(why), "{e:#}");
    }
    assert!(want_permission(mri, "everything", true).is_none());
    // (An answered click is forgotten, a failed one too.)
    assert!(wanted().iter().all(|w| w.mri != mri));
    assert_eq!(
        asked(&server),
        [json!("read"), json!("read"), json!("read")]
    );
}

#[tokio::test]
async fn a_delegate_removed_elsewhere_isnt_written() {
    let server = MockServer::start();
    let client = server.sign_in();
    let other = delegate("8:orgid:stays", &["makeCalls"]);
    let kept = service(&server, json!([other]));
    let e = change(&client, "8:orgid:gone", "receiveCalls", true)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("No longer a delegate"), "{e:#}");
    assert_eq!(asked(&server), [json!("read")]);
    assert_eq!(*kept.lock().unwrap(), json!([other]));
}

/// Two changes made at once go one after the other, the second from what
/// the first left.
#[tokio::test]
async fn two_permissions_changed_at_once_are_both_saved() {
    let server = MockServer::start();
    let client = server.sign_in();
    let mri = "8:orgid:twice";
    let kept = service(&server, json!([delegate(mri, &["makeCalls"])]));
    let (one, two) = tokio::join!(
        change(&client, mri, "makeCalls", false),
        change(&client, mri, "receiveCalls", true),
    );
    one.unwrap();
    two.unwrap();
    assert_eq!(
        *kept.lock().unwrap(),
        json!([delegate(mri, &["receiveCalls"])])
    );
    let asked = asked(&server);
    assert_eq!(asked.len(), 4, "{asked:?}");
    assert_eq!((&asked[0], &asked[2]), (&json!("read"), &json!("read")));
}

/// Two clicks on the same permission: the last one's value stays, also
/// when its change is written first.
#[tokio::test]
async fn the_last_click_on_a_permission_stays() {
    let server = MockServer::start();
    let client = server.sign_in();
    let mri = "8:orgid:clicks";
    for (first, last) in [(true, false), (false, true)] {
        for overtaken in [true, false] {
            let kept = service(&server, json!([delegate(mri, &["makeCalls"])]));
            let mut clicks =
                [first, last].map(|on| want_permission(mri, "joinActiveCalls", on).unwrap());
            if overtaken {
                clicks.reverse();
            }
            for click in clicks {
                change_permission(&client, click).await.unwrap();
            }
            assert_eq!(
                kept.lock().unwrap()[0]["allowedActions"]["joinActiveCalls"],
                last,
                "{first} then {last}, overtaken: {overtaken}"
            );
        }
    }
    assert!(wanted().iter().all(|w| w.mri != mri));
}

/// The service lists a change a moment after it took it: the next change
/// waits for it. Never listed, what was turned off isn't turned on again.
#[tokio::test]
async fn a_change_not_listed_yet_isnt_undone_by_the_next() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json("PATCH", &delegate_url(), 200, json!({}));
    for (mri, listed) in [("8:orgid:late", true), ("8:orgid:never", false)] {
        let before = answer(&json!([delegate(mri, &["makeCalls", "receiveCalls"])]));
        let after = answer(&json!([delegate(
            mri,
            &["receiveCalls", "joinActiveCalls"]
        )]));
        let mut replies = vec![before; 4];
        replies.extend(listed.then_some(after));
        server.sequence("POST", SETTINGS, replies);
        for (action, on) in [
            ("makeCalls", false),
            ("joinActiveCalls", true),
            ("receiveCalls", false),
        ] {
            change(&client, mri, action, on).await.unwrap();
        }
        let sent = asked(&server);
        let last = sent.last().unwrap();
        assert_eq!(last["allowedActions"]["makeCalls"], false, "{mri}");
        assert_eq!(last["allowedActions"]["receiveCalls"], false, "{mri}");
        assert_eq!(last["allowedActions"]["joinActiveCalls"], listed, "{mri}");
    }
}

#[tokio::test]
async fn a_delegate_added_and_removed_here_is_changed_from_the_next_read() {
    let server = MockServer::start();
    let client = server.sign_in();
    let mri = "8:orgid:added";
    mint(&server);
    let url = delegate_url();
    server.json("POST", &url, 200, json!({}));
    server.json("PATCH", &url, 200, json!({}));
    server.on("DELETE", &url, |_| Reply::status(204));
    let new = add_body(mri, "");
    server.sequence(
        "POST",
        SETTINGS,
        vec![
            answer(&json!([])),
            answer(&json!([new])),
            answer(&json!([])),
        ],
    );
    add_delegate(&client, mri).await.unwrap();
    // (Not listed yet the first time.)
    change(&client, mri, "makeCalls", false).await.unwrap();
    let late = want_permission(mri, "makeCalls", true).unwrap();
    remove_delegate(&client, mri).await.unwrap();
    // (Clicked before the removal: not even read.)
    let e = change_permission(&client, late).await.unwrap_err();
    assert!(format!("{e:#}").contains("No longer a delegate"), "{e:#}");
    let e = change(&client, mri, "receiveCalls", false)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("No longer a delegate"), "{e:#}");
    // The add, two reads, the change, the removal and one read.
    assert_eq!(server.requests_to(&url).len(), 3);
    assert_eq!(server.requests_to(SETTINGS).len(), 3);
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
    // A missing or odd permission isn't filled in, and keys Teams doesn't
    // send are dropped.
    let odd = json!({ "allowedActions": { "makeCalls": "yes", "receiveCalls": true, "extra": 1 } });
    assert_eq!(
        edit_body(&odd, "joinActiveCalls", true),
        Some(json!({ "allowedActions": { "receiveCalls": true, "joinActiveCalls": true } }))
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
