// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Search's People section and the parts of a reply that aren't a
//! section: each person with their first address (else their sign-in
//! name), title, department and company; the search terms kept from the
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
