// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Room mode's pure parts: when it's on, its QR link, and its answer to an
//! invitation before and after it runs.

use super::*;

/// A Teams Rooms licence turns room mode on; "None" or no category
/// doesn't (unless asked for with --room / OST_ROOM=1).
#[test]
fn room_mode_follows_the_licence() {
    if std::env::var("OST_ROOM").is_ok_and(|v| v == "1") {
        return;
    }
    let lic = |c: serde_json::Value| serde_json::json!({ "meetingRoomLicenseCategories": c });
    assert!(wanted(Some(&lic(serde_json::json!(["Pro"])))));
    assert!(wanted(Some(&lic(serde_json::json!(["None", "Basic"])))));
    assert!(!wanted(Some(&lic(serde_json::json!(["None"])))));
    assert!(!wanted(Some(&lic(serde_json::json!(["", 5])))));
    assert!(!wanted(Some(&lic(serde_json::json!("Pro")))));
    assert!(!wanted(Some(&serde_json::json!({}))));
    assert!(!wanted(None));
}

/// Without OST_ROOM_* the settings are Teams Rooms' defaults.
#[test]
fn settings_default_to_teams_rooms() {
    if std::env::var_os("OST_ROOM_AUTO_ACCEPT").is_some()
        || std::env::var_os("OST_ROOM_VIDEO").is_some()
    {
        return;
    }
    assert_eq!(settings(), Settings::default());
}

/// The QR link carries the room's MRI, tenant, salt and name encoded as
/// encodeURI does, padded to 221 characters; its code has a quiet zone.
#[test]
fn the_qr_link_is_teams_form() {
    // (a room's salt is random; any value goes into the link as a number)
    let salt = u16::from_le_bytes([uuid::Uuid::new_v4().as_bytes()[0], 1]);
    let link = qr_link("28:a1b2", "72f9-tenant", salt, "Room 1 / Café");
    assert_eq!(link.len(), 221);
    assert_eq!(
        link.trim_end(),
        format!(
            "https://teams.microsoft.com/l/qr_code/?actions=5&identity=28:a1b2&tenant_id=72f9-tenant&salt={salt}&name=Room%201%20/%20Caf%C3%A9"
        )
    );
    let rows = qr_rows(&link);
    let lines: Vec<&str> = rows.lines().collect();
    assert!(lines.len() > 21 + 8);
    assert!(lines.iter().all(|l| l.len() == lines.len()));
    assert!(lines[..4].iter().all(|l| l.chars().all(|c| c == '0')));
    assert!(lines[4].starts_with("00001111111"));
    // Too long for any QR code.
    assert_eq!(qr_rows(&"x".repeat(8000)), "");
}

/// Before room mode runs an invitation rings ("Not_a_room") and no salt
/// is valid; once it runs, the current salt is, and the invitation goes to
/// Teams Rooms' rule.
#[test]
fn invitations_are_answered_by_the_rooms_rule() {
    let call = IncomingCall::parse(
        &serde_json::json!({
            "callNotification": {
                "links": {"attach": "https://example.invalid/attach"},
                "from": {"id": "8:orgid:4287e791-1b98-4963-8b94-281c50472683", "tenantId": "T1"},
            }
        })
        .to_string(),
    )
    .expect("a forked invitation");
    *SALTS.lock().unwrap() = None;
    assert_eq!(decide(&call, Some("t1")), Decision::Ring("Not_a_room"));
    assert!(!salt_valid(1));

    let salts = Salts::default();
    let current = salts.current();
    *SALTS.lock().unwrap() = Some(salts);
    assert!(salt_valid(u32::from(current)));
    let want = |in_tenant: bool| {
        let g = SALTS.lock().unwrap();
        room_mode::decide(None, in_tenant, &settings(), g.as_ref().unwrap())
    };
    // Same tenant, in any case.
    assert_eq!(decide(&call, Some("t1")), want(true));
    assert_eq!(decide(&call, Some("T2")), want(false));
    assert_eq!(decide(&call, None), want(false));
    *SALTS.lock().unwrap() = None;
}
