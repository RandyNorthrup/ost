// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams Premium's pill, menu row and dialog (premium_logic.rs and
//! backend.rs' premium_view, TASK-0943.11).

use super::*;
use serde_json::{Value, json};
use teams_cli::test_support::MockServer;

fn entry(pill: Option<Pill>, menu: Option<MenuRow>) -> Entry {
    Entry {
        pill,
        menu,
        benefits_row: false,
        marks: Default::default(),
    }
}

/// ECS that sets nothing.
fn unset(_: &str) -> Option<Value> {
    None
}

#[test]
fn the_licence_reads_each_flag_and_neither_when_it_doesnt_say() {
    let read = |v: Value| {
        let l = Licence::read(Some(&v));
        (l.tp_management, l.self_assigned, l.licensed())
    };
    assert_eq!(
        read(json!({"isTPManagement": true})),
        (true, false, true),
        "a Premium licence"
    );
    assert_eq!(
        read(json!({"isTeamsPremiumSelfAssigned": true, "isTPManagement": false})),
        (false, true, true),
        "the trial's"
    );
    assert_eq!(
        read(json!({"isTPManagement": "true"})),
        (false, false, false)
    );
    let none = Licence::read(None);
    assert!(!none.tp_management && !none.self_assigned && !none.licensed());
}

#[test]
fn premium_is_unreadable_only_when_policy_and_trial_both_fail() {
    let err = |m: &str| anyhow::anyhow!("{m}");
    let says = |p: anyhow::Result<String>, t: anyhow::Result<Option<Trial>>| {
        unreadable(&p, &t).map(|e| e.to_string())
    };
    assert_eq!(
        says(Err(err("policy")), Err(err("trial"))).as_deref(),
        Some("policy")
    );
    assert_eq!(says(Err(err("policy")), Ok(None)), None);
    assert_eq!(says(Ok("ENABLED".into()), Err(err("trial"))), None);
    assert_eq!(says(Ok(String::new()), Ok(None)), None);
    assert_eq!(not_shown("ECS"), json!({"mode": "none", "error": "ECS"}));
}

#[test]
fn the_entry_reads_only_the_settings_ecs_sets() {
    let v = entry_settings(|k| match k {
        "enableTeamsPremiumGlobalEntry" => Some(json!(true)),
        "enableDtbPolicyCheck" => Some(json!(false)),
        "premiumTitleBarConfig" => Some(json!({"promoDurationInDays": 14})),
        _ => None,
    });
    // (One ECS doesn't set is left out, not null.)
    assert_eq!(
        v,
        json!({
            "enableTeamsPremiumGlobalEntry": true,
            "enableDtbPolicyCheck": false,
            "premiumTitleBarConfig": {"promoDurationInDays": 14},
        })
    );
    // Every setting the entry's rule reads is asked for.
    let all = api::premium::EntryConfig::from_ecs(&entry_settings(|k| {
        Some(match k {
            "premiumTitleBarConfig" => json!({"postTrialPromoDurationInDays": 3}),
            _ => json!(true),
        })
    }));
    assert!(all.global_entry && all.lazy_check && all.policy_check);
    assert!(all.policy_disabled_entry && all.licensed_benefits);
    assert_eq!(all.post_trial_promo_days, Some(3));
}

#[test]
fn the_menu_row_says_what_the_dialog_offers() {
    for (menu, row, mode, offered, in_trial) in [
        (Some(MenuRow::Unlock), "unlock", "offer", true, false),
        (Some(MenuRow::Benefits), "benefits", "trial", false, true),
        (Some(MenuRow::Get), "get", "ended", false, false),
        (None, "", "none", false, false),
    ] {
        let v = shown(&entry(None, menu), None, None, "ENABLED", unset);
        assert_eq!(v["menu"], row);
        assert_eq!(v["mode"], mode, "{row}");
        assert_eq!(v["offered"], offered, "{row}");
        assert_eq!(v["inTrial"], in_trial, "{row}");
        assert_eq!(v["benefitsRow"], false, "{row}");
    }
    let licensed = Entry {
        benefits_row: true,
        ..entry(None, None)
    };
    let v = shown(&licensed, None, None, "", unset);
    assert_eq!(v["benefitsRow"], true, "a Premium licence's own row");
    assert_eq!(v["menu"], "");
}

