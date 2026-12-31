// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Start and stop of a recording or transcript (recorder_press_logic.rs)
//! pressed in a meeting whose recorder isn't in it yet, against the engine's
//! test server: whatever the window shows by the time the recorder is there,
//! only the meeting pressed gets the request, and at most once.

use super::*;
use call_waiting::{Held, held_event, restore_in_slot};
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use teams_cli::calling::recorder::RECORDER_BOT_MRI;
use teams_cli::test_support::{MockServer, signed_in_config};

const FIRST: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/one/oncommand/";
const OTHER: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/two/oncommand/";
const STARTS: [Command; 2] = [
    Command::StartRecording { audio_only: false },
    Command::StartTranscription,
];

type Sent = tokio::task::JoinHandle<Option<anyhow::Result<()>>>;

/// `test` on a runtime of its own, with the one call slot to itself: the
/// meeting pressed (chain-1, tag 1234) shown in it, without a recorder.
fn in_a_meeting<T: std::future::Future<Output = ()>>(test: impl FnOnce(Arc<MockServer>) -> T) {
    let _serial = CALL_SLOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let server = Arc::new(MockServer::start());
    server.mint_tokens();
    server.sign_in_with(signed_in_config());
    server.json("POST", &test_call::l("addParticipant"), 200, json!({}));
    for url in [FIRST, OTHER] {
        server.json("POST", url, 200, json!({ "CorrelationId": "c" }));
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        shown(CallSlot {
            outgoing: Some(test_call::call()),
            ..Default::default()
        })
        .await;
        test(server).await;
        shown(CallSlot::default()).await;
    });
}

async fn shown(slot: CallSlot) {
    *call_slot().lock().await = slot;
}

/// The roster naming the recorder, at `url`, doing nothing yet or running a
/// transcript.
fn roster(url: &str, transcript: bool) -> serde_json::Value {
    let state = if transcript { "Active" } else { "Inactive" };
    json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
        RECORDER_BOT_MRI: { "state": "active", "version": 5, "endpoints": { "e1": {
            "endpointMetadata": {
                "commandUrl": format!("{url}1"),
                "processingModes": { "realTimeTranscript": { "state": state, "userId": "8:orgid:x" } },
            },
        } } },
    } } })
}

/// Another meeting, its recorder in it already.
fn other() -> OutgoingCall {
    let mut call = test_call::other_call();
    call.apply_processing(&roster(OTHER, false));
    assert!(call.has_recorder());
    call
}

async fn recorder_joins_the_meeting_shown(transcript: bool) {
    let mut slot = call_slot().lock().await;
    let call = slot.outgoing.as_mut().expect("a meeting is shown");
    call.apply_processing(&roster(FIRST, transcript));
    assert!(call.has_recorder());
}

/// Press one of the recorder's commands in the call shown.
async fn note(command: Command) -> RecorderPress {
    let ids = CallIds::of(&*call_slot().lock().await);
    RecorderPress::note(Pressed::now(&ids), command)
}

async fn press(command: Command) -> Sent {
    tokio::spawn(note(command).await.send("Ann".into(), "en-us".into()))
}

