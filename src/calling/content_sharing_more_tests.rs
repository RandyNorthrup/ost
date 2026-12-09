// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! PowerPoint Live's content, a viewer's join, and session links.

use super::*;

#[test]
fn a_powerpoint_share_names_its_file_as_teams_does() {
    let f = PptFile {
        id: "site_list_item".into(),
        name: "Deck.pptx".into(),
        url: "https://t.sharepoint.com/dav/Deck.pptx".into(),
        download_url: "https://t.sharepoint.com/download".into(),
        web_dav_url: "https://t.sharepoint.com/dav/Deck.pptx".into(),
        web_url: "https://t.sharepoint.com/web".into(),
        size: 1234,
        etag: "\"{E},2\"".into(),
        site_id: "site".into(),
        list_item_unique_id: "item".into(),
        wac_url: "https://wac".into(),
        bootstrapper_url: "https://boot".into(),
        major_version: 0,
        snap_url: "https://snap".into(),
        correlation_id: "corr".into(),
        presenter_start: 99,
    };
    let c = ppt_content(&f);
    assert_eq!(content_type(&c), "ppt");
    assert_eq!(c["fileGetUrl"], "https://t.sharepoint.com/download");
    assert_eq!(
        c["canonicalFileUrl"],
        "https://t.sharepoint.com/dav/Deck.pptx/_vti_bin/cellstorage.svc/CellStorageService"
    );
    // A file without a version is version 1.
    assert_eq!(c["majorVersion"], 1);
    assert_eq!(c["fileSize"], 1234);
    assert_eq!(c["snapPresentationUrl"], "https://snap");
    assert_eq!(c["presenterStartTime"], 99);
    assert_eq!(c["snapPresentationUrlCreationTime"], 99);
    assert_eq!(c["source"], "onedrive");
    // Its identifier comes back as the same content.
    assert_eq!(decode_identifier(&encode_identifier(&c)), Some(c.clone()));
    let s = Session {
        content: c,
        ..Default::default()
    };
    assert_eq!(s.kind(), "ppt");
    assert_eq!(Session::default().kind(), "");
}

#[test]
fn a_viewer_joins_with_its_update_and_end_callbacks() {
    let from = json!({ "id": "8:orgid:me" });
    let b = join_body(&from, &|p| format!("cb/{p}"));
    assert_eq!(
        b,
        json!({
            "contentSharing": { "links": {
                "sessionUpdate": "cb/conversation/contentSharingUpdate/",
                "sessionEnd": "cb/conversation/contentSharingEnd/",
            } },
            "participants": { "from": { "id": "8:orgid:me" } },
        })
    );
    assert_eq!(
        meeting_id("19:meeting_x@thread.v2"),
        base64::engine::general_purpose::STANDARD.encode("0#19:meeting_x@thread.v2#0")
    );
}

#[test]
fn session_links_keep_teams_services_and_merge_what_is_new() {
    let cc = "https://api.flightproxy.teams.microsoft.com/api/v2/cs";
    let mut links = SessionLinks::from(&json!({
        "contentSharingController": format!("{cc}/ctl"),
        "updateSessionState": format!("{cc}/state"),
        "takeControl": "https://evil.example/take",
        "leave": 5,
    }));
    assert_eq!(
        links.controller.as_deref(),
        Some(format!("{cc}/ctl").as_str())
    );
    assert_eq!(
        links.update_state.as_deref(),
        Some(format!("{cc}/state").as_str())
    );
    assert_eq!(links.take_control, None);
    assert_eq!(links.leave, None);
    links.merge(SessionLinks {
        take_control: Some(format!("{cc}/take")),
        leave: Some(format!("{cc}/leave")),
        ..Default::default()
    });
    // What the other names replaces ours; the rest stays.
    assert_eq!(
        links.controller.as_deref(),
        Some(format!("{cc}/ctl").as_str())
    );
    assert_eq!(
        links.take_control.as_deref(),
        Some(format!("{cc}/take").as_str())
    );
    assert_eq!(links.leave.as_deref(), Some(format!("{cc}/leave").as_str()));
    assert_eq!(SessionLinks::from(&json!(null)), SessionLinks::default());
}