/// "N days left" counts the pill's own days; without that pill the
/// trial's days are still there for the dialog.
#[test]
fn the_pill_counts_its_own_days() {
    let of = |pill, days| {
        let v = shown(&entry(pill, None), None, days, "", unset);
        (v["pill"].clone(), v["daysLeft"].clone())
    };
    assert_eq!(
        of(Some(Pill::DaysLeft(5)), Some(9)),
        (json!("days"), json!(5))
    );
    assert_eq!(of(Some(Pill::PostTrial), None), (json!("get"), Value::Null));
    assert_eq!(of(Some(Pill::PreTrial), None), (json!("get"), Value::Null));
    assert_eq!(of(None, Some(9)), (json!(""), json!(9)));
}

#[test]
fn the_trials_end_and_the_policy_are_shown_as_read() {
    let trial = Trial {
        end_date: Some("2027-01-15T01:42:45Z".into()),
        ..Default::default()
    };
    let v = shown(&entry(None, None), Some(&trial), None, "DISABLED", unset);
    assert_eq!(v["endDate"], "2027-01-15T01:42:45Z");
    assert_eq!(v["policy"], "DISABLED");
    let v = shown(&entry(None, None), None, None, "", unset);
    assert_eq!(v["endDate"], Value::Null);
}

/// The post-trial page's buttons: on unless ECS turns them off, Buy now
/// only where the policy allows buying too.
#[test]
fn the_post_trial_buttons_are_on_unless_turned_off() {
    let buttons = |policy: &str, ecs: Value| {
        let v = shown(&entry(None, None), None, None, policy, |k| {
            ecs.get(k).cloned()
        });
        (
            v["licenseRequest"] == true,
            v["selfPurchase"] == true,
            v["selfPurchaseLink"].as_str().unwrap().to_string(),
        )
    };
    let own = api::premium::SELF_PURCHASE_LINK.to_string();
    assert_eq!(buttons("ENABLED", json!({})), (true, true, own.clone()));
    for policy in ["DISABLED", "ONLY_TRIALS_WITHOUT_PAYMENT_METHOD", ""] {
        assert_eq!(
            buttons(policy, json!({})),
            (true, false, own.clone()),
            "{policy}"
        );
    }
    let off = json!({
        "enableTeamsPremiumLicenseRequest": false,
        "enableTeamsPremiumDTBSelfPurchase": false,
        "teamsPremiumCenterSelfPurchaseLink": "https://signup.example/buy",
    });
    assert_eq!(
        buttons("ENABLED", off),
        (false, false, "https://signup.example/buy".into())
    );
    // Values of another type count as not set.
    let odd = json!({
        "enableTeamsPremiumLicenseRequest": "no",
        "teamsPremiumCenterSelfPurchaseLink": 7,
    });
    assert_eq!(buttons("ENABLED", odd), (true, true, own));
}

