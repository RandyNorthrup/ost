//! Call waiting (TASK-0502), as Teams desktop does it (measured 2026-12-03
//! on testpc2, OST Test 2 in a 1:1 call and then in a Meet now meeting,
//! called by a second person): the second call rings with the usual
//! incoming-call toast ("<name> is calling you": Accept with video, Accept
//! with audio, Decline call) over the call, which goes on as it was.
//! - Accept puts the call on hold (the other side hears its hold; a meeting
//!   shows "On hold" and Resume) and answers the second call.
//! - Decline ends only the second call (its caller reaches voicemail).
//! - Unanswered, it rings out: the call is untouched and Activity has the
//!   missed call.
//! - When the second call ends, the first stays on hold, with Resume.
//!
//! Teams opens the second call in a window of its own; OST's call window
//! turns to it and comes back to the held call when it ends.

use super::*;

/// How long after going back to the held call the second call's untagged
/// ends (its conversation's, with no call id) may still come.
const SECOND_CALL_ENDS: std::time::Duration = std::time::Duration::from_secs(30);

/// The call or meeting put on hold to answer a waiting call.
pub(super) struct Held {
    active: Option<ActiveCall>,
    outgoing: Option<OutgoingCall>,
    ui: Ui,
    /// The second call's id: once it's over, its ends are its own.
    second: Option<String>,
}

impl Held {
    fn call_id(&self) -> Option<String> {
        self.active
            .as_ref()
            .and_then(|c| c.call_id())
            .or_else(|| self.outgoing.as_ref().map(|c| c.call_id().to_string()))
    }
}

/// The call brought back from hold when the second call ended.
pub(super) struct Restored {
    at: std::time::Instant,
    /// Its call id.
    call: Option<String>,
    /// Its other side (`8:orgid:…`, lowercase), for a 1:1 call.
    peer: String,
}

/// What the call window showed for the held call.
#[derive(Clone, Default)]
pub(super) struct Ui {
    peer: QString,
    peer_id: QString,
    meeting: bool,
    scheduled: bool,
    meet_now: bool,
    adhoc: bool,
    group: bool,
    has_audio: bool,
    muted: bool,
    can_video: bool,
    can_dtmf: bool,
    can_share: bool,
    thread: QString,
    roster: Vec<teams_cli::calling::roster::Participant>,
    /// A 1:1 call's other side's data source (give / take control).
    peer_source: Option<u32>,
    /// Recording and transcription of the held call, as it stands when it
    /// comes back.
    processing: teams_cli::calling::roster::Processing,
    /// Where its 1:1 camera is shown from (`call_remote_frame`).
    remote_frame: QString,
    /// The held meeting's recording consent, as it stands when it comes
    /// back (its gate on mic, camera and sharing holds again).
    recording_consent: (
        teams_cli::calling::recording_consent::Details,
        teams_cli::calling::recording_consent::Consent,
    ),
    /// The held meeting has us muted (Teams' "muted by the meeting").
    muted_by_meeting: bool,
}

/// Whether a second call can wait: we're in a call or meeting (not placing
/// one or consulting), and nothing else rings or waits.
fn can_wait(slot: &CallSlot) -> bool {
    (slot.active.is_some() || slot.outgoing.is_some())
        && slot.ringing.is_none()
        && cancel_placing().is_none()
        && slot.waiting.is_none()
        && slot.waiting_held.is_none()
        && switch_blocked(slot).is_none()
}

/// What keeps the window from turning to a waiting call (checked when it
/// rings and again, under the call lock, when it's accepted):
/// - a consult, placed or on (its media isn't held with the call);
/// - a breakout room (its main meeting, held, is left with the room);
/// - the way back from one, in the main meeting's lobby (its admission
///   takes the window over).
fn switch_blocked(slot: &CallSlot) -> Option<&'static str> {
    if slot.consult.is_some()
        || slot.cancel_consult.is_some()
        || slot.consult_state != teams_cli::calling::consult::Consult::Idle
    {
        Some("a consult call")
    } else if slot.held_main.is_some() {
        Some("a breakout room")
    } else if slot.lobby_return.is_some() {
        Some("back to a meeting's lobby")
    } else {
        None
    }
}