/// A start waiting for the recorder, which was invited.
async fn waiting(server: &MockServer, command: Command) -> Sent {
    let sent = press(command).await;
    let link = test_call::l("addParticipant");
    for _ in 0..200 {
        if server.requests_to(&link).len() == 1 {
            return sent;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the recorder wasn't invited");
}

/// What the recorder at `url` was asked for: ["start", "stop"].
fn asked(server: &MockServer, url: &str) -> Vec<String> {
    let action = |r: &teams_cli::test_support::Request| r.json()["action"].to_string();
    let all = server.requests_to(url);
    all.iter()
        .map(|r| action(r).trim_matches('"').to_string())
        .collect()
}

/// Nothing at all went to the other meeting: no command to its recorder, no
/// request in its name (a mute, a consent, an invitation).
fn nothing_to_the_other(server: &MockServer) {
    assert_eq!(asked(server, OTHER), [""; 0], "its recorder was asked");
    for r in server.requests() {
        let chain = r.header("x-microsoft-skype-chain-id");
        assert_ne!(chain, Some("chain-2"), "asked of it: {}", r.url);
    }
}

/// Whether the window, showing the slot's call, would tell of a press that
/// failed.
async fn told_of(pressed: &Pressed) -> bool {
    pressed.is_windows(&CallIds::of(&*call_slot().lock().await))
}

/// Pressed and nothing changed: the recorder is invited, and asked once.
#[test]
fn a_start_goes_to_its_meeting_once_the_recorder_is_there() {
    for start in STARTS {
        in_a_meeting(|server| async move {
            let sent = waiting(&server, start).await;
            assert_eq!(asked(&server, FIRST), [""; 0], "sent too early");
            recorder_joins_the_meeting_shown(false).await;
            assert!(matches!(sent.await.unwrap(), Some(Ok(()))));
            assert_eq!(asked(&server, FIRST), ["start"]);
            assert_eq!(server.requests_to(&test_call::l("addParticipant")).len(), 1);
        });
    }
}

/// The meeting ended while its recorder was awaited, and one on hold comes
/// back, its own recorder in it: it isn't asked for anything, and nothing is
/// told in its window, neither a start nor that one failed.
#[test]
fn the_meeting_coming_back_is_not_recorded_for_one_that_ended() {
    for start in STARTS {
        in_a_meeting(|server| async move {
            let mut slot = CallSlot {
                outgoing: Some(other()),
                ..Default::default()
            };
            Held::hold_shown_for_tests(&mut slot);
            slot.outgoing = Some(test_call::call());
            shown(slot).await;
            let pressed = Pressed::now(&CallIds::of(&*call_slot().lock().await));

            let sent = waiting(&server, start).await;
            {
                let mut slot = call_slot().lock().await;
                assert!(slot.outgoing.take().is_some());
                assert!(restore_in_slot(&mut slot), "one was on hold");
            }
            // (Neither sent nor failed: nothing for any window.)
            assert!(sent.await.unwrap().is_none(), "sent, or told as failed");
            assert!(!told_of(&pressed).await, "told in the other's window");
            assert_eq!(asked(&server, FIRST), [""; 0]);
            nothing_to_the_other(&server);
            let slot = call_slot().lock().await;
            let back = slot.outgoing.as_ref().expect("it's back");
            assert_eq!(back.call_id(), "chain-2");
            assert_eq!(back.processing(), Default::default());
        });
    }
}

/// Put on hold for another meeting meanwhile, the one pressed is asked, once,
/// when its recorder is there; the one shown isn't, nor are its recording
/// question and its mic touched.
#[test]
fn a_meeting_on_hold_gets_the_start_pressed_in_it() {
    for start in STARTS {
        in_a_meeting(|server| async move {
            let sent = waiting(&server, start).await;
            let before = {
                let mut slot = call_slot().lock().await;
                Held::hold_shown_for_tests(&mut slot);
                let shown = other();
                let before = format!("{:?}", (shown.recording_consent(), shown.is_muted()));
                slot.outgoing = Some(shown);
                before
            };
            // (As the held meeting's own roster update brings it.)
            assert!(held_event(&roster(FIRST, false).to_string(), Some("1234")).await);
            assert!(matches!(sent.await.unwrap(), Some(Ok(()))));
            assert_eq!(asked(&server, FIRST), ["start"]);
            nothing_to_the_other(&server);
            let slot = call_slot().lock().await;
            let now = slot.outgoing.as_ref().expect("still shown");
            assert_eq!(now.call_id(), "chain-2");
            assert_eq!(
                format!("{:?}", (now.recording_consent(), now.is_muted())),
                before
            );
        });
    }
}

/// The same meeting left and joined again within the wait: the press was for
/// the call left, so the new one, its recorder there, isn't asked.
#[test]
fn a_press_is_not_carried_over_to_the_meeting_joined_again() {
    for start in STARTS {
        in_a_meeting(|server| async move {
            let sent = waiting(&server, start).await;
            let mut again = test_call::call();
            again.apply_processing(&roster(FIRST, false));
            shown(CallSlot {
                outgoing: Some(again),
                ..Default::default()
            })
            .await;
            assert!(sent.await.unwrap().is_none());
            assert_eq!(asked(&server, FIRST), [""; 0]);
        });
    }
}

/// Stop pressed while the start still waits takes it back: once the recorder
/// is there neither is sent, as nothing runs.
#[test]
fn a_stop_takes_back_a_start_still_waiting() {
    for (start, stop) in [
        (STARTS[0], Command::StopRecording),
        (STARTS[1], Command::StopTranscription),
        (STARTS[1], Command::StopRecording),
    ] {
        in_a_meeting(|server| async move {
            let sent = waiting(&server, start).await;
            let stopped = press(stop).await;
            recorder_joins_the_meeting_shown(false).await;
            assert!(sent.await.unwrap().is_none(), "{start:?} was sent");
            assert!(stopped.await.unwrap().is_none(), "nothing to stop");
            assert_eq!(asked(&server, FIRST), [""; 0]);
        });
    }
}

/// Somebody else's transcript runs already: the Stop still ends it, and the
/// start it took back, not sent yet, never is.
#[test]
fn a_stop_that_took_back_a_start_ends_what_runs() {
    in_a_meeting(|server| async move {
        recorder_joins_the_meeting_shown(true).await;
        let start = note(STARTS[0]).await;
        let stop = note(Command::StopRecording).await;
        assert!(start.send("Ann".into(), "en-us".into()).await.is_none());
        let stopped = stop.send("Ann".into(), "en-us".into()).await;
        assert!(matches!(stopped, Some(Ok(()))));
        assert_eq!(asked(&server, FIRST), ["stop"]);
    });
}

/// A Stop that isn't for all the start begins (the transcript only, of a
/// recording with one) goes after it, never before.
#[test]
fn a_stop_never_overtakes_the_start_before_it() {
    in_a_meeting(|server| async move {
        recorder_joins_the_meeting_shown(false).await;
        let start = note(STARTS[0]).await;
        // (Pressed after it, and first to have its turn.)
        let stopped = press(Command::StopTranscription).await;
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        assert_eq!(asked(&server, FIRST), [""; 0], "the stop went first");
        let sent = start.send("Ann".into(), "en-us".into()).await;
        assert!(matches!(sent, Some(Ok(()))));
        assert!(matches!(stopped.await.unwrap(), Some(Ok(()))));
        assert_eq!(asked(&server, FIRST), ["start", "stop"]);
    });
}

/// A Stop is for its own call: a start waiting in another isn't taken back.
#[test]
fn a_stop_leaves_the_start_of_another_call() {
    in_a_meeting(|server| async move {
        let sent = waiting(&server, STARTS[0]).await;
        {
            let mut slot = call_slot().lock().await;
            Held::hold_shown_for_tests(&mut slot);
            slot.outgoing = Some(other());
        }
        let stopped = press(Command::StopRecording).await;
        assert!(matches!(stopped.await.unwrap(), Some(Ok(()))));
        assert!(held_event(&roster(FIRST, false).to_string(), Some("1234")).await);
        assert!(matches!(sent.await.unwrap(), Some(Ok(()))));
        assert_eq!(asked(&server, FIRST), ["start"]);
        assert_eq!(asked(&server, OTHER), ["stop"]);
    });
}

/// Which starts each Stop takes back.
#[test]
fn a_stop_takes_back_only_what_it_ends() {
    let only = Command::StartRecordingOnly { audio_only: true };
    for (stop, start, back) in [
        (Command::StopRecording, STARTS[0], true),
        (Command::StopRecording, STARTS[1], true),
        (Command::StopRecording, only, true),
        (Command::StopTranscription, STARTS[1], true),
        (Command::StopTranscription, STARTS[0], false),
        (Command::StopTranscription, only, false),
        (Command::StopCopilot, Command::StartCopilot, true),
        (Command::StopRecording, Command::StartCopilot, false),
        (Command::StopRecording, Command::StartCaptions, false),
        (STARTS[0], STARTS[1], false),
    ] {
        assert_eq!(stop.takes_back(start), back, "{stop:?} of {start:?}");
    }
}
