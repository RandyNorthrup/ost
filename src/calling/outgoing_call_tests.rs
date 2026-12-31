// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A placed meeting call for tests, as `start_tagged` builds it, with every
//! link pointing at the local HTTPS test server (src/test_support.rs) and no
//! media: the engine's own request tests (outgoing_net_tests.rs) and the
//! desktop's (a held call's mute told on Resume). Build it after
//! [`MockServer::start`](crate::test_support::MockServer::start): its client
//! goes to the server.

use super::*;
use crate::test_support::ME_OID;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, AtomicU64};

/// The conversation's links live under it (each `…/<name>/`, so none is a
/// prefix of another).
pub const CONV: &str =
    "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv-usea-01.conv.skype.com/conv/c1";
/// The call controller's (our leg's) links.
pub const LEG: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/cc/legs/l1";
/// Our Trouter callback base and endpoint.
pub const SURL: &str = "https://pub-ent-usea-01-t.trouter.teams.microsoft.com/v4/f/abc/x1234/";
pub const EP: &str = "ep-1";
pub const CALL_ID: &str = "chain-1";
/// Another meeting's conversation and leg ([`other_call`]).
pub const OTHER_CONV: &str =
    "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv-usea-01.conv.skype.com/conv/c2";
pub const OTHER_LEG: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/cc/legs/l2";

pub fn l(name: &str) -> String {
    format!("{CONV}/{name}/")
}

pub fn leg(name: &str) -> String {
    format!("{LEG}/{name}/")
}

pub fn cb(path: &str) -> String {
    signaling::trouter_callback(SURL, EP, path)
}

pub fn me_mri() -> String {
    format!("8:orgid:{ME_OID}")
}

pub fn me() -> Value {
    json!({
        "id": me_mri(),
        "displayName": "Test User",
        "endpointId": EP,
        "participantId": "part-1",
        "languageId": "en-US",
    })
}

/// A meeting call with every link, as the join response gives them. Call
/// after [`MockServer::start`] (its client goes to the server).
pub fn call() -> OutgoingCall {
    OutgoingCall {
        _open: crate::calling::open_calls::OpenCall::begin(),
        http: crate::auth::token_hosts::http_client(),
        media_descriptions: Some((l("updateMediaDescriptions"), AtomicU64::new(1))),
        leg_move: LegMove::default(),
        call_id: CALL_ID.into(),
        call_tag: "1234".into(),
        tags: MediaTags::default(),
        joined_roster: Vec::new(),
        joined_compliance: Vec::new(),
        reduced_bots: Vec::new(),
        departed_bots: Vec::new(),
        key: crate::calling::call_account::CallKey::for_tests("test-skype"),
        end_url: Some(leg("end")),
        call_leg: Some(leg("callLeg")),
        media: None,
        me: (me(), cb("call/mediaAcknowledgement/")),
        callbacks: (SURL.into(), EP.into()),
        hold_link: Some(leg("hold")),
        resume_link: None,
        transfer_link: Some(leg("transfer")),
        replace_link: Some(leg("replace")),
        answered_by: Some("Callee".into()),
        renegotiation_link: Some(leg("mediaRenegotiation")),
        remote_legs: std::collections::HashMap::new(),
        state_links: (Some(l("publishState")), Some(l("removeState"))),
        hand: None,
        sign_state_id: None,
        state_seq: 0,
        all_participants: Some(l("getAllParticipants")),
        admit_links: (Some(l("admit")), Some(l("admitAll"))),
        remove_link: Some(l("removeParticipant")),
        properties_link: Some(l("updateParticipantProperties")),
        role_link: Some(l("updateParticipantRole")),
        settings_link: Some(l("updateMeetingSettings")),
        notification_link: Some(l("notificationLinks")),
        registered: json!({
            "roster": { "type": "Delta", "rosterUpdate": cb("conversation/rosterUpdate/") },
            "links": {
                "conversationEnd": cb("conversation/conversationEnd/"),
                "conversationUpdate": cb("conversation/conversationUpdate/"),
            },
        }),
        relinked: Relinked::at((SURL.into(), EP.into())),
        leg: {
            use crate::calling::call_links::{Given, Leg};
            let mut l = Leg::new((SURL.into(), EP.into()), Given::placed(false));
            let key = crate::calling::call_account::CallKey::for_tests("test-skype");
            let http = crate::auth::token_hosts::http_client();
            l.at_link(&leg("callLeg"), None, &http, &key);
            l
        },
        conversation: Default::default(),
        group_links: (Some(l("joinMeetingGroup")), Some(l("leaveMeetingGroup"))),
        interpretation: Default::default(),
        capability: Default::default(),
        masking_named: None,
        recorder: Default::default(),
        ai_indicator: false,
        recording_consent: Default::default(),
        meet_now: false,
        meeting_info: None,
        artifacts_link: Some(l("getArtifacts")),
        controller: Some(CONV.into()),
        invite_url: Some("https://teams.microsoft.com/meet/123?p=x".into()),
        mute_link: Some(l("mute")),
        metadata_link: Some(l("updateEndpointMetadata")),
        add_participant_link: Some(l("addParticipant")),
        meeting_states_link: Some(l("updateMeetingStates")),
        event: Default::default(),
        live_state_link: Some(l("updateMeetingLiveState")),
        layout_link: Some(l("setMeetingLayout")),
        layout_seq: 0,
        add_modality_link: Some(l("addParticipantAndModality")),
        content_link: Some(l("addModality")),
        my_content: None,
        joined_content: Default::default(),
        dial_in: None,
        phone_audio: Default::default(),
        call_me: None,
        room_pending: None,
        invited: Vec::new(),
        group_call: false,
        group_message_id: None,
        timers: Default::default(),
        notes: Default::default(),
        notes_organizer: format!("org-oid@{}", crate::test_support::TENANT),
        thread_id: "19:meeting_abc@thread.v2".into(),
        lobby_thread: None,
        unmute_link: Some(l("unmute")),
        updates: Default::default(),
        server_muted: AtomicBool::new(false),
        message_link: Some(l("sendMessage")),
        endpoint_state: Some((l("updateEndpointState"), AtomicU64::new(0))),
        in_lobby: false,
        meeting_started: true,
        leave_link: Some(l("leave")),
        streaming: false,
        stream: None,
        preheated: false,
        joined_details: None,
        join_checks: Default::default(),
        ops: Default::default(),
    }
}

/// Another meeting's call than [`call`]'s: its own id, tag, and links to end
/// or leave it.
pub fn other_call() -> OutgoingCall {
    let mut other = call();
    other.call_id = "chain-2".into();
    other.call_tag = "5678".into();
    other.controller = Some(OTHER_CONV.into());
    other.call_leg = Some(format!("{OTHER_LEG}/callLeg/"));
    other.end_url = Some(format!("{OTHER_LEG}/end/"));
    other.leave_link = Some(format!("{OTHER_CONV}/leave/"));
    other
}
