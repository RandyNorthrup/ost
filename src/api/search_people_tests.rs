// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Search's People section and the parts of a reply that aren't a
//! section: each person with their first address (else their sign-in
//! name), title, department and company, and what else a person's card
//! shows (alias, phone, guest, office); the search terms kept from the
//! first reply; kinds OST doesn't show left out.

use super::*;
use serde_json::json;

#[test]
fn people_results_become_people() {
    let reply = json!({
        "SearchTerms": ["ann", "lee"],
        "EntitySets": [
            {"EntityType": "People", "ResultSets": [{"Total": 7, "Results": [
                {"Source": {"MRI": "8:orgid:a", "DisplayName": "Ann Lee",
                            "EmailAddresses": ["ann@contoso.test", "a@contoso.test"],
                            "UserPrincipalName": "ann.lee@contoso.test",
                            "JobTitle": "PM", "Department": "Teams", "CompanyName": "Contoso"}},
                {"Source": {"MRI": "8:orgid:b", "DisplayName": "Lee B",
                            "EmailAddresses": [""], "UserPrincipalName": "leeb@contoso.test"}}
            ]}]},
            {"EntityType": "Bookmark", "ResultSets": [{"Total": 3, "Results": [{}]}]}
        ]
    });
    let mut page = Page::default();
    read_reply(&mut page, &reply, false);
    assert_eq!(page.terms, ["ann", "lee"]);
    assert_eq!(page.people_total, 7);
    assert_eq!(page.people.len(), 2);
    let a = &page.people[0];
    assert_eq!(
        (
            a.mri.as_str(),
            a.name.as_str(),
            a.mail.as_str(),
            a.title.as_str(),
            a.department.as_str(),
            a.company.as_str()
        ),
        (
            "8:orgid:a",
            "Ann Lee",
            "ann@contoso.test",
            "PM",
            "Teams",
            "Contoso"
        )
    );
    assert_eq!(
        page.people[1].mail, "leeb@contoso.test",
        "no address: the sign-in name"
    );

    // A later reply's terms don't replace the first's.
    read_reply(
        &mut page,
        &json!({"SearchTerms": ["other"], "EntitySets": []}),
        false,
    );
    assert_eq!(page.terms, ["ann", "lee"]);
    assert_eq!(section("Bookmark"), "");
}

#[test]
fn people_carry_what_their_card_shows() {
    // Teams 26334's People card: the alias is the first address up to its
    // "@", never for a guest or a member from another organization.
    let person = |src: serde_json::Value| json!({ "Source": src });
    let reply = json!({"EntitySets": [{"EntityType": "People", "ResultSets": [{"Total": 5, "Results": [
        person(json!({"DisplayName": "Ann Lee", "EmailAddresses": ["Ann@Contoso.test", "lee@contoso.test"],
            "UserPrincipalName": "ann.lee@contoso.test", "PeopleSubtype": "OrganizationUser",
            "Phones": [{"Number": "+1 555 0100", "Type": "Business"}, {"Number": "+1 555 0101"}]})),
        person(json!({"DisplayName": "Gil Guest", "EmailAddresses": ["gil@fabrikam.test"],
            "UserPrincipalName": "gil_fabrikam.test#EXT#@contoso.test", "PeopleSubtype": "Guest"})),
        person(json!({"DisplayName": "Mia Member", "EmailAddresses": ["mia@fabrikam.test"],
            "UserPrincipalName": "mia_fabrikam.test#EXT#@contoso.test", "PeopleSubtype": "B2BMember"})),
        person(json!({"DisplayName": "Room 1", "EmailAddresses": ["room-1@contoso.test"],
            "PeopleSubtype": "Room", "OfficeLocation": "Lab"})),
        person(json!({"DisplayName": "No Mail", "UserPrincipalName": "no.mail@contoso.test",
            "PeopleSubtype": "OrganizationUser"}))
    ]}]}]});
    let mut page = Page::default();
    read_reply(&mut page, &reply, false);
    let shown: Vec<_> = page
        .people
        .iter()
        .map(|p| {
            (
                p.alias.as_str(),
                p.mail.as_str(),
                p.phone.as_str(),
                p.guest,
                p.office.as_str(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("ann", "ann@contoso.test", "+1 555 0100", false, ""),
            ("", "gil@fabrikam.test", "", true, ""),
            ("", "mia@fabrikam.test", "", false, ""),
            ("room-1", "room-1@contoso.test", "", false, "Lab"),
            ("", "no.mail@contoso.test", "", false, ""),
        ]
    );
}
