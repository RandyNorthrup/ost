// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A meeting's dial-in details as the call window shows them: numbers as
//! Teams writes them, the conference ID in threes, the links'
//! screen-reader names, and where in a reply the details are found.

use super::*;

#[test]
fn dial_in_details_as_the_window_shows_them() {
    let reply = json!({"conversationUpdate": {"meetingDetails": {"pstnDetails": {
        "dialinUrl": "https://dialin.teams.microsoft.com/x",
        "acpMcuInfo": {"settings": {"tollNumber": "+18723339415", "tollFreeNumber": 18005550100u64,
                                    "participantPasscode": 975755048}}}}}});
    let d = dial_in(&reply).unwrap();
    assert_eq!(
        d.to_json(),
        json!({
            "toll": "+18723339415",
            "tollFree": "+18005550100",
            "conferenceId": "975755048",
            "conferenceText": "Conference ID: 975 755 048 #",
            "localNumbersUrl": "https://dialin.teams.microsoft.com/x",
            "tollAria": "Dial in using toll number + 1 8 7 2 3 3 3 9 4 1 5, conference ID 9 7 5 7 5 5 0 4 8",
            "tollFreeAria": "Dial in using toll free number + 1 8 0 0 5 5 5 0 1 0 0, conference ID 9 7 5 7 5 5 0 4 8",
        })
    );
}

#[test]
fn without_a_toll_free_number_its_parts_are_empty() {
    let reply = json!({"body": {"meetingDetails": {"pstnDetails": {"acpMcuInfo": {"settings": {
        "tollNumber": " +44 20 ", "participantPasscode": "12 345"}}}}}});
    let d = dial_in(&reply).unwrap();
    let v = d.to_json();
    assert_eq!(v["tollFree"], "");
    assert_eq!(v["tollFreeAria"], "");
    assert_eq!(v["toll"], "+44 20");
    // The threes restart after anything that isn't a digit.
    assert_eq!(v["conferenceText"], "Conference ID: 12 345 #");
    assert_eq!(v["localNumbersUrl"], "");
}

#[test]
fn no_dial_in_without_a_toll_number_and_conference_id() {
    for reply in [
        json!({}),
        json!({"meetingDetails": "not an object"}),
        json!({"meetingDetails": {"pstnDetails": {}}}),
        json!({"meetingDetails": {"pstnDetails": {"acpMcuInfo": {"settings": {"tollNumber": "+1"}}}}}),
        json!({"meetingDetails": {"pstnDetails": {"acpMcuInfo": {"settings": {"participantPasscode": "1"}}}}}),
        json!({"meetingDetails": {"pstnDetails": {"acpMcuInfo": {"settings": {"tollNumber": [1], "participantPasscode": "1"}}}}}),
    ] {
        assert!(dial_in(&reply).is_none(), "{reply}");
    }
}
