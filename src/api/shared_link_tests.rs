// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Tests of `shared_link.rs`: a link as SharePoint tells it, and the body
//! that changes it.

use super::*;

/// A link of GetSharingInformation's with these fields over the plain ones.
fn told(fields: &Value) -> Link {
    let mut details = json!({
        "Url": "https://x/:t:/p/a/IQC", "ShareId": "1998683b", "LinkKind": 4,
        "Scope": -1, "Expiration": "", "IsEditLink": false, "RequiresPassword": false,
    });
    for (k, v) in fields.as_object().into_iter().flatten() {
        details[k] = v.clone();
    }
    read(&json!({"linkDetails": details, "linkMembers": {"results": []}})).expect("a link")
}

#[test]
fn a_link_with_a_password_still_works_for_anyone() {
    let scopes: Vec<i64> = [
        // Teams makes an Anyone link with a password a flexible one.
        json!({"LinkKind": 6, "AllowsAnonymousAccess": true, "RequiresPassword": true}),
        json!({"LinkKind": 6, "AllowsAnonymousAccess": false, "RestrictedShareMembership": false}),
        json!({"LinkKind": 6, "AllowsAnonymousAccess": false, "RestrictedShareMembership": true}),
        json!({"LinkKind": 6}),
        json!({"LinkKind": 4}),
        json!({"LinkKind": 5}),
        json!({"LinkKind": 2}),
        json!({"LinkKind": 3}),
        // The scope SharePoint names goes before all of it.
        json!({"LinkKind": 6, "Scope": 0, "AllowsAnonymousAccess": false, "TrackLinkUsers": true}),
        json!({"LinkKind": 6, "Scope": 1, "RestrictedShareMembership": true}),
        json!({"LinkKind": 6, "Scope": 2, "AllowsAnonymousAccess": true}),
    ]
    .iter()
    .map(|f| told(f).scope)
    .collect();
    assert_eq!(scopes, [0, 1, 2, 2, 0, 0, 1, 1, 0, 1, 2]);
}

#[test]
fn a_link_keeps_the_role_sharepoint_gave_it() {
    let roles: Vec<(i64, bool)> = [
        json!({}),
        json!({"IsEditLink": true}),
        json!({"IsReviewLink": true}),
        json!({"BlocksDownload": true}),
        json!({"IsCreateOnlyLink": true}),
        json!({"IsManageListLink": true}),
    ]
    .iter()
    .map(|f| {
        let l = told(f);
        (l.role, l.edit)
    })
    .collect();
    assert_eq!(
        roles,
        [
            (1, false),
            (2, true),
            (6, false),
            (7, false),
            (8, false),
            (9, false)
        ]
    );
}

#[test]
fn a_link_says_when_it_ends_and_who_set_its_password() {
    let l = told(&json!({
        "Expiration": "2027-01-31T07:59:59.000Z", "RequiresPassword": true,
        "PasswordLastModifiedBy": {"name": "OST Test 1"}, "TrackLinkUsers": true,
        "Description": "Your photos",
    }));
    assert_eq!(
        (
            l.expiration.as_str(),
            l.requires_password,
            l.password_by.as_str(),
            l.sign_in,
            l.description.as_str()
        ),
        (
            "2027-01-31T07:59:59.000Z",
            true,
            "OST Test 1",
            true,
            "Your photos"
        )
    );
    // One that isn't made yet has no address.
    assert_eq!(read(&json!({"linkDetails": {"Url": null}})), None);
}

/// ShareLink's settings for a change.
fn settings(c: &Change) -> Value {
    let body = change_body(c);
    assert_eq!(body["request"]["createLink"], true);
    body["request"]["settings"].clone()
}

#[test]
fn a_change_names_the_link_and_keeps_what_it_had() {
    let link = Change {
        share_id: "1998683b".into(),
        kind: 4,
        role: 1,
        ..Change::default()
    };
    assert_eq!(
        settings(&Change {
            expiration: "2027-01-31T07:59:59.000Z".into(),
            ..link.clone()
        }),
        json!({
            "shareId": "1998683b", "linkKind": 4, "role": 1, "scope": 0,
            "allowAnonymousAccess": true, "trackLinkUsers": false, "restrictShareMembership": false,
            "expiration": "2027-01-31T07:59:59.000Z", "updatePassword": false, "password": "", "nav": "",
        })
    );
    // The people named, one role up: no word about anyone.
    assert_eq!(
        settings(&Change {
            kind: 6,
            scope: 2,
            role: 2,
            ..link.clone()
        }),
        json!({
            "shareId": "1998683b", "linkKind": 6, "role": 2, "scope": 2,
            "allowAnonymousAccess": false, "restrictShareMembership": true,
            "expiration": null, "updatePassword": false, "password": "", "nav": "",
        })
    );
    // View without download stays that, and people who must sign in still must.
    let kept = settings(&Change {
        role: 7,
        sign_in: true,
        description: "Your photos".into(),
        ..link
    });
    assert_eq!(
        [
            &kept["role"],
            &kept["linkKind"],
            &kept["allowAnonymousAccess"],
            &kept["trackLinkUsers"],
            &kept["description"]
        ],
        [
            &json!(7),
            &json!(6),
            &json!(false),
            &json!(true),
            &json!("Your photos")
        ]
    );
}

#[test]
fn only_a_new_password_is_sent() {
    // Made at run time rather than a literal.
    let new: String = ('a'..='h').collect();
    let link = Change {
        share_id: "1998683b".into(),
        kind: 6,
        role: 2,
        requires_password: true,
        ..Change::default()
    };
    let kept = settings(&link);
    assert_eq!(
        (&kept["updatePassword"], &kept["password"]),
        (&json!(false), &json!(""))
    );
    let changed = settings(&Change {
        kind: 5,
        password: new.clone(),
        ..link
    });
    assert_eq!(
        (
            &changed["updatePassword"],
            &changed["password"],
            &changed["linkKind"]
        ),
        (&json!(true), &json!(new), &json!(6))
    );
}
