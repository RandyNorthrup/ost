//! Search suggestions' People and Channel rows, and groups OST doesn't show.

use super::*;
use serde_json::json;

fn me() -> Me {
    Me {
        oid: "11111111-2222-3333-4444-555555555555".into(),
        mri: "8:orgid:11111111-2222-3333-4444-555555555555".into(),
        mail: "me@example.test".into(),
        name: "Me".into(),
    }
}

#[test]
fn a_person_suggestion_is_named_by_their_teams_id() {
    let r = json!({
        "PeopleType": "Person",
        "ExternalDirectoryObjectId": "AAAAAAAA-0000-0000-0000-000000000001",
        "DisplayName": "Ann Example",
        "UserPrincipalName": "ann@example.test",
        "JobTitle": "Engineer",
    });
    let p = convert("People", &r, "ann", &me(), &Names::new()).unwrap();
    assert_eq!(p["mri"], "8:orgid:aaaaaaaa-0000-0000-0000-000000000001");
    assert_eq!(p["oid"], "aaaaaaaa-0000-0000-0000-000000000001");
    // Not a person OST can name (a bare group, say): no row.
    let group = json!({"PeopleType": "Group", "DisplayName": "All"});
    assert!(convert("People", &group, "all", &me(), &Names::new()).is_none());
}

#[test]
fn a_channel_suggestion_carries_its_team() {
    let r = json!({
        "ThreadId": "19:c@thread.tacv2", "GroupId": "g1", "Name": "Design",
        "TeamName": "Product", "ChannelType": "Private",
    });
    let c = convert("Channel", &r, "des", &me(), &Names::new()).unwrap();
    assert_eq!(
        c,
        json!({"kind": "channel", "thread": "19:c@thread.tacv2", "group": "g1",
               "title": "Design", "sub": "Product", "ctype": "Private"})
    );
    assert!(convert("Bookmark", &r, "des", &me(), &Names::new()).is_none());
}
