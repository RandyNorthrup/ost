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
    /// The call takes our screen, but the share that waited is gone (our
    /// hold ended it, TASK-1220): nothing starts, sharing shows off, and
    /// the call is told, or its sharing line stays open with nothing on it.
    ShareGone,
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
        (Reoffer::Share(true), true, None) => ReofferStep::ShareGone,
        (Reoffer::Share(true), false, _) => {
            ReofferStep::Refused("The call didn't take your screen")
        }
        (Reoffer::Share(false), _, _) => ReofferStep::Show(None, Some(false)),
        (Reoffer::Camera(true), true, _) => ReofferStep::StartCamera,
        (Reoffer::Camera(true), false, _) => {
            ReofferStep::Refused("The call didn't take your camera")
        }
        (Reoffer::Camera(false), _, _) => ReofferStep::Show(Some(false), None),
        (Reoffer::Unmixed(asked), taken, _) => ReofferStep::Unmixed { asked, taken },
    }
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

/// The meeting a join link names, as the lobby's switch and the call in
/// the lobby are compared: its thread and message when the link has them,
/// else the link itself (a meeting ID's link, its thread not known yet).
pub(crate) fn lobby_key(join_url: &str) -> String {
    match teams_cli::calling::outgoing::MeetingLink::parse_join(join_url) {
        Some(l) if !l.thread_id.is_empty() => format!("{}/{}", l.thread_id, l.message_id),
        _ => join_url.trim().to_string(),
    }
}

/// What the lobby's mic switch does to the call.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum LobbyMic {
    /// No call is in this meeting's lobby (another pre-join's switch, a
    /// call already let in, none at all): nothing; the switch is the next
    /// join's.
    NotThisCall,
    /// The call in the lobby already has that mute.
    AsIs,
    /// The call in the lobby mutes (true) or unmutes (false) now, as a
    /// click in the window does, with its checks.
    Set(bool),
}

/// Whether the switch's meeting `switch` is the call's: one of its keys
/// (as it was joined, as its link reads now).
pub(crate) fn same_lobby_meeting(switch: &str, call: &[&str]) -> bool {
    !switch.is_empty() && call.contains(&switch)
}

/// What the admission tells the meeting of our mute: as it is, on or off,
/// whatever changed it in the lobby (TASK-1131, TASK-1320). Not an open mic
/// while the meeting has us muted (`server_muted`): that would ask the
/// meeting to unmute us, which only a click does.
pub(crate) fn admission_tell(muted: bool, server_muted: bool) -> Option<bool> {
    (muted || !server_muted).then_some(muted)
}