/// The toast's text for the waiting call.
fn toast_json(name: &str, id: &str, video: bool) -> String {
    serde_json::json!({ "name": name, "id": id, "video": video }).to_string()
}

/// A call came while we're busy: ring it as the waiting call (Teams' toast
/// over the call), when one can wait. Its end is already noted as not ours.
pub(super) fn ring(
    qt: &cxx_qt::CxxQtThread<qobject::Backend>,
    slot: &mut CallSlot,
    call: IncomingCall,
) {
    if !can_wait(slot) {
        return;
    }
    let (name, id, video, call_id) = (
        call.caller_name(),
        call.caller_id().unwrap_or_default(),
        call.has_video(),
        call.call_id(),
    );
    tracing::info!(video, "call waiting: a second call rings");
    slot.waiting = Some(call);
    let toast = toast_json(&name, &id, video);
    let _ = qt.queue(move |mut this| {
        this.as_mut()
            .set_call_waiting_json(QString::from(toast.as_str()))
    });
    // Unanswered, it rings out (the service sends it to voicemail and
    // Activity gets the missed call): the toast goes.
    let qt = qt.clone();
    runtime().spawn(async move {
        tokio::time::sleep(RING_TIMEOUT).await;
        let mut slot = call_slot().lock().await;
        if slot.waiting.as_ref().map(|c| c.call_id()) == Some(call_id) {
            slot.waiting = None;
            drop(slot);
            tracing::info!("call waiting: the second call rang out");
            let _ = qt.queue(|mut this| this.as_mut().set_call_waiting_json(QString::default()));
        }
    });
}

/// A call ended that isn't the one in the window: the waiting call's (its
/// caller gave up, or it was answered on another device) takes its toast
/// down; the held call's (its other side hung up) is gone. Whether it was
/// either.
pub(super) fn ended(
    qt: &cxx_qt::CxxQtThread<qobject::Backend>,
    slot: &mut CallSlot,
    ended_id: Option<&str>,
    tag: Option<&str>,
    sender: Option<&str>,
) -> bool {
    // The held call's end: by its call id, or a held placed call's or
    // meeting's callback tag (its conversation's end may name no call id).
    let held_end = slot.waiting_held.as_ref().is_some_and(|h| {
        ended_id.is_some_and(|id| h.call_id().as_deref() == Some(id))
            || tag.is_some_and(|t| h.outgoing.as_ref().is_some_and(|c| c.call_tag() == t))
            // An answered 1:1 call's end with neither: its other side
            // ended it (the sender is them).
            || (ended_id.is_none()
                && tag.is_none()
                && h.active.is_some()
                && !h.ui.peer_id.is_empty()
                && sender.is_some_and(|s| s.eq_ignore_ascii_case(&h.ui.peer_id.to_string())))
    });
    if held_end {
        if let Some(held) = slot.waiting_held.take() {
            // The call on now keeps the echo canceller and send estimate.
            if let Some(c) = &held.active {
                c.supersede_media();
            }
            if let Some(c) = &held.outgoing {
                c.supersede_media();
            }
        }
        tracing::info!("call waiting: the held call ended");
        return true;
    }
    let Some(id) = ended_id else {
        // The second call's conversation ends too, untagged and with no
        // call id (live: conversationEnd "all participants left the
        // audio-video modality", its transaction's sender us): just after
        // going back to the held call, while it's still the call, that's
        // the second call's, unless its sender is the held call's other
        // side (they hung up).
        let current = slot
            .active
            .as_ref()
            .and_then(|c| c.call_id())
            .or_else(|| slot.outgoing.as_ref().map(|c| c.call_id().to_string()));
        let second_calls = slot.waiting_restored.as_ref().is_some_and(|r| {
            r.at.elapsed() < SECOND_CALL_ENDS
                && r.call.is_some()
                && r.call == current
                && !sender.is_some_and(|s| !r.peer.is_empty() && s.eq_ignore_ascii_case(&r.peer))
        });
        if tag.is_none() && second_calls {
            tracing::info!("call waiting: the second call's conversation ended");
            return true;
        }
        return false;
    };
    if slot
        .waiting
        .as_ref()
        .is_some_and(|c| c.call_id().as_deref() == Some(id))
    {
        slot.waiting = None;
        tracing::info!("call waiting: the second call ended before it was answered");
        let _ = qt.queue(|mut this| this.as_mut().set_call_waiting_json(QString::default()));
        return true;
    }
    false
}

