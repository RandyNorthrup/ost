// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Calling domain's decisions, apart from its Qt glue
//! (backend_calling.rs), so they're unit-tested.

use serde_json::Value;
use teams_cli::calling::webrtc_audio::Reoffer;

/// What the answer to a re-offer of ours does (`reoffer_reply`), from what
/// it changed, whether the call took it and the share that waited for it
/// (`S`: its capture, kept whole to start it).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ReofferStep<S> {
    /// Our screen: start the share that waited; sharing shows on.
    StartShare(S),
    /// Our camera: start it; camera shows on (one that doesn't start counts
    /// as Teams counts a busy camera: `camera_start_failed`).
    StartCamera,
    /// Nothing to start; what the window shows now: (camera, sharing).
    Show(Option<bool>, Option<bool>),
    /// The call didn't take what we asked for: the window says so.
    Refused(&'static str),
    /// Spatial audio's renegotiation (each speaker's own audio asked for or
    /// given up): logged, nothing shown.
    Unmixed { asked: bool, taken: bool },
}

/// [`ReofferStep`] for an answer: `taken` whether the call took the change,
/// `share` the share waiting for it, if any.
pub(crate) fn reoffer_step<S>(reoffer: Reoffer, taken: bool, share: Option<S>) -> ReofferStep<S> {
    match (reoffer, taken, share) {
        (Reoffer::Share(true), true, Some(share)) => ReofferStep::StartShare(share),
        (Reoffer::Share(true), _, _) => ReofferStep::Refused("The call didn't take your screen"),
        (Reoffer::Share(false), _, _) => ReofferStep::Show(None, Some(false)),
        (Reoffer::Camera(true), true, _) => ReofferStep::StartCamera,
        (Reoffer::Camera(true), false, _) => {
            ReofferStep::Refused("The call didn't take your camera")
        }
        (Reoffer::Camera(false), _, _) => ReofferStep::Show(Some(false), None),
        (Reoffer::Unmixed(asked), taken, _) => ReofferStep::Unmixed { asked, taken },
    }
}

/// Whether a re-offer of ours that came to nothing (`failed`, when known)
/// shows sharing off: our screen's, or one not known; not the camera's or
/// spatial audio's (TASK-0906: a refused camera turned Share off).
pub(crate) fn refusal_stops_sharing(failed: Option<Reoffer>) -> bool {
    !matches!(failed, Some(Reoffer::Camera(_) | Reoffer::Unmixed(_)))
}

/// Spatial audio's placements: each tile QML placed ([{id, x, y}]) as
/// (its audio source, x, y), for the people whose source `source_of`
/// knows; tiles without one, or without both coordinates, are left out.
pub(crate) fn spatial_placements(
    tiles: &[Value],
    source_of: impl Fn(&str) -> Option<u32>,
) -> Vec<(u32, f32, f32)> {
    tiles
        .iter()
        .filter_map(|p| {
            let id = p.get("id")?.as_str()?;
            let source = source_of(id)?;
            let num = |k: &str| p.get(k).and_then(Value::as_f64).map(|v| v as f32);
            Some((source, num("x")?, num("y")?))
        })
        .collect()
}

/// Teams' code for a transfer's completion link: the transferred call
/// connected.
pub(crate) const TRANSFER_CONNECTED: u64 = 0;
/// Teams' code for a transfer's completion link: placing the call failed.
pub(crate) const TRANSFER_FAILED: u64 = 500;

/// The call a transfer to us places (Teams' transfer request, a call event
/// naming the target): in our 1:1 chat with the target (`my_oid` ours), with
/// the transferor and its transfer context, which the new call's invitation
/// carries back.
pub(crate) fn transfer_call(
    my_oid: &str,
    request: &teams_cli::calling::incoming::TransferRequest,
) -> (String, teams_cli::calling::signaling::CallExtras) {
    let target_oid = teams_cli::identity::work_object_id(&request.target_mri).unwrap_or_default();
    let chat =
        teams_cli::calling::outgoing::one_to_one_chat_id(my_oid, target_oid).unwrap_or_default();
    let extras = teams_cli::calling::signaling::CallExtras {
        transferor: Some(request.transferor.clone()),
        transfer_context: request.transfer_context.clone(),
        unpark_code: None,
        voicemail: None,
        personal_attendant: false,
    };
    (chat, extras)
}

/// Who the window names for the call we were transferred into: the target
/// the request names, else (Teams' request may not name it) who answered,
/// else nobody.
pub(crate) fn transferred_peer(target_name: &str, answered_by: Option<&str>) -> String {
    Some(target_name)
        .filter(|n| !n.trim().is_empty())
        .or(answered_by)
        .unwrap_or_default()
        .to_string()
}