/// [`LobbyMic`] for the lobby's switch of the meeting `switch` set to
/// `muted`, with the call (`call_state`, its meeting's keys `call`, the
/// mute it has or is about to have: `current`).
pub(crate) fn lobby_mic_step(
    call_state: &str,
    switch: &str,
    call: &[&str],
    current: bool,
    muted: bool,
) -> LobbyMic {
    if call_state != "lobby" || !same_lobby_meeting(switch, call) {
        LobbyMic::NotThisCall
    } else if current == muted {
        LobbyMic::AsIs
    } else {
        LobbyMic::Set(muted)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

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
    fn a_reoffers_answer_starts_what_the_call_took_and_shows_the_rest() {
        use ReofferStep::*;
        // Our screen: the share that waited starts only when the call took
        // it; not taken, it's refused. Taken with none waiting any more (our
        // hold ended it), nothing starts and the call is told.
        assert_eq!(
            reoffer_step(Reoffer::Share(true), true, Some(7)),
            StartShare(7)
        );
        let screen = Refused("The call didn't take your screen");
        assert_eq!(
            reoffer_step(Reoffer::Share(true), true, None::<u8>),
            ShareGone
        );
        assert_eq!(reoffer_step(Reoffer::Share(true), false, Some(7)), screen);
        assert_eq!(
            reoffer_step(Reoffer::Share(true), false, None::<u8>),
            screen
        );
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

    /// Codex on #979 (0.6.6): the lobby's mic switch is the call's at once,
    /// only for the call in that meeting's lobby; it went nowhere before
    /// (the call started with the join's mic and the admission no longer
    /// looked). `current` follows what the switch last asked, as
    /// lobby_mic_asked does.
    #[test]
    fn the_lobby_mic_switch_is_the_lobby_calls_at_once_and_only_its() {
        use LobbyMic::{AsIs, NotThisCall, Set};
        let a = lobby_key(
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_YTZlMzU2NjQtMjA2Yy00OGI3LTllYzMtMmM3OWM4NjNlMzkz%40thread.v2/0",
        );
        let b = lobby_key(
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_ZmFrZW1lZXRpbmdiYmJiYmJiYmJiYmJiYmJiYmJiYmJi%40thread.v2/0",
        );
        assert_ne!(a, b);
        // A meeting ID's link (its thread not known yet): the link itself.
        let code = lobby_key("https://teams.microsoft.com/meet/27717937843796?p=Ab3dEf");
        assert_eq!(
            code,
            "https://teams.microsoft.com/meet/27717937843796?p=Ab3dEf"
        );
        assert_eq!(
            lobby_mic_step("lobby", &code, &[&code], true, false),
            Set(false)
        );

        // Off at the join, on in the lobby: unmuted now, before admission.
        assert_eq!(lobby_mic_step("lobby", &a, &[&a], true, false), Set(false));
        // On at the join, off in the lobby: muted now, before admission.
        assert_eq!(lobby_mic_step("lobby", &a, &[&a], false, true), Set(true));
        // On, off, on again: each change is set, from what was asked last.
        let mut current = false;
        for (want, step) in [(true, Set(true)), (false, Set(false)), (false, AsIs)] {
            assert_eq!(
                lobby_mic_step("lobby", &a, &[&a], current, want),
                step,
                "{want}"
            );
            if let Set(m) = step {
                current = m;
            }
        }
        assert!(!current);
        // Another pre-join's switch while A waits in its lobby: A is left
        // alone (the switch is B's join's).
        assert_eq!(lobby_mic_step("lobby", &b, &[&a], false, true), NotThisCall);
        // Once let in, or with no call, or still connecting: not the
        // lobby's switch any more (the window's mute is the call's).
        for state in ["connected", "connecting", "", "ended", "ringing"] {
            assert_eq!(
                lobby_mic_step(state, &a, &[&a], false, true),
                NotThisCall,
                "{state}"
            );
        }
        assert_eq!(lobby_mic_step("lobby", "", &[""], false, true), NotThisCall);
        // Joined by a meeting ID: the call's link may read as its chat's
        // once that is known, while the lobby's screen keeps the ID's link.
        // The join's own key still counts (and the new one too: a screen
        // made after the rewrite takes the call's link as it reads then).
        assert_eq!(
            lobby_mic_step("lobby", &code, &[&code, &a], false, true),
            Set(true)
        );
        assert_eq!(
            lobby_mic_step("lobby", &a, &[&code, &a], false, true),
            Set(true)
        );
        assert_eq!(
            lobby_mic_step("lobby", &b, &[&code, &a], false, true),
            NotThisCall
        );
        assert!(!same_lobby_meeting("", &["", &a]));
        // An unmute the meeting must allow first is asked, as a click in the
        // window is (the switch takes the click's own path, mute_to): it
        // opens nothing a click wouldn't.
        let route = super::super::mute_route(false, Some(true), None);
        assert!(route.ask && !route.outgoing);
    }

    // TASK-1131 told a muted join again at its admission. TASK-1320: the
    // mute is told as it is, unmuted too, whatever changed it in the lobby
    // (its switch, a shortcut, a Yes to the recording question), else the
    // others could keep the lobby's. An open mic isn't told while the
    // meeting has us muted: that request asks it to unmute us.
    #[test]
    fn the_admission_tells_the_mute_as_it_is() {
        assert_eq!(admission_tell(true, false), Some(true));
        assert_eq!(admission_tell(false, false), Some(false));
        assert_eq!(admission_tell(true, true), Some(true));
        assert_eq!(admission_tell(false, true), None);
        // The call's own two, asked where it is let in.
        let backend = include_str!("backend.rs");
        let admitted = &backend[backend
            .find("call.admit_from_lobby(&update);\n                // The meeting's own facts")
            .unwrap()..];
        let admitted = &admitted[..admitted.find("            _ => None,").unwrap()];
        assert!(
            admitted.contains("admission_tell(call.is_muted(), call.is_server_muted())")
                && admitted.contains("call.publish_mute_request(muted)"),
            "{admitted}"
        );
    }

    // Wherever OST wants the mic shut it mutes (`mute_mic`), whatever the
    // window shows: an unmute may be on its way, or wait for the meeting.
    // "Turn it over if it shows on" skipped the mute then.
    #[test]
    fn a_mute_never_asks_what_the_window_shows() {
        let calling = include_str!("backend_calling.rs");
        let backend = include_str!("backend.rs");
        let part = |src: &'static str, from: &str, to: &str| {
            let at = src.find(from).unwrap_or_else(|| panic!("no {from}"));
            &src[at..at + src[at..].find(to).unwrap_or_else(|| panic!("no {to}"))]
        };
        let mut sometimes = Vec::new();
        for (place, text, mutes) in [
            (
                "the screen's lock",
                part(backend, "\npub fn machine_lock_changed(", "\n}\n"),
                "        }\n        this.as_mut().mute_mic();",
            ),
            (
                "the phone that joined",
                part(backend, "\"call me: the phone joined\"", "use_no_audio();"),
                "if connected {\n                    this.as_mut().mute_mic();",
            ),
            (
                "a room's remote",
                part(calling, "    pub fn room_remote_set_muted(", "\n    }\n"),
                "if mute {\n            self.mute_mic();",
            ),
            (
                "a room's remote where it shows muted",
                part(
                    include_str!("room_remote.rs"),
                    "\nasync fn run_command(",
                    "match act? {",
                ),
                "matches!(act, Err((\"STATE_ALREADY_SET\", _))) {\n        on_qt(|this| \
                 this.room_remote_set_muted(true)).await;",
            ),
            (
                "a headset",
                part(
                    calling,
                    "Action::SetMuted(muted) => {",
                    "headset_prejoin_mute(",
                ),
                "if muted {\n                        self.mute_mic();",
            ),
            (
                "a join with the mic off",
                part(
                    include_str!("../qml/Main.qml"),
                    "window.muteOnJoin) {",
                    "window.speakerOffOnJoin) {",
                ),
                "callBackend.muteMic()",
            ),
        ] {
            if !text.contains(mutes) {
                sometimes.push(place);
            }
        }
        assert!(sometimes.is_empty(), "mute only sometimes: {sometimes:?}");
        // A hands-free headset's own gain at zero is its mute, but not the
        // zero OST set for the call's: nobody pressed then.
        let gain = part(
            include_str!("backend_qobject.rs"),
            "teams_cli::calling::hfp::start(Box::new(",
            "Action::SetMuted(",
        );
        let ours = gain
            .find("if muted && teams_cli::calling::hfp::zeroed_by_ost(&mic) {\n                return;")
            .expect("OST's own zero comes back as a press");
        assert!(ours < gain.find("CALL.queue(").unwrap());
    }

    // And no "mute if the window shows the mic on" is left anywhere (the
    // harness's own steps aside).
    #[test]
    fn no_mute_waits_for_the_window_to_show_the_mic_on() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut turns = 0;
        for dir in ["src", "qml"] {
            for f in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
                let name = f.file_name().to_string_lossy().to_string();
                if name.starts_with("Harness") || !(name.ends_with(".rs") || name.ends_with(".qml"))
                {
                    continue;
                }
                let src = std::fs::read_to_string(f.path()).unwrap();
                for call in ["toggle_mute()", "toggleMute()"] {
                    for (at, _) in src.match_indices(call) {
                        turns += 1;
                        let from = src[..at].rfind([';', '}']).map_or(0, |i| i + 1);
                        let step = &src[from..at];
                        for shown in ["call_muted()", "callMuted", "win.muted"] {
                            let asks = step.find("if ").is_some_and(|i| {
                                let test = &step[i..];
                                let turned = test.find(shown).is_some_and(|m| {
                                    let at = test[..m].rfind([' ', '(']).map_or(0, |s| s + 1);
                                    test[at..m].starts_with('!')
                                });
                                turned || test.contains(&format!("{shown} != "))
                            });
                            assert!(
                                !asks,
                                "{name}: mutes only if the window shows it on: {step}"
                            );
                        }
                    }
                }
            }
        }
        assert!(turns >= 8, "only {turns} turns of the mic seen");
    }

    // The lobby's switch takes a click's own work (recording consent, the
    // meeting's say, "Don't use audio" kept shut are mute_to's) and sets no
    // call's mic by itself; it is kept as the join's mic (a Rejoin starts
    // with it), which the admission doesn't toggle a second time; a
    // pre-join's join still stores its mic for the join only.
    #[test]
    fn the_lobby_mic_switch_goes_the_way_a_click_does_and_only_once() {
        let calling = include_str!("backend_calling.rs");
        let start = calling.find("    pub fn lobby_mic(").unwrap();
        let body = &calling[start..];
        let body = &body[..body.find("\n    }\n").unwrap()];
        assert!(body.contains("self.mute_to(m)"), "{body}");
        assert!(
            !body.contains("set_muted(") && !body.contains("JOIN_MUTED"),
            "{body}"
        );
        let toggle = &calling[calling.find("    pub fn toggle_mute(").unwrap()..];
        assert!(toggle[..toggle.find("\n    }\n").unwrap()].contains("self.mute_to(muted)"));
        let set_join = &calling[calling.find("    pub fn set_join_muted(").unwrap()..];
        let set_join = &set_join[..set_join.find("\n    }\n").unwrap()];
        assert!(!set_join.contains("mute_to") && !set_join.contains("toggle_mute"));

        // A mute click's task sets nothing once a newer click is numbered,
        // checked with the slot held (the runtime may hand the slot to an
        // older task after a newer one: on, off, on landing as off).
        let mute_to = &calling[calling.find("    fn mute_to(").unwrap()..];
        let mute_to = &mute_to[..mute_to.find("\n    }\n").unwrap()];
        let lock = mute_to
            .find("let slot = call_slot().lock().await;")
            .unwrap();
        let stands = mute_to
            .find("if !mute_turn_stands(turn, MUTE_TURNS.load(Ordering::SeqCst)) {")
            .expect("mute_to checks its turn");
        let first_set = mute_to.find("call.set_muted(muted)").unwrap();
        assert!(lock < stands && stands < first_set);
        assert!(mute_to.contains("let turn = MUTE_TURNS.fetch_add(1, Ordering::SeqCst) + 1;"));

        let main = include_str!("../qml/Main.qml");
        // The lobby's screen is the waiting call's even for a join that
        // never went through it (a room's Join, a cast): on entering the
        // lobby it takes the call's join and its mute, which no switch
        // counts as a click.
        for handler in [
            "onLobbyChanged: if (lobby) {",
            "Component.onCompleted: if (lobby) {",
        ] {
            let line = main.lines().find(|l| l.contains(handler)).unwrap();
            assert!(line.contains("window.lobbyEntered(preJoinSelf)"), "{line}");
        }
        let entered = &main[main.find("function lobbyEntered(p)").unwrap()..];
        let entered = &entered[..entered.find("\n    }\n").unwrap()];
        assert!(entered.contains("lobbyScreenTakesCall(p)"), "{entered}");
        let take = &main[main.find("function lobbyScreenTakesCall(p)").unwrap()..];
        let take = &take[..take.find("\n    }\n").unwrap()];
        assert!(
            take.contains("window.calls.isLobbyJoin(p.joinUrl)"),
            "{take}"
        );
        assert!(take.contains("p.joinUrl = j.url"), "{take}");
        assert!(take.contains("p.micOn = !window.calls.callMuted"), "{take}");
        let line = main
            .lines()
            .find(|l| l.contains("onMicOnChanged: if (lobby"))
            .unwrap();
        // The switch is kept as the join's mic too: a Rejoin (nobody let
        // us in) starts with it, and an off isn't lost there.
        assert!(
            line.contains("window.lobbyMicSwitched(preJoinSelf)"),
            "{line}"
        );
        let switched = &main[main.find("function lobbyMicSwitched(p)").unwrap()..];
        let switched = &switched[..switched.find("\n    }\n").unwrap()];
        assert!(
            switched.contains(
                "if (!lobbyMicTaking && window.calls.lobbyMic(p.joinUrl, !p.micOn)) window.muteOnJoin = !p.micOn"
            ),
            "{switched}"
        );
        // The admission mutes whatever the call shows; a switch turned on in
        // the lobby has cleared `muteOnJoin` (above).
        let admitted = &main[main
            .find(r#"if (callBackend.callState === "connected" && window.muteOnJoin) {"#)
            .unwrap()..];
        let admitted = &admitted[..admitted.find("\n            }\n").unwrap()];
        assert!(admitted.contains("callBackend.muteMic()"), "{admitted}");
    }

    // Codex on #981: a call that takes over (a transfer's new call, a
    // replacement's answer, one answered by joining its group chat's call)
    // starts with the old call's mic as it was shut there (`mic_shut`: your
    // mute, "Don't use audio", a hold of ours), answered and placed alike;
    // never your mute alone, which let "Don't use audio" on an SDES call (and
    // on any call before) open the new call's mic by itself. A hold counts
    // only when no merge or consult of ours holds the call.
    #[test]
    fn a_call_taking_over_starts_with_the_old_calls_mic_shut() {
        let backend = include_str!("backend.rs");
        let shown = &backend[backend.find("    fn shown_mute(&self) -> bool {").unwrap()..];
        let shown = &shown[..shown.find("\n    }\n").unwrap()];
        assert!(
            shown.contains("let hold = self.own_hold_counts();"),
            "a transfer: whether a hold counts: {shown}"
        );
        assert!(
            shown.contains("self.active.as_ref().map(|c| c.mic_shut(hold))"),
            "a transfer from an answered call: {shown}"
        );
        assert!(
            shown.contains("self.outgoing.as_ref().map(|c| c.mic_shut(hold))"),
            "a transfer from a placed call: {shown}"
        );
        // A replacement the same way, read before the old call is taken out.
        let logic = include_str!("call_replacement_logic.rs");
        let carry = logic
            .find("    let start_muted = slot.shown_mute();")
            .expect("a replacement's answer: the old call's mic");
        assert!(carry < logic.find("slot.active.take()").unwrap());
        assert!(carry < logic.find("slot.outgoing.take()").unwrap());
        assert!(
            logic[carry..].contains("slot.replacement_muted = start_muted.then("),
            "a replacement's answer isn't muted as the call it replaces"
        );
        let own = &backend[backend
            .find("    fn own_hold_counts(&self) -> bool {")
            .unwrap()..];
        let own = &own[..own.find("\n    }\n").unwrap()];
        assert!(
            own.contains("self.merging.is_none() && self.consult.is_none()"),
            "a hold for our own merge or consult counted: {own}"
        );
        // The transfer's new call takes it from its first frame and again at
        // the hand-over.
        let calling = include_str!("backend_calling.rs");
        let take = &calling[calling.find("pub(super) async fn take_transfer(").unwrap()..];
        assert!(
            include_str!("call_transfer_logic.rs")
                .contains("let mute = begin_mute(slot.shown_mute());")
        );
        assert!(take.contains("transfer_mute(slot.shown_mute(), mute.load(Ordering::SeqCst))"));
        assert!(backend.contains(
            "let muted = transfer_mute(self.shown_mute(), starting.load(Ordering::SeqCst));"
        ));
        // A replacement answered by joining its group chat's call.
        let group = &calling[calling
            .find("    pub(super) fn start_group_call_as(")
            .unwrap()..];
        let group = &group[..group.find("\n    }\n").unwrap()];
        assert!(
            group.contains(
                "JOIN_MUTED.load(Ordering::SeqCst) || REPLACEMENT_START_MUTED.load(Ordering::SeqCst)"
            ),
            "a replacement joined as its group chat's call"
        );
    }
}
