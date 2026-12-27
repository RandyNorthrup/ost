// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Who an event may be open to by the organization's events policy
//! (event_access.rs, TASK-1245).

use super::*;

/// The effective policies' reply with these events policies.
fn reply(policies: Value) -> Value {
    json!({ "teamsEventsPolicy": policies })
}

fn refused<'v>(rules: &'v Value, form: &str, kind: &str) -> Vec<&'v str> {
    rules[form][kind]["refused"]
        .as_array()
        .expect("the choices ruled out")
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

#[test]
fn a_webinar_is_public_only_where_the_policy_lets_everyone_in() {
    for (policy, out) in [
        ("Everyone", vec![]),
        ("everyone", vec![]),
        ("EveryoneInCompany", vec!["Public"]),
        ("EveryoneInCompanyExcludingGuests", vec!["Public"]),
        ("EveryoneInOrganizationAndGuests", vec!["Public"]),
        (
            "InvitedUsersInOrganizationAndGuests",
            vec!["Public", "Organization"],
        ),
        ("SomethingNew", vec!["Public"]),
    ] {
        let r = rules(Some(&reply(json!({ "eventAccessType": policy }))), None);
        for form in ["app", "classic"] {
            assert_eq!(refused(&r, form, "webinar"), out, "{form}, {policy}");
            assert_eq!(r[form]["webinar"]["policy"], policy, "{form}");
        }
    }
}

#[test]
fn a_town_hall_has_a_policy_of_its_own() {
    let p = reply(json!({
        "EventAccessType": "Everyone",
        "TownhallEventAttendeeAccess": "EveryoneInOrganizationAndGuests",
    }));
    let r = rules(Some(&p), None);
    for form in ["app", "classic"] {
        assert_eq!(refused(&r, form, "webinar"), Vec::<&str>::new(), "{form}");
        assert_eq!(refused(&r, form, "townhall"), ["Public"], "{form}");
    }
    // The classic form asks it unless Teams' setting is off.
    let on = rules(Some(&p), Some(&json!(true)));
    assert_eq!(refused(&on, "classic", "townhall"), ["Public"]);
    let off = rules(Some(&p), Some(&json!(false)));
    assert_eq!(refused(&off, "classic", "townhall"), Vec::<&str>::new());
    assert_eq!(off["classic"]["townhall"]["policy"], "Everyone");
    assert_eq!(refused(&off, "app", "townhall"), ["Public"]);
}

/// Policies that couldn't be read, or that say nothing of events: not
/// known, and the classic webinar isn't Public then, as in Teams.
#[test]
fn an_unread_policy_is_said_to_be_unknown() {
    let empty = reply(json!({ "eventAccessType": " ", "allowEmailEditing": "Enabled" }));
    for policies in [None, Some(&Value::Null), Some(&empty)] {
        let r = rules(policies, None);
        for (form, kind, out) in [
            ("app", "webinar", vec![]),
            ("app", "townhall", vec![]),
            ("classic", "webinar", vec!["Public"]),
            ("classic", "townhall", vec![]),
        ] {
            assert_eq!(r[form][kind]["policy"], "", "{form} {kind} {policies:?}");
            assert_eq!(refused(&r, form, kind), out, "{form} {kind} {policies:?}");
        }
    }
}