/// A trial with five days to go: the licence says which reply has it, ECS
/// that the title bar shows it, and the end is marked on the device.
///
/// The settings ECS answers stay loaded for the other tests of this
/// process, so they are the premium ones alone, which only premium_view
/// reads.
#[tokio::test]
async fn a_running_trial_is_shown_with_its_days_and_marked() {
    let home = teams_cli::private_fs::test_home::TestHome::new("premium");
    let server = MockServer::start();
    server.mint_tokens();
    let mut config = teams_cli::test_support::signed_in_config();
    config.set_license_details(json!({
        "isTPManagement": true,
        "isTeamsPremiumSelfAssigned": true,
    }));
    let client = server.sign_in_with(config);
    const LFTS: &str = "https://teams.microsoft.com/api/authsvc/v1.0/lfts/TeamsPremium";
    server.json(
        "GET",
        &format!("{LFTS}/policies/selfserve"),
        200,
        json!({"PolicyValue": 0}),
    );
    server.json(
        "GET",
        "https://config.teams.microsoft.com/",
        200,
        json!({"TeamsNorthstar": {"premium": {
            "enableTeamsPremiumGlobalEntry": true,
            "premiumTitleBarConfig": {"promoDurationInDays": 14},
            "teamsPremiumCenterSelfPurchaseLink": "https://signup.example/buy",
        }}}),
    );
    api::ecs::load(&client, &home.path().join("ecs"))
        .await
        .unwrap();
    let http = teams_cli::auth::token_hosts::http_client();
    // (Asked again when the day changed meanwhile.)
    let (end, v, user, marks) = loop {
        let today = jiff::ZonedDateTime::now().date();
        let end = format!("{}T12:00:00", today + jiff::Span::new().days(5));
        server.json(
            "GET",
            &format!("{LFTS}/entity"),
            200,
            json!({"lowFrictionEntityDetails": {"state": 1, "endDate": end}}),
        );
        let (v, user, marks) = premium_view(&http).await;
        if jiff::ZonedDateTime::now().date() == today {
            break (end, v, user, marks);
        }
    };
    assert_eq!(v["pill"], "days", "{v}");
    assert_eq!(v["daysLeft"], 5);
    assert_eq!(v["menu"], "benefits");
    assert_eq!(v["mode"], "trial");
    assert_eq!(v["policy"], "ENABLED");
    assert_eq!(v["endDate"], end);
    assert_eq!(v["selfPurchaseLink"], "https://signup.example/buy");
    assert_eq!(v.get("error"), None);
    assert_eq!(user, teams_cli::test_support::ME_OID);
    let marked = api::premium::EntryMarks {
        trial_end: Some(end),
        ..Default::default()
    };
    assert_eq!(marks, marked);
    assert!(
        server
            .requests_to(&format!("{LFTS}/eligibility"))
            .is_empty(),
        "a trial's licence: read from the trial itself"
    );
}

/// Nothing Microsoft's service answers (no token to ask with): no
/// Premium in the title bar or the menu, the error for the dialog, and
/// the device's marks as they were.
#[tokio::test]
async fn premium_shows_nothing_when_the_service_cant_be_asked() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        400,
        json!({"error": "invalid_grant", "error_description": "expired"}),
    );
    let http = teams_cli::auth::token_hosts::http_client();
    let (v, user, marks) = premium_view(&http).await;
    assert_eq!(v["mode"], "none");
    assert!(v["error"].as_str().is_some_and(|e| !e.is_empty()), "{v}");
    assert!(v.get("pill").is_none() && v.get("menu").is_none(), "{v}");
    assert_eq!(user, teams_cli::test_support::ME_OID);
    assert_eq!(marks, premium_marks(&user));
    assert!(
        server
            .requests_to("https://teams.microsoft.com/api/authsvc/v1.0/lfts/")
            .is_empty()
    );
}

/// Nobody is signed in: no licence to read, so no Premium anywhere, and
/// nothing is asked of any service.
#[tokio::test]
async fn premium_shows_nothing_with_nobody_signed_in() {
    let server = MockServer::start();
    server.sign_in_with(Default::default());
    let http = teams_cli::auth::token_hosts::http_client();
    let (v, user, marks) = premium_view(&http).await;
    assert_eq!(v["mode"], "none");
    assert!(v["error"].as_str().is_some_and(|e| !e.is_empty()), "{v}");
    assert!(v.get("pill").is_none() && v.get("menu").is_none(), "{v}");
    assert_eq!(user, "");
    assert_eq!(marks, premium_marks(""));
    assert!(server.requests().is_empty());
}
