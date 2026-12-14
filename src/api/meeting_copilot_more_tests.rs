// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Copilot from a meeting's recap, and the context attributes.

use super::*;

fn meeting(ical_uid: &str) -> Meeting {
    Meeting {
        call_id: "6a1f0c55-0000-4000-8000-000000000001".into(),
        thread_id: "19:meeting_recap@thread.v2".into(),
        organizer_id: "org".into(),
        organizer_tenant: "tid".into(),
        ical_uid: ical_uid.into(),
        subject: "Recap test".into(),
        my_site: "contoso-my.sharepoint.com".into(),
        ..Default::default()
    }
}

fn payload(v: &Value) -> Value {
    let sub: Value = serde_json::from_str(v["context"]["subEntityId"].as_str().unwrap()).unwrap();
    assert_eq!(
        sub["hostSettings"],
        json!({"enableDeeplinks": "true", "focusOnLoad": "Compose"})
    );
    serde_json::from_slice(
        &base64::engine::general_purpose::STANDARD
            .decode(sub["launchOptionPayload"].as_str().unwrap())
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn a_meetings_recap_opens_copilot_on_the_recording() {
    let m = meeting("040000008200E00074C5B7101A82E008");
    let v = launch_recap(&m, "vroom-1", "cmm-recap");
    let p = payload(&v);
    assert_eq!(p["referral"]["cmmid"], "cmm-recap");
    assert_eq!(p["callerInfo"]["scope"], "Meeting");
    assert_eq!(p["callerInfo"]["entryPoint"], "Recap");
    assert_eq!(
        p["callerInfo"]["copilotReferenceId"],
        reference_id(&m.call_id)
    );
    let item = &v["contextualChat"]["contentItems"][0];
    assert_eq!(item["scenarioName"], "TeamsMeetingRecapCopilot");
    assert_eq!(item["meetingContext"]["sessionType"], "Recap");
    assert_eq!(item["meetingContext"]["vroomId"], "vroom-1");
    assert_eq!(item["meetingContext"]["messageId"], "0");
    assert_eq!(item["meetingContext"]["organizerId"], "org@tid");
    // The rest is the meeting pane's.
    assert_eq!(v["context"]["frameContext"], "sidePanel");
    assert_eq!(v["context"]["mySiteDomain"], "contoso-my.sharepoint.com");
    assert_eq!(v["capabilities"], capabilities());
}

#[test]
fn a_calls_recap_is_a_recap_call() {
    let v = launch_recap(&meeting(""), "vroom-2", "cmm-recap");
    assert_eq!(payload(&v)["callerInfo"]["entryPoint"], "RecapCall");
    assert_eq!(
        v["contextualChat"]["contentItems"][0]["meetingContext"]["sessionType"],
        "RecapCall"
    );
}

#[test]
fn context_attributes_say_whether_there_was_unread() {
    assert_eq!(
        context_attributes("ViewChat", None),
        json!([{"key": "SupportedScenario", "value": "ViewChat"}])
    );
    assert_eq!(
        context_attributes("ViewChannel", Some(1_700_000_000_000))[1],
        json!({"key": "HasUnreadMessageTime", "value": "true"})
    );
    assert_eq!(
        context_attributes("ViewChat", Some(0))[1],
        json!({"key": "HasUnreadMessageTime", "value": "false"})
    );
    assert_eq!(
        capabilities(),
        json!([{"name": "disableGPT5"}, {"name": "disableVoiceInput"}])
    );
}