/// Whether a name looked up for `looked_up` (an MRI) names the call: it's
/// still the call with that person (`peer_id`) and it still has no name
/// (`peer`). A call placed by id alone (a link, a notification, the test
/// harness) starts without one, and the stage then draws "?" (TASK-0821).
pub(crate) fn names_unnamed_peer(peer: &str, peer_id: &str, looked_up: &str) -> bool {
    peer.trim().is_empty() && !looked_up.is_empty() && peer_id.eq_ignore_ascii_case(looked_up)
}

/// Teams Rooms' auto exit for an incoming call (leave when the others
/// have gone): the invitation's meeting details decide when they name the
/// meeting's kind (`invitation_adhoc`); else the call's chat's meeting, by
/// its type ("Adhoc" exits, another stays); else the chat's own rule
/// (`by_chat`, room_mode::auto_exits_when_alone).
pub(crate) fn room_auto_exit(
    by_chat: bool,
    invitation_adhoc: Option<bool>,
    chat_meeting_type: Option<&str>,
) -> bool {
    match (invitation_adhoc, chat_meeting_type) {
        (Some(adhoc), _) => adhoc,
        (None, Some(t)) if !t.is_empty() => t == "Adhoc",
        _ => by_chat,
    }
}

/// When a room call's meeting ends (Teams Rooms' end-of-meeting auto
/// exit): the invitation's end, else the call's chat's meeting's when it
/// names one (not empty, not 0001-01-01's "unset"); "" without either.
pub(crate) fn room_meeting_end(
    invitation_end: Option<String>,
    chat_meeting_end: Option<&str>,
) -> String {
    invitation_end
        .or_else(|| {
            chat_meeting_end
                .filter(|e| !e.is_empty() && !e.starts_with("0001-"))
                .map(str::to_string)
        })
        .unwrap_or_default()
}

