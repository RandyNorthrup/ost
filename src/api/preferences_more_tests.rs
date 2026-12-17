// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More of Calls settings' bodies: a voicemail transfer target for a
//! person, an app (call queue or auto attendant) or a number, read back
//! as the MRI Teams shows; and the ringtone for each kind of call.

use super::*;
use serde_json::json;

#[test]
fn voicemail_targets_for_people_apps_and_numbers() {
    let user = voicemail_transfer_target("8:orgid:o1", "o1", "t1");
    assert_eq!(
        user,
        json!({"objectId": "o1", "tenantId": "t1", "type": "User", "sipUri": null, "telUri": "8:orgid:o1"})
    );
    let app = voicemail_transfer_target("28:orgid:a1", "a1", "t1");
    assert_eq!(app["type"], "ApplicationEndpoint");
    let number = voicemail_transfer_target("4:+15550100", "", "t1");
    assert_eq!(
        number,
        json!({"objectId": null, "tenantId": null, "type": "Pstn", "sipUri": null, "telUri": "+15550100"})
    );

    // Read back as Teams shows them.
    assert_eq!(
        voicemail_target_mri(&number).as_deref(),
        Some("4:+15550100")
    );
    assert_eq!(
        voicemail_target_mri(&json!({"type": "Unspecified", "telUri": "+1"})).as_deref(),
        Some("4:+1")
    );
    assert_eq!(
        voicemail_target_mri(&user),
        Some(crate::identity::work_user_mri("o1"))
    );
    assert_eq!(
        voicemail_target_mri(&app),
        Some(crate::identity::app_endpoint_mri("a1"))
    );
    assert_eq!(
        voicemail_target_mri(&json!({"type": "Other", "objectId": "x"})).as_deref(),
        Some("x")
    );
    assert_eq!(voicemail_target_mri(&json!({"objectId": "x"})), None);
}

/// A ringtone for one kind of call replaces that kind's and keeps the
/// others; Ring (the default) is never listed.
#[test]
fn a_ringtone_for_one_kind_of_call() {
    let current = json!({"assignments": {"ringToneAssignments": [
        {"type": "Regular", "value": "Pluck", "associatedEntityId": ""},
        {"type": "CallGroup", "value": "Ping", "associatedEntityId": ""},
        {"type": "Delegate", "value": "Ring", "associatedEntityId": ""},
    ]}});
    assert_eq!(
        ringtone_body_for(&current, "CallGroup", "Summon"),
        json!({"assignments": {"ringToneAssignments": [
            {"type": "CallGroup", "value": "Summon", "associatedEntityId": ""},
            {"type": "Regular", "value": "Pluck", "associatedEntityId": ""},
        ]}})
    );
    assert_eq!(
        ringtone_body_for(&current, "Regular", "Ring"),
        json!({"assignments": {"ringToneAssignments": [
            {"type": "CallGroup", "value": "Ping", "associatedEntityId": ""},
        ]}})
    );
    assert_eq!(
        ringtone_body_for(&json!({}), "Delegate", "Tap"),
        json!({"assignments": {"ringToneAssignments": [
            {"type": "Delegate", "value": "Tap", "associatedEntityId": ""},
        ]}})
    );
}
