// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What QML gets for each kind of Teams link, and the links that are
//! named but can't be opened.

use super::*;

#[test]
fn every_kind_reaches_qml_with_its_fields() {
    let cases = [
        (TeamsLink::Open, json!({"kind": "open"})),
        (
            TeamsLink::Meeting {
                url: "https://t/m".into(),
            },
            json!({"kind": "meeting", "url": "https://t/m"}),
        ),
        (
            TeamsLink::MeetingId {
                id: "123".into(),
                passcode: "pw".into(),
            },
            json!({"kind": "meetingId", "id": "123", "passcode": "pw"}),
        ),
        (
            TeamsLink::PersonalMeeting {
                url: "https://l/m".into(),
            },
            json!({"kind": "personalMeeting", "url": "https://l/m"}),
        ),
        (
            TeamsLink::Chat {
                thread: "19:a@thread.v2".into(),
            },
            json!({"kind": "chat", "thread": "19:a@thread.v2"}),
        ),
        (
            TeamsLink::NewChat {
                users: vec!["a@x.com".into(), "b@x.com".into()],
                topic: "T".into(),
                message: "hi".into(),
            },
            json!({"kind": "newChat", "users": ["a@x.com", "b@x.com"], "topic": "T", "message": "hi"}),
        ),
        (
            TeamsLink::Channel {
                thread: "19:c@thread.tacv2".into(),
                name: "General".into(),
            },
            json!({"kind": "channel", "thread": "19:c@thread.tacv2", "name": "General"}),
        ),
        (
            TeamsLink::Message {
                thread: "19:c@thread.tacv2".into(),
                message: "2".into(),
                parent: Some("1".into()),
            },
            json!({"kind": "message", "thread": "19:c@thread.tacv2", "message": "2", "parent": "1"}),
        ),
        (
            TeamsLink::Message {
                thread: "19:a@thread.v2".into(),
                message: "2".into(),
                parent: None,
            },
            json!({"kind": "message", "thread": "19:a@thread.v2", "message": "2", "parent": ""}),
        ),
        (
            TeamsLink::File {
                name: "a.docx".into(),
                file_type: "docx".into(),
                object_url: "https://c.sharepoint.com/a.docx".into(),
            },
            json!({"kind": "file", "name": "a.docx", "fileType": "docx", "objectUrl": "https://c.sharepoint.com/a.docx"}),
        ),
        (
            TeamsLink::InApp {
                url: "https://t/l/app/x".into(),
            },
            json!({"kind": "inApp", "url": "https://t/l/app/x"}),
        ),
        (
            TeamsLink::Unsupported {
                kind: "call".into(),
                url: "https://t/l/call".into(),
            },
            json!({"kind": "unsupported", "linkKind": "call", "url": "https://t/l/call"}),
        ),
    ];
    for (link, want) in cases {
        assert_eq!(link.to_json(), want, "{link:?}");
    }
}

/// A meeting ID that isn't digits, and a team whose id isn't a thread,
/// are named but not opened.
#[test]
fn bad_ids_are_unsupported() {
    for (link, kind) in [
        ("https://teams.microsoft.com/meet/abc", "meet"),
        ("https://teams.microsoft.com/meet/", "meet"),
        (
            "https://teams.microsoft.com/meet/123456789012345678901234567890123",
            "meet",
        ),
        (
            "https://teams.microsoft.com/l/team/notathread/conversations",
            "team",
        ),
        ("https://teams.microsoft.com/l/channel/x/General", "channel"),
    ] {
        assert!(
            matches!(parse(link), Some(TeamsLink::Unsupported { kind: ref k, .. }) if k == kind),
            "{link}: {:?}",
            parse(link)
        );
    }
}

/// A file link without a type takes it from the file's name.
#[test]
fn a_files_type_comes_from_its_name_when_missing() {
    let link = "https://teams.microsoft.com/l/file/X?objectUrl=https%3A%2F%2Fcontoso.sharepoint.com%2FShared%20Documents%2FBudget.XLSX";
    assert_eq!(
        parse(link),
        Some(TeamsLink::File {
            name: "Budget.XLSX".into(),
            file_type: "xlsx".into(),
            object_url: "https://contoso.sharepoint.com/Shared Documents/Budget.XLSX".into(),
        })
    );
    // An odd fileType is ignored for the name's.
    let odd = format!("{link}&fileType=x%2Fy");
    assert!(
        matches!(parse(&odd), Some(TeamsLink::File { ref file_type, .. }) if file_type == "xlsx"),
        "{:?}",
        parse(&odd)
    );
}