/// Whether a roster update is the held call's: the held placed call's or
/// meeting's by its callback tag; an answered 1:1 call's (untagged) when it
/// only names the held call's other side.
fn held_owns(held: &Held, json: &str, delta: &[teams_cli::calling::roster::Participant]) -> bool {
    let tag = serde_json::from_str::<serde_json::Value>(json)
        .ok()
        .and_then(|v| v.get("callTag")?.as_str().map(str::to_string));
    match tag {
        Some(t) => held.outgoing.as_ref().is_some_and(|c| c.call_tag() == t),
        None => {
            let peer = held.ui.peer_id.to_string().to_ascii_lowercase();
            let peer = peer.rsplit(':').next().unwrap_or_default().to_string();
            held.active.is_some()
                && !peer.is_empty()
                && delta
                    .iter()
                    .filter(|p| !p.id.starts_with("28:"))
                    .all(|p| p.id.to_ascii_lowercase().ends_with(&peer))
                && !delta.is_empty()
        }
    }
}

/// A roster update muting or unmuting us in the held meeting (by its
/// callback tag): kept with it, not applied to the call shown. Whether it
/// was its.
pub(super) fn held_server_mute(slot: &mut CallSlot, json: &str) -> bool {
    let Some(held) = slot.waiting_held.as_mut() else {
        return false;
    };
    let Some(c) = held.outgoing.as_ref() else {
        return false;
    };
    if event_call_tag(json).as_deref() != Some(c.call_tag()) {
        return false;
    }
    if let Some(muted) = c
        .endpoint_id()
        .and_then(|id| teams_cli::calling::roster::own_server_muted(json, id))
    {
        c.set_server_muted(muted);
        held.ui.muted_by_meeting = muted;
        if muted {
            held.ui.muted = true;
        }
        tracing::info!(muted, "call waiting: the held meeting changed our mute");
    }
    true
}

/// A recording consent update of the held meeting (call waiting): by its
/// callback tag, or untagged when the call shown has no consent of its own
/// (a 1:1 call answered; a group call answered is a placed call and gets
/// its own). Applied to the held meeting; whether it was its.
pub(super) fn held_recording_consent(slot: &mut CallSlot, v: &serde_json::Value) -> bool {
    let shown_has_consent = slot.outgoing.is_some();
    let Some(held) = slot.waiting_held.as_mut() else {
        return false;
    };
    let Some(c) = held.outgoing.as_mut() else {
        return false;
    };
    let mine = match v.get("callTag").and_then(|t| t.as_str()) {
        Some(t) => c.call_tag() == t,
        None => !shown_has_consent,
    };
    if mine && c.apply_recording_consent(v) {
        tracing::info!("call waiting: the held meeting's recording consent changed");
    }
    mine
}

/// A roster update's recorder state (recording, transcript) of the held
/// call: applied to the held call, not to the call shown. Whether it was
/// the held call's.
pub(super) fn held_processing(slot: &mut CallSlot, json: &str, v: &serde_json::Value) -> bool {
    let Some(held) = slot.waiting_held.as_mut() else {
        return false;
    };
    let delta = teams_cli::calling::roster::roster_delta(json).unwrap_or_default();
    if !held_owns(held, json, &delta) {
        return false;
    }
    if let Some(c) = held.outgoing.as_mut() {
        c.apply_processing(v);
    } else if let Some(c) = held.active.as_mut() {
        c.apply_processing(v);
    }
    true
}

/// A roster update of the held call (see [`held_owns`]): kept with its
/// window for when it comes back, not applied to the call shown. Whether
/// it was the held call's.
pub(super) fn held_roster(
    slot: &mut CallSlot,
    json: &str,
    delta: &[teams_cli::calling::roster::Participant],
) -> bool {
    let Some(held) = slot.waiting_held.as_mut() else {
        return false;
    };
    let mine = held_owns(held, json, delta);
    if mine {
        teams_cli::calling::roster::apply(&mut held.ui.roster, delta.to_vec());
        tracing::debug!("call waiting: the held call's roster update kept");
    }
    mine
}