/// Whether the room's decision accepts the call by itself, and then with
/// video; None rings on the room's console.
pub(crate) fn room_accepts(decision: &teams_cli::calling::room_mode::Decision) -> Option<bool> {
    match decision {
        teams_cli::calling::room_mode::Decision::Accept { video } => Some(*video),
        teams_cli::calling::room_mode::Decision::Ring(_) => None,
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_refused_camera_leaves_sharing_alone() {
        // TASK-0906: only our screen's re-offer (or one not known) coming to
        // nothing shows sharing off.
        assert!(refusal_stops_sharing(Some(Reoffer::Share(true))));
        assert!(refusal_stops_sharing(Some(Reoffer::Share(false))));
        assert!(refusal_stops_sharing(None));
        assert!(!refusal_stops_sharing(Some(Reoffer::Camera(true))));
        assert!(!refusal_stops_sharing(Some(Reoffer::Camera(false))));
        assert!(!refusal_stops_sharing(Some(Reoffer::Unmixed(true))));
    }

    #[test]
    fn a_looked_up_name_fills_in_only_the_same_unnamed_call() {
        let them = "8:orgid:9edcc62f-2f4b-4f55-bbf9-02c7cbaadbb5";
        // Placed by id alone: the name comes in once looked up (MRIs
        // compare without case).
        assert!(names_unnamed_peer("", them, them));
        assert!(names_unnamed_peer(" ", &them.to_uppercase(), them));
        // Named meanwhile (the chat's title, the person who answered): kept.
        assert!(!names_unnamed_peer("OST Test 2", them, them));
        // Another call by now, or none: not this name.
        assert!(!names_unnamed_peer("", "8:orgid:someone-else", them));
        assert!(!names_unnamed_peer("", "", them));
        assert!(!names_unnamed_peer("", "", ""));
    }

    #[test]
    fn a_room_calls_auto_exit_goes_by_the_invitation_then_the_chats_meeting_then_the_chat() {
        // The invitation's meeting kind decides, whatever the chat says.
        assert!(room_auto_exit(false, Some(true), Some("Scheduled")));
        assert!(!room_auto_exit(true, Some(false), Some("Adhoc")));
        // Without it, the chat's meeting's type: only "Adhoc" exits.
        assert!(room_auto_exit(false, None, Some("Adhoc")));
        assert!(!room_auto_exit(true, None, Some("Scheduled")));
        // No meeting type (or an empty one): the chat's own rule.
        assert!(room_auto_exit(true, None, Some("")));
        assert!(!room_auto_exit(false, None, None));
        assert!(room_auto_exit(true, None, None));
    }

    #[test]
    fn a_room_calls_meeting_end_is_the_invitations_else_the_chats_named_one() {
        assert_eq!(
            room_meeting_end(
                Some("2026-12-15T10:00:00Z".into()),
                Some("2026-12-15T11:00:00Z")
            ),
            "2026-12-15T10:00:00Z"
        );
        assert_eq!(
            room_meeting_end(None, Some("2026-12-15T11:00:00Z")),
            "2026-12-15T11:00:00Z"
        );
        // The chat's "unset" (0001-01-01) and empty ends name none.
        assert_eq!(room_meeting_end(None, Some("0001-01-01T00:00:00Z")), "");
        assert_eq!(room_meeting_end(None, Some("")), "");
        assert_eq!(room_meeting_end(None, None), "");
    }

    #[test]
    fn a_room_accepts_with_or_without_video_or_rings() {
        use teams_cli::calling::room_mode::Decision;
        assert_eq!(room_accepts(&Decision::Accept { video: true }), Some(true));
        assert_eq!(
            room_accepts(&Decision::Accept { video: false }),
            Some(false)
        );
        assert_eq!(room_accepts(&Decision::Ring("Timed_out")), None);
    }

    #[test]
    fn a_reoffers_answer_starts_what_the_call_took_and_shows_the_rest() {
        use ReofferStep::*;
        // Our screen: the share that waited starts only when the call took
        // it; without one waiting, or not taken, it's refused.
        assert_eq!(
            reoffer_step(Reoffer::Share(true), true, Some(7)),
            StartShare(7)
        );
        let screen = Refused("The call didn't take your screen");
        assert_eq!(reoffer_step(Reoffer::Share(true), true, None::<u8>), screen);
        assert_eq!(reoffer_step(Reoffer::Share(true), false, Some(7)), screen);
        // Sharing off shows off, taken or not (a share waiting is let go).
        assert_eq!(
            reoffer_step(Reoffer::Share(false), false, Some(7)),
            Show(None, Some(false))
        );
        assert_eq!(
            reoffer_step(Reoffer::Share(false), true, None::<u8>),
            Show(None, Some(false))
        );
        // Our camera: started only when taken; off shows off.
        assert_eq!(
            reoffer_step(Reoffer::Camera(true), true, Some(7)),
            StartCamera
        );
        assert_eq!(
            reoffer_step(Reoffer::Camera(true), false, None::<u8>),
            Refused("The call didn't take your camera")
        );
        assert_eq!(
            reoffer_step(Reoffer::Camera(false), false, None::<u8>),
            Show(Some(false), None)
        );
        // Spatial audio: as asked and taken, nothing started.
        assert_eq!(
            reoffer_step(Reoffer::Unmixed(true), false, Some(7)),
            Unmixed {
                asked: true,
                taken: false
            }
        );
        assert_eq!(
            reoffer_step(Reoffer::Unmixed(false), true, None::<u8>),
            Unmixed {
                asked: false,
                taken: true
            }
        );
    }
    use serde_json::json;

    #[test]
    fn placements_need_a_source_and_both_coordinates() {
        let tiles = [
            json!({"id": "8:orgid:a", "x": -0.5, "y": 0.25}),
            json!({"id": "8:orgid:b", "x": 0.5}),
            json!({"id": "8:orgid:c", "x": 0.0, "y": 0.0}),
            json!({"x": 1.0, "y": 1.0}),
        ];
        let source = |id: &str| match id {
            "8:orgid:a" => Some(7),
            "8:orgid:b" => Some(8),
            _ => None,
        };
        assert_eq!(spatial_placements(&tiles, source), [(7, -0.5, 0.25)]);
        assert!(spatial_placements(&[], source).is_empty());
    }

    fn request(target: &str, name: &str) -> teams_cli::calling::incoming::TransferRequest {
        teams_cli::calling::incoming::TransferRequest {
            target_mri: target.into(),
            target_name: name.into(),
            transferor: json!({"details": {"id": "8:orgid:t"}, "authorizationToken": "tok"}),
            transfer_context: Some(json!({"replaces": "call-1"})),
            park_type: None,
            acceptance_link: None,
            completion_link: None,
        }
    }

    #[test]
    fn a_transfer_calls_the_target_in_our_chat_with_the_transferor() {
        let me = "11111111-2222-3333-4444-555555555555";
        let target = "66666666-7777-8888-9999-000000000000";
        let (chat, extras) = transfer_call(me, &request(&format!("8:orgid:{target}"), "Ann"));
        assert_eq!(
            chat,
            teams_cli::calling::outgoing::one_to_one_chat_id(me, target).unwrap()
        );
        assert_eq!(
            extras.transferor,
            Some(json!({"details": {"id": "8:orgid:t"}, "authorizationToken": "tok"}))
        );
        assert_eq!(extras.transfer_context, Some(json!({"replaces": "call-1"})));
        assert!(extras.unpark_code.is_none() && extras.voicemail.is_none());
        assert!(!extras.personal_attendant);
        // A target that isn't a work account (a phone number): no chat.
        let (chat, _) = transfer_call(me, &request("4:+15551234567", ""));
        assert_eq!(chat, "");
    }

    #[test]
    fn the_transferred_call_is_named_for_its_target_else_who_answered() {
        assert_eq!(transferred_peer("Ann Lee", Some("Bob")), "Ann Lee");
        assert_eq!(transferred_peer("  ", Some("Bob")), "Bob");
        assert_eq!(transferred_peer("", None), "");
        assert_eq!((TRANSFER_CONNECTED, TRANSFER_FAILED), (0, 500));
    }
}