/// A re-offer of the held call (its call id, or the held placed call's
/// callback tag) is answered by the held call's own media, not the one in
/// the window. Whether it was the held call's.
pub(super) async fn answer_held_renegotiation(
    slot: &mut CallSlot,
    event: &serde_json::Value,
) -> bool {
    let Some(held) = slot.waiting_held.as_mut() else {
        return false;
    };
    let id = event
        .pointer("/body/debugContent/callId")
        .and_then(|v| v.as_str());
    let tag = event.get("callTag").and_then(|v| v.as_str());
    let held_id = held.call_id();
    let mine = id.is_some_and(|i| held_id.as_deref() == Some(i))
        || tag.is_some_and(|t| held.outgoing.as_ref().is_some_and(|c| c.call_tag() == t));
    if !mine {
        return false;
    }
    let result = match (held.active.as_mut(), held.outgoing.as_mut()) {
        (Some(call), _) => match CallAuth::load().await {
            Ok(auth) => call.answer_renegotiation(&auth, event).await,
            Err(e) => Err(e),
        },
        (None, Some(call)) => call.answer_renegotiation(event).await,
        _ => return true,
    };
    match result {
        Ok(_) => tracing::info!("call waiting: the held call's re-offer answered"),
        Err(e) => tracing::warn!(
            "call waiting: the held call's re-offer: {}",
            short_error(&e)
        ),
    }
    true
}

/// The call in the window ended: back to the held one, still on hold
/// (Teams keeps it so, with Resume). Whether there was one.
pub(super) fn restore(qt: &cxx_qt::CxxQtThread<qobject::Backend>, slot: &mut CallSlot) -> bool {
    let Some(held) = slot.waiting_held.take() else {
        return false;
    };
    tracing::info!(
        meeting = held.ui.meeting,
        "call waiting: back to the held call"
    );
    slot.active = held.active;
    slot.outgoing = held.outgoing;
    // The second call's media may have taken the echo canceller with it
    // (a session that ends stops it): the held call gets it back.
    if teams_cli::calling::apm::current().is_none() {
        let _ = teams_cli::calling::apm::start();
    }
    // The second call's end (and its conversation's) still to come is not
    // the held call's.
    if let Some(id) = held.second {
        slot.left_calls.push(id);
    }
    slot.waiting_restored = Some(Restored {
        at: std::time::Instant::now(),
        call: slot
            .active
            .as_ref()
            .and_then(|c| c.call_id())
            .or_else(|| slot.outgoing.as_ref().map(|c| c.call_id().to_string())),
        peer: held.ui.peer_id.to_string().to_ascii_lowercase(),
    });
    // Invitations still on their way were for the second call.
    CALL_GENERATION.fetch_add(1, Ordering::SeqCst);
    let _ = qt.queue(|mut this| this.as_mut().forget_invites());
    let mut ui = held.ui;
    ui.recording_consent = slot
        .outgoing
        .as_ref()
        .map(|c| c.recording_consent())
        .unwrap_or_default();
    ui.processing = match (slot.active.as_ref(), slot.outgoing.as_ref()) {
        (Some(c), _) => c.processing(),
        (None, Some(c)) => c.processing(),
        _ => Default::default(),
    };
    let _ = qt.queue(move |this| this.restore_held_call(ui));
    true
}

impl qobject::Backend {
    /// Answer the waiting call: the call or meeting goes on hold (a 1:1
    /// call with the service's hold, so the other side hears it; a meeting
    /// locally, as the service's hold is for 1:1 calls) and the window
    /// turns to the second call.
    pub fn accept_waiting_call(mut self: Pin<&mut Self>, with_video: bool) {
        let r = self.rust();
        let ui = Ui {
            peer: r.call_peer.clone(),
            peer_id: r.call_peer_id.clone(),
            meeting: r.call_meeting,
            scheduled: r.call_scheduled,
            meet_now: r.call_meet_now,
            adhoc: r.call_adhoc_meeting,
            group: r.call_group,
            has_audio: r.call_has_audio,
            muted: r.call_muted,
            can_video: r.call_can_video,
            can_dtmf: r.call_can_dtmf,
            can_share: r.call_can_share,
            thread: r.call_thread_id.clone(),
            roster: r.roster.clone(),
            peer_source: r.presenting.control.peer_source,
            processing: Default::default(),
            remote_frame: r.call_remote_frame.clone(),
            recording_consent: Default::default(),
            muted_by_meeting: r.call_muted_by_meeting,
        };
        self.as_mut().set_call_waiting_json(QString::default());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let mut slot = call_slot().lock().await;
            // Something began after it rang that the switch would break:
            // it goes on ringing.
            if let Some(why) = switch_blocked(&slot) {
                if let Some(c) = slot.waiting.as_ref() {
                    tracing::info!(why, "call waiting: not now");
                    let toast = toast_json(
                        &c.caller_name(),
                        &c.caller_id().unwrap_or_default(),
                        c.has_video(),
                    );
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_call_waiting_json(QString::from(toast.as_str()));
                    });
                }
                return;
            }
            let Some(call) = slot.waiting.take() else {
                return;
            };
            // The call ended while this one rang: it's answered as any call.
            let first = slot.active.is_some() || slot.outgoing.is_some();
            let held = if !first {
                Ok(())
            } else if ui.meeting {
                if let Some(c) = slot.outgoing.as_ref() {
                    c.set_held(true);
                }
                Ok(())
            } else {
                set_first_held(&mut slot, true).await
            };
            if let Err(e) = held {
                tracing::warn!("call waiting: hold: {}", short_error(&e));
            }
            // Whatever the service said, nothing of the first call is sent
            // or played while the second is on (its media's own hold); our
            // camera and screen stop now, before the second call's media
            // exists; a meeting's videos and presentation stop coming.
            if let Some(c) = slot.active.as_mut() {
                c.set_held(true);
                if let Err(e) = c.set_camera(false, None) {
                    tracing::debug!("call waiting: camera: {}", short_error(&e));
                }
                c.stop_share();
            }
            if let Some(c) = slot.outgoing.as_mut() {
                c.set_held(true);
                if let Err(e) = c.set_camera(false, None) {
                    tracing::debug!("call waiting: camera: {}", short_error(&e));
                }
                c.stop_share();
                // A meeting lets go of its videos and presentation (asked
                // again from its roster on the way back). A 1:1 call on the
                // mixer keeps its subscriptions (its roster isn't kept to
                // ask again); while held its received video isn't shown
                // anywhere (the media's hold drops it).
                if ui.meeting {
                    c.show_share(None);
                    let _ = c.show_videos(&[]);
                }
            }
            // Give / take control ends there: nobody of the first call
            // controls our screen (or is controlled by us) from now on.
            if first {
                use teams_cli::calling::meeting_media::ControlCommand;
                for c in [
                    ControlCommand::Sharing {
                        on: false,
                        enabled: false,
                    },
                    ControlCommand::Viewing(None),
                ] {
                    if let Some(call) = slot.active.as_ref() {
                        call.screen_control(c.clone());
                    }
                    if let Some(call) = slot.outgoing.as_ref() {
                        call.screen_control(c);
                    }
                }
                super::presenting::set_control_granted(false);
                super::presenting::stop_injector();
                teams_cli::calling::meeting_media::clear_control_role();
            }
            // Invitations still on their way were for the first call.
            CALL_GENERATION.fetch_add(1, Ordering::SeqCst);
            let _ = qt.queue(|mut this| this.as_mut().forget_invites());
            let id = call.call_id();
            let (peer, peer_id, video, thread) = (
                call.caller_name(),
                call.caller_id().unwrap_or_default(),
                call.has_video(),
                call.thread_id().unwrap_or_default(),
            );
            if first {
                slot.waiting_held = Some(Held {
                    active: slot.active.take(),
                    outgoing: slot.outgoing.take(),
                    ui,
                    second: id.clone(),
                });
            }
            // Noted as not ours while it rang: it's ours now.
            if let Some(id) = &id {
                slot.unanswered_while_busy.retain(|u| u != id);
            }
            slot.ringing = Some(call);
            drop(slot);
            tracing::info!(
                video = with_video,
                "call waiting: answering the second call"
            );
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_call_camera_on(false);
                this.as_mut().set_call_sharing(false);
                this.as_mut().set_call_peer(QString::from(peer.as_str()));
                this.as_mut()
                    .set_call_peer_id(QString::from(peer_id.as_str()));
                this.as_mut().set_call_video_offered(video);
                this.as_mut().set_call_meeting(false);
                this.as_mut().set_call_scheduled(false);
                this.as_mut().set_call_meet_now(false);
                this.as_mut().set_call_adhoc_meeting(false);
                this.as_mut().set_call_group(false);
                this.as_mut().set_call_held(false);
                this.as_mut().set_call_held_by_peer(false);
                this.as_mut().set_call_remote_frame(QString::default());
                // The second call's chat (bubbles); the first's is kept in
                // its Ui for the way back.
                this.as_mut()
                    .set_call_thread_id(QString::from(thread.as_str()));
                this.as_mut().rust_mut().roster.clear();
                this.as_mut().set_call_roster_json(QString::from("[]"));
                this.as_mut().answer_rung(with_video);
            });
        });
    }

    /// Decline the waiting call; the call goes on.
    pub fn decline_waiting_call(mut self: Pin<&mut Self>) {
        self.as_mut().set_call_waiting_json(QString::default());
        runtime().spawn(async {
            let Some(call) = call_slot().lock().await.waiting.take() else {
                return;
            };
            tracing::info!("call waiting: declined the second call");
            let result = async { CallAuth::load().await?.decline(&call).await }.await;
            if let Err(e) = result {
                tracing::warn!("call waiting: decline failed: {}", short_error(&e));
            }
        });
    }

    /// The window shows the held call again, on hold.
    fn restore_held_call(mut self: Pin<&mut Self>, ui: Ui) {
        // What was the second call's goes with it.
        teams_cli::calling::meeting_media::clear_control_role();
        self.as_mut().rust_mut().presenting_viewing = None;
        self.as_mut().rust_mut().presenting.control = Default::default();
        self.as_mut().rust_mut().presenting.control.peer_source = ui.peer_source;
        // Captions and real-time text were the second call's (its words,
        // and a composer that would go to the held call).
        self.as_mut().reset_captions();
        self.as_mut().set_call_held_by_peer(false);
        self.as_mut().set_call_e2ee(false);
        self.as_mut().set_call_e2ee_numbers(QString::default());
        self.as_mut().set_call_camera_on(false);
        self.as_mut().set_call_sharing(false);
        self.as_mut().set_call_peer(ui.peer);
        self.as_mut().set_call_peer_id(ui.peer_id);
        self.as_mut().set_call_meeting(ui.meeting);
        self.as_mut().set_call_scheduled(ui.scheduled);
        self.as_mut().set_call_meet_now(ui.meet_now);
        self.as_mut().set_call_adhoc_meeting(ui.adhoc);
        self.as_mut().set_call_group(ui.group);
        self.as_mut().set_call_has_audio(ui.has_audio);
        // The held call's own microphone (the second call's mute was its).
        self.as_mut().set_call_muted(ui.muted);
        self.as_mut().set_call_muted_by_meeting(ui.muted_by_meeting);
        self.as_mut().set_call_can_video(ui.can_video);
        self.as_mut().set_call_can_dtmf(ui.can_dtmf);
        self.as_mut().set_call_can_share(ui.can_share);
        self.as_mut().set_call_thread_id(ui.thread);
        let json = serde_json::to_string(&ui.roster).unwrap_or_else(|_| "[]".into());
        self.as_mut().rust_mut().roster = ui.roster;
        self.as_mut()
            .set_call_roster_json(QString::from(json.as_str()));
        // A meeting asks for its videos and presentation again (they were
        // let go while it was held).
        self.as_mut().show_processing(ui.processing);
        self.as_mut().set_call_remote_frame(ui.remote_frame);
        if ui.meeting {
            self.as_mut().apply_roster(Vec::new());
        }
        self.as_mut().set_call_held(true);
        self.as_mut().set_call_state(QString::from("connected"));
        // Its recording consent: while still needed, its mic, camera and
        // sharing stay off (after the mute state above, so the gate wins).
        self.as_mut().show_recording_consent(ui.recording_consent);
        self.as_mut().call_switched();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_call_waits_only_in_a_call() {
        let slot = CallSlot::default();
        assert!(
            !can_wait(&slot),
            "nothing to wait behind: it rings as usual"
        );
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&toast_json("OST Test 3", "8:orgid:x", true))
                .unwrap(),
            serde_json::json!({"name": "OST Test 3", "id": "8:orgid:x", "video": true})
        );
    }
}
