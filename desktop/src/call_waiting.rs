// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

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

// Its decisions, apart from the QObject's invokables, the live calls and
// the Qt-thread glue below, so they're measured and unit-tested.
#[path = "call_waiting_logic.rs"]
mod logic;
pub(super) use logic::waiting_key;
use logic::*;

/// The call or meeting put on hold to answer a waiting call.
pub(super) struct Held {
    active: Option<ActiveCall>,
    outgoing: Option<OutgoingCall>,
    ui: Ui,
    /// The second call's id: once it's over, its ends are its own.
    second: Option<String>,
    /// The call slot's `superseded_untagged` for the held call (a
    /// transfer's replacement): the second call's untagged ends are its own.
    superseded_untagged: bool,
    /// When it was put on hold (ms since the epoch): the held-call bar's
    /// "On hold" clock.
    since_ms: i64,
}

impl Held {
    /// A call put on hold for a waiting one, for the tests of what is done
    /// for each call of the slot.
    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub(super) fn for_tests(active: Option<ActiveCall>, outgoing: Option<OutgoingCall>) -> Self {
        Self {
            active,
            outgoing,
            ui: Ui::default(),
            second: None,
            superseded_untagged: false,
            since_ms: 0,
        }
    }
}

impl Held {
    /// Its mic is shut, and it comes back so (the screen locked).
    pub(super) fn mute(&mut self) {
        self.ui.muted = true;
        if let Some(call) = &self.active {
            call.set_muted(true);
        }
        if let Some(call) = &self.outgoing {
            call.set_muted(true);
        }
    }

    /// Put the call shown on hold in `slot`, on top of the others, as
    /// accepting a waiting call does (for tests).
    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub(super) fn hold_shown_for_tests(slot: &mut CallSlot) {
        let held = Self::for_tests(slot.active.take(), slot.outgoing.take());
        push_held(slot, held);
    }
}

/// How many calls can be on hold at once (Teams desktop: up to three held
/// calls, docs/parity/calls.md §8).
pub(super) const MAX_HELD: usize = 3;

/// How many calls are held for waiting ones.
pub(super) fn held_count(slot: &CallSlot) -> usize {
    usize::from(slot.waiting_held.is_some()) + slot.held_more.len()
}

/// Every held call, the newest first.
pub(super) fn held_calls(slot: &CallSlot) -> impl Iterator<Item = &Held> {
    slot.waiting_held.iter().chain(slot.held_more.iter().rev())
}

/// Every held call, the newest first (an operation's reply applies to the
/// one it was for wherever it is: [`super::outgoing_by_queue`]).
pub(super) fn held_calls_mut(slot: &mut CallSlot) -> impl Iterator<Item = &mut Held> {
    slot.waiting_held
        .iter_mut()
        .chain(slot.held_more.iter_mut().rev())
}

/// The held calls' ids (the other-device banner isn't for them).
pub(super) fn held_ids(slot: &CallSlot) -> Vec<String> {
    held_calls(slot).filter_map(Held::call_id).collect()
}

/// Take the held call `call_id` out of the slot, wherever it is; the next
/// newest becomes the one on top (whose events and Merge Calls come
/// first).
fn take_held(slot: &mut CallSlot, call_id: &str) -> Option<Held> {
    take_held_if(slot, |h| h.call_id().as_deref() == Some(call_id))
}

/// [`take_held`], for the held call that `is` it.
fn take_held_if(slot: &mut CallSlot, is: impl Fn(&Held) -> bool) -> Option<Held> {
    if slot.waiting_held.as_ref().is_some_and(&is) {
        let held = slot.waiting_held.take();
        slot.waiting_held = slot.held_more.pop();
        return held;
    }
    let i = slot.held_more.iter().position(is)?;
    Some(slot.held_more.remove(i))
}

/// A newly held call goes on top; the one there joins the others.
fn push_held(slot: &mut CallSlot, held: Held) {
    if let Some(top) = slot.waiting_held.take() {
        slot.held_more.push(top);
    }
    slot.waiting_held = Some(held);
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or_default()
}

/// Leave the call held for a waiting call, if it's `call_id` (Leave on all
/// devices asked of it before the switch): it's taken out of the slot, its
/// ends noted as not the call shown's, and hung up without the slot.
/// Whether it was.
pub(super) fn leave_held(slot: &mut CallSlot, call_id: &str) -> bool {
    let Some(held) = take_held(slot, call_id) else {
        return false;
    };
    let (outgoing, active) = let_go_of_held(slot, held);
    runtime().spawn(async move {
        leave_calls(outgoing, active, "call waiting: leaving the held call").await;
    });
    tracing::info!("call waiting: the held call left");
    true
}

/// Take the held call whose operations go through `queue` out of the slot,
/// to be left or ended: Leave or End meeting was pressed in it, and another
/// call taken over it before the press had its turn. The call shown now
/// stays.
pub(super) fn take_held_call(
    slot: &mut CallSlot,
    queue: &OpQueue,
) -> Option<(Option<OutgoingCall>, Option<ActiveCall>)> {
    let held = take_held_if(slot, |h| h.queue().is_some_and(|q| q.same(queue)))?;
    tracing::info!("call waiting: the call to leave was on hold by now");
    Some(let_go_of_held(slot, held))
}

/// A held call taken out of the slot to be left: its late events are its
/// own, and the window's held calls go on without it.
fn let_go_of_held(slot: &mut CallSlot, held: Held) -> (Option<OutgoingCall>, Option<ActiveCall>) {
    forget_held_content(held.call_id());
    repair_second(slot, &held);
    slot.left_calls.extend(held.call_id());
    // Its late events (placed or answered: their callback tag) aren't
    // the call shown's.
    slot.left_tags.extend(held.tag());
    if let Some(c) = &held.outgoing {
        c.supersede_media();
    }
    if let Some(c) = &held.active {
        c.supersede_media();
    }
    republish_held(slot);
    (held.outgoing, held.active)
}

/// The person in the call held for a waiting call (Merge Calls): their
/// MRI, name, and their leg in the held call (with it the service moves
/// them into the merged call silently; without it they're invited).
pub(super) fn held_person(
    slot: &CallSlot,
    call_id: Option<&str>,
) -> Option<(String, String, Option<serde_json::Value>)> {
    // (the call chosen in "Choose a call to merge", or the newest; the held
    // calls keep their order)
    let held = match call_id {
        Some(id) => held_calls(slot).find(|h| h.call_id().as_deref() == Some(id))?,
        None => slot.waiting_held.as_ref()?,
    };
    let id = held.ui.peer_id.to_string();
    if id.is_empty() {
        return None;
    }
    let mri = if id.contains(':') {
        id
    } else {
        teams_cli::identity::user_mri(&id)
    };
    let leg = held
        .active
        .as_ref()
        .and_then(|c| c.remote_leg(&mri))
        .or_else(|| held.outgoing.as_ref().and_then(|c| c.remote_leg(&mri)));
    Some((mri, held.ui.peer.to_string(), leg))
}

/// Merge Calls is about to ask the service to add the held person (the
/// one on top) to the call shown (Teams' mergeParticipants): the call
/// merged and the guard are set now, before the request, so nothing that
/// changes the held calls (another merge, a Resume) runs while it's out.
/// The guard holds through the request ([`merge_requested`] then waits
/// [`MERGE_OUTCOME_WAIT`] for the outcome; [`merge_abandoned`] if it fails).
pub(super) fn begin_merge(
    slot: &mut CallSlot,
    person: String,
    me: Option<String>,
    title: String,
    call_id: Option<String>,
) -> MergeToken {
    let at = std::time::Instant::now();
    let call_id = call_id.or_else(|| slot.waiting_held.as_ref().and_then(Held::call_id));
    let into = slot_call_id(slot);
    slot.merging = Some(PendingMerge {
        person,
        me,
        shown: (title, String::new()),
        call_id,
        into,
        at,
    });
    MergeToken(at)
}

/// The id of the call shown (answered or placed).
fn slot_call_id(slot: &CallSlot) -> Option<String> {
    slot.active
        .as_ref()
        .and_then(|c| c.call_id())
        .or_else(|| slot.outgoing.as_ref().map(|c| c.call_id().to_string()))
}

/// Whether the merge `token` names is still out and the call it merges
/// into still the one shown (checked before the request goes out).
pub(super) fn merge_still_for_shown(slot: &CallSlot, token: MergeToken) -> bool {
    slot.merging
        .as_ref()
        .is_some_and(|m| m.at == token.0 && m.into == slot_call_id(slot))
}

/// Which merge a request's completion is for (a later merge, asked once
/// this one's outcome came before its request's reply, isn't touched).
#[derive(Clone, Copy)]
pub(super) struct MergeToken(std::time::Instant);

/// The pending merge, if it's still the one `token` names.
fn pending_for(slot: &mut CallSlot, token: MergeToken) -> Option<&mut PendingMerge> {
    slot.merging.as_mut().filter(|m| m.at == token.0)
}

/// The merged call's chat, created before the request (a success may
/// come before the request's reply).
pub(super) fn merge_thread(slot: &mut CallSlot, token: MergeToken, thread: &str) {
    if let Some(pending) = pending_for(slot, token) {
        thread.clone_into(&mut pending.shown.1);
    }
}

/// The merge request failed: nothing is pending.
pub(super) fn merge_abandoned(slot: &mut CallSlot, token: MergeToken) {
    if pending_for(slot, token).is_some() {
        slot.merging = None;
    }
}

/// The service took the merge request. As Teams, the held call is left
/// only once the add succeeds (`conversation/addParticipantSuccess` for
/// them: Teams' mergeCallAndLeave); leaving it first loses the person
/// ("Replacement call was not found", live 2026-12-10). A merge that
/// doesn't move a leg (`silent` false) is done at once.
pub(super) fn merge_requested(
    slot: &mut CallSlot,
    token: MergeToken,
    silent: bool,
    thread: String,
) {
    let Some(pending) = pending_for(slot, token) else {
        return;
    };
    pending.shown.1 = thread;
    // Its outcome is waited for from now (the request was taken): no
    // answer within MERGE_OUTCOME_WAIT is a failed merge.
    let at = pending.at;
    runtime().spawn(async move {
        tokio::time::sleep(MERGE_OUTCOME_WAIT).await;
        let mut slot = call_slot().lock().await;
        if slot.merging.as_ref().is_some_and(|m| m.at == at) {
            slot.merging = None;
            tracing::warn!("call waiting: the merge got no answer; the held call stays");
            merge_failed_status();
        }
    });
    if !silent && let Some(pending) = slot.merging.take() {
        merged(slot, pending.me, pending.shown, pending.call_id.as_deref());
    }
}

/// A held call gone (its end, Leave, a merge): a call held for it is now
/// held for the call it was held for (its `second`), so that call's end
/// (not the gone one's) is the one noted when it comes back.
fn repair_second(slot: &mut CallSlot, gone: &Held) {
    let Some(id) = gone.call_id() else {
        return;
    };
    for h in held_calls_mut(slot) {
        if h.second.as_deref() == Some(id.as_str()) {
            h.second.clone_from(&gone.second);
        }
    }
}

/// A held call gone (its end, Leave, a merge): its saved content sharing
/// goes too.
fn forget_held_content(call_id: Option<String>) {
    let Some(id) = call_id else {
        return;
    };
    if let Some(qt) = HELD_QT.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        let _ = qt.queue(move |mut this| {
            this.as_mut()
                .rust_mut()
                .held_content
                .retain(|c| c.held_for != id);
        });
    }
}

/// Whether a merge is still waiting for its outcome.
pub(super) fn merge_pending(slot: &CallSlot) -> bool {
    slot.merging.is_some()
}

/// An add-participant outcome on the call shown for a pending merge's
/// person: Some(true) when they were added (the held call is then left),
/// Some(false) when they couldn't be (it stays), None when it isn't the
/// merge's.
pub(super) fn merge_outcome(slot: &mut CallSlot, v: &serde_json::Value) -> Option<bool> {
    let person = slot.merging.as_ref()?.person.clone();
    let outcome = teams_cli::calling::phone_audio::call_me_back_result(v, &person)?;
    let pending = slot.merging.take()?;
    match outcome {
        Ok(()) => {
            tracing::info!("call waiting: the merge added the held call's person");
            merged(slot, pending.me, pending.shown, pending.call_id.as_deref());
            Some(true)
        }
        Err(text) => {
            tracing::warn!(%text, "call waiting: the merge couldn't add the held call's person; it stays");
            merge_failed_status();
            Some(false)
        }
    }
}

/// The window's status line: the merge failed (Teams' merge failed alert).
fn merge_failed_status() {
    if let Some(qt) = HELD_QT.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        let _ = qt.queue(|_| core_status(QString::from(tr("Couldn't merge calls"))));
    }
}

/// The held person is in the call shown: leave the held call (Teams'
/// leaveCall of the call merged), its ends from now on its own; the
/// window shows the merged call (`shown`: its title and chat).
fn merged(slot: &mut CallSlot, me: Option<String>, shown: (String, String), call_id: Option<&str>) {
    if let Some(qt) = HELD_QT.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        let (names, thread) = shown;
        let _ = qt.queue(move |_| {
            calling::set_call_peer(QString::from(names.as_str()));
            // (its chat, once the request said it; a success may come first)
            if !thread.is_empty() {
                calling::set_call_thread_id(QString::from(thread.as_str()));
            }
            core_status(QString::from(tr("Calls merged")));
        });
    }
    // The call merged, wherever it is now (another may have come on top
    // since); the next newest comes on top.
    let held = match call_id {
        Some(id) => take_held(slot, id),
        None => {
            let top = slot.waiting_held.take();
            slot.waiting_held = slot.held_more.pop();
            top
        }
    };
    let Some(held) = held else {
        return;
    };
    forget_held_content(held.call_id());
    repair_second(slot, &held);
    // The service ends its old leg once the merge takes it (untagged, with
    // no call id, sent by its other side or by no one), and our leaving
    // it ends it too: those ends aren't the call shown's.
    slot.merged_away = Some(MergedAway {
        owner: held.owner(),
        me,
        at: std::time::Instant::now(),
    });
    if let Some(id) = held.call_id() {
        slot.left_calls.push(id);
    }
    // Its late events (placed or answered: their callback tag) aren't
    // the call shown's.
    slot.left_tags.extend(held.tag());
    if let Some(c) = &held.outgoing {
        c.supersede_media();
    }
    if let Some(c) = &held.active {
        c.supersede_media();
    }
    republish_held(slot);
    let Held {
        active, outgoing, ..
    } = held;
    runtime().spawn(async move {
        let what = "call waiting: leaving the held call after the merge";
        leave_calls(outgoing, active, what).await;
        tracing::info!("call waiting: left the held call after the merge");
    });
}

/// The call backend's Qt thread, kept by [`publish_held`] so the places
/// that drop the held call without one (its end, Leave on all devices) can
/// say so too.
static HELD_QT: std::sync::Mutex<Option<cxx_qt::CxxQtThread<calling::qobject::CallBackend>>> =
    std::sync::Mutex::new(None);

/// What the call window shows of the call held for a waiting call (its
/// person: Merge Calls and its "Choose a call to merge"), or "" with none.
pub(super) fn publish_held(
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
    slot: &CallSlot,
) {
    *HELD_QT.lock().unwrap_or_else(|e| e.into_inner()) = Some(qt.clone());
    republish_held(slot);
}

fn republish_held(slot: &CallSlot) {
    let Some(qt) = HELD_QT.lock().unwrap_or_else(|e| e.into_inner()).clone() else {
        return;
    };
    let entry = |h: &Held| {
        serde_json::json!({
            "name": h.ui.peer.to_string(),
            "peerId": h.ui.peer_id.to_string(),
            "callId": h.call_id().unwrap_or_default(),
            "since": h.since_ms,
            "meeting": h.ui.meeting,
        })
    };
    let json = slot
        .waiting_held
        .as_ref()
        .map(|h| entry(h).to_string())
        .unwrap_or_default();
    let all: Vec<_> = held_calls(slot).map(entry).collect();
    let list = if all.is_empty() {
        String::new()
    } else {
        serde_json::Value::from(all).to_string()
    };
    let _ = qt.queue(move |_| {
        calling::set_call_held_call_json(QString::from(json.as_str()));
        calling::set_call_held_calls_json(QString::from(list.as_str()));
    });
}

/// The call held for a waiting call stays held (nothing of it is sent or
/// played) whatever an operation's reply just applied to it did (a Resume
/// that was out as the waiting call was taken): called under the same
/// lock, after each reply is applied ([`super::queued_op`],
/// [`super::media_op`]).
pub(super) fn keep_held(slot: &mut CallSlot) {
    for held in held_calls(slot) {
        if let Some(c) = &held.active {
            c.set_held(true);
        }
        if let Some(c) = &held.outgoing {
            c.set_held(true);
        }
    }
}

/// After a held call's re-offer, answered or not: a new media session it
/// started took call health's slot once its path worked
/// (`call_health::adopt`), so the call shown, whichever
/// it is by now, is watched on its own session's counts again (a held
/// call's session keeps its own, read once it's shown). During a consult,
/// it's the consult call's session that's watched.
async fn watch_shown_call() {
    let slot = call_slot().lock().await;
    let health = match &slot.consult {
        Some(consult) => consult.media_health(),
        None => shown_media_health(&slot),
    };
    if let Some(health) = health {
        teams_cli::calling::call_health::select(health);
    }
}

impl Held {
    /// The held call (an operation that was out as it was put on hold
    /// applies its reply to it: [`super::outgoing_by_queue`]).
    pub(super) fn outgoing(&self) -> Option<&OutgoingCall> {
        self.outgoing.as_ref()
    }

    pub(super) fn outgoing_mut(&mut self) -> Option<&mut OutgoingCall> {
        self.outgoing.as_mut()
    }

    pub(super) fn active(&self) -> Option<&ActiveCall> {
        self.active.as_ref()
    }

    pub(super) fn active_mut(&mut self) -> Option<&mut ActiveCall> {
        self.active.as_mut()
    }

    /// What its operations go through (which call it is: an answered one may
    /// have no id).
    pub(super) fn queue(&self) -> Option<&OpQueue> {
        self.outgoing
            .as_ref()
            .map(OutgoingCall::queue)
            .or_else(|| self.active.as_ref().map(ActiveCall::queue))
    }

    /// Its callback tag: a placed call's, or an answered one's (TASK-0661).
    pub(super) fn tag(&self) -> Option<String> {
        self.outgoing
            .as_ref()
            .map(|c| c.call_tag().to_string())
            .or_else(|| {
                self.active
                    .as_ref()
                    .and_then(|c| c.call_tag())
                    .map(str::to_string)
            })
    }

    pub(super) fn call_id(&self) -> Option<String> {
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

/// What a held meeting's Interpreter played: the interpreter's sources and
/// the balance ([`teams_cli::calling::ai_interpreter::listening_state`]).
type Listening = (Vec<u32>, f32);

/// What the call window showed for the held call.
#[derive(Default)]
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
    /// A 1:1 call's other side's data source (give / take control), and
    /// its roster entry on Teams' mixer.
    peer_source: Option<u32>,
    peer_roster: Vec<teams_cli::calling::roster::Participant>,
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
    /// Its invitation link (Copy meeting link).
    invite_url: QString,
    /// The held meeting's Interpreter state (our language group, its
    /// sources) and what we listened to, as they were.
    interp: Option<(Interp, Option<Listening>)>,
    /// A town hall's stream the window plays (call_stream_json): it stops
    /// while the call is held and comes back with it.
    stream_json: QString,
    /// The held meeting's lock and attendee restrictions, as they stand
    /// when it comes back.
    capability: Option<teams_cli::calling::meeting_options::MeetingCapability>,
    /// A meeting's window as its call now is ([`JoinedView`]), and whether
    /// it's in its lobby.
    joined: Option<(JoinedView, bool)>,
    /// Its end-to-end encryption and verification numbers.
    e2ee: bool,
    e2ee_numbers: String,
    /// Its content-sharing events (a presenter taking over, a session
    /// starting or ending) while it was held, replayed on the way back.
    content_events: Vec<String>,
    /// What the held meeting says about sharing (call_share_meeting) and
    /// whether it server-muted ours: Share's rules, kept out of the second
    /// call and back with the meeting.
    share_meeting: QString,
    sharing_server_muted: bool,
    /// Its call id: the content sharing saved with it
    /// (`ContentShare::held_for`).
    held_for: String,
    /// When it connected: its clock carries on when it comes back.
    connected_at_ms: f64,
}

/// A call came while we're busy: ring it as the waiting call (Teams' toast
/// over the call), when one can wait. Its end is already noted as not ours.
pub(super) fn ring(
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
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
    let lines = super::incoming_toast_json(&call);
    slot.waiting = Some(call);
    let toast = toast_json(&name, &id, video, &lines);
    let _ = qt.queue(move |_| calling::set_call_waiting_json(QString::from(toast.as_str())));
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
            let _ = qt.queue(|_| calling::set_call_waiting_json(QString::default()));
        }
    });
}

/// A call ended that isn't the one in the window, nor the held one (the
/// held call's events, its end included, go to [`held_event`] first): the
/// waiting call's (its caller gave up, or it was answered on another
/// device) takes its toast down; the second call's late conversation end,
/// just after going back to the held call, is its own. Whether it was
/// either.
pub(super) fn ended(
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
    slot: &mut CallSlot,
    ended_id: Option<&str>,
    tag: Option<&str>,
    sender: Option<&str>,
) -> bool {
    match ended_call(slot, ended_id, tag, sender) {
        Ended::SecondCall => {
            tracing::info!("call waiting: the second call's conversation ended");
            true
        }
        Ended::Waiting => {
            tracing::info!("call waiting: the second call ended before it was answered");
            let _ = qt.queue(|_| calling::set_call_waiting_json(QString::default()));
            true
        }
        Ended::Other => false,
    }
}

/// How long after a merge the held call's old leg may still end.
const MERGED_LEG_ENDS: std::time::Duration = std::time::Duration::from_secs(60);
/// How long Merge Calls waits for the service's answer to adding the held
/// person before it counts as failed.
const MERGE_OUTCOME_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

/// A merge asked for, not yet answered: the held person being added.
pub(super) struct PendingMerge {
    person: String,
    me: Option<String>,
    /// The merged call's title and chat, shown once it's done.
    shown: (String, String),
    /// The held call being merged (left once its person is added).
    call_id: Option<String>,
    /// The call shown it merges into: the request goes only to it (one
    /// that ended while the chat was made, another held call shown in its
    /// place, isn't merged into).
    into: Option<String>,
    at: std::time::Instant,
}

/// The held call merged into the call shown (Merge Calls): what tells its
/// events, and when.
pub(super) struct MergedAway {
    owner: Owner,
    /// Us (our leaving the old leg ends it, sent by us).
    me: Option<String>,
    at: std::time::Instant,
}

impl MergedAway {
    /// Its old call's id (the other-device banner isn't for it).
    pub(super) fn call_id(&self) -> Option<String> {
        self.owner.call_id.clone()
    }
}

/// Whether an event is the end of a held call's old leg, shortly after
/// Merge Calls took it into the call shown (only its end: the roster of
/// the merged call names its person too).
fn merged_leg_ended(slot: &mut CallSlot, json: &str, tag: Option<&str>) -> bool {
    let Some(m) = slot.merged_away.as_ref() else {
        return false;
    };
    if m.at.elapsed() > MERGED_LEG_ENDS {
        slot.merged_away = None;
        return false;
    }
    if !teams_cli::calling::incoming::is_call_end_event(json) {
        return false;
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return false;
    };
    if owns(&m.owner, &v, tag) {
        return true;
    }
    // Live (2026-12-10): its conversation ends with no tag, call id or
    // sender ("only one participant was remaining", subCode 5010), then
    // its call/end likewise; our leaving it ends it sent by us. The call
    // shown's own end names its other side.
    tag.is_none()
        && event_call_id(&v).is_none()
        && teams_cli::calling::incoming::end_sender(json)
            .is_none_or(|s| m.me.as_deref().is_some_and(|me| s.eq_ignore_ascii_case(me)))
}

/// Whether a signaling event is the held call's. The one owner check for
/// everything the held call gets (call waiting):
/// - a callback tag decides alone: the held placed call's or meeting's
///   (never the call shown's, nor anyone else's);
/// - untagged, a call id decides alone: the held call's;
/// - untagged with neither, only for a held answered 1:1 call: its end
///   sent by its other side, or a roster update naming only them.
///
/// (A recording consent with neither: [`untagged_consent`].)
fn held_owns(held: &Held, v: &serde_json::Value, tag: Option<&str>) -> bool {
    owns(&held.owner(), v, tag)
}

impl Held {
    fn owner(&self) -> Owner {
        Owner {
            tag: self.tag(),
            call_id: self.call_id(),
            answered_peer: self
                .active
                .as_ref()
                .map(|_| self.ui.peer_id.to_string())
                .filter(|p| !p.is_empty()),
        }
    }
}

/// A held call's recording consent from its update (TASK-1200): the placed
/// call's, else the answered call's (before, a held answered call never
/// took it). When it makes our agreement needed, the call's mic is muted
/// and so is its saved window state: it comes back muted, and Resume reads
/// the consent from the call and asks. Whether it changed.
pub(super) fn held_consent(held: &mut Held, v: &serde_json::Value) -> bool {
    let (changed, needed) = match (held.outgoing.as_mut(), held.active.as_mut()) {
        (Some(c), _) => {
            let was = c.recording_consent_required();
            let changed = c.apply_recording_consent(v);
            let needed = changed && c.recording_consent_required() && !was;
            if needed {
                c.set_muted(true);
            }
            (changed, needed)
        }
        (None, Some(c)) => {
            let was = c.recording_consent_required();
            let changed = c.apply_recording_consent(v);
            let needed = changed && c.recording_consent_required() && !was;
            if needed {
                c.set_muted(true);
            }
            (changed, needed)
        }
        (None, None) => return false,
    };
    if needed {
        held.ui.muted = true;
    }
    changed
}

/// What the call shown takes of a recording consent update that carries no
/// callback tag: all of it when it names that call's id, or no id while
/// nothing is on hold. Any other could be the held call's or the one shown's
/// (the service may name an id we don't know our call by), and is never left
/// to one alone: the call shown would stay open and unasked. Only its
/// question counts then, for every call it could be of ([`asks_now`]): the
/// held ones take it here (muted, and Resume asks), the call shown takes
/// what's returned. That a recording asks no more, or that we agreed, isn't
/// taken from it. (One with a held call's id is that call's: `held_event`.)
///
/// (Every call's own events carry its tag, but for the roster of an
/// answered call's attach, which OST puts in itself.)
///
/// [`asks_now`]: teams_cli::calling::recording_consent::asks_now
pub(super) fn untagged_consent(
    slot: &mut CallSlot,
    v: &serde_json::Value,
) -> Option<serde_json::Value> {
    let shown = match (slot.outgoing.as_ref(), slot.active.as_ref()) {
        (Some(c), _) => Some(c.call_id().to_string()),
        (None, Some(c)) => c.call_id(),
        (None, None) => None,
    };
    let its_own = match event_call_id(v) {
        Some(of) => shown.is_some_and(|id| of.eq_ignore_ascii_case(&id)),
        None => held_count(slot) == 0,
    };
    if its_own {
        return Some(v.clone());
    }
    let asks = teams_cli::calling::recording_consent::asks_now(v)?;
    tracing::info!(
        "recording consent: asked, not saying in which call; every one it could be asks"
    );
    for held in slot
        .waiting_held
        .iter_mut()
        .chain(slot.held_more.iter_mut())
    {
        held_consent(held, &asks);
    }
    Some(asks)
}

/// The recording consent of the call in the slot (the placed or joined
/// call's, else the answered call's: TASK-1200), as the window shows it.
pub(super) fn shown_consent(
    slot: &CallSlot,
) -> (
    teams_cli::calling::recording_consent::Details,
    teams_cli::calling::recording_consent::Consent,
) {
    match (slot.outgoing.as_ref(), slot.active.as_ref()) {
        (Some(c), _) => c.recording_consent(),
        (None, Some(c)) => c.recording_consent(),
        (None, None) => Default::default(),
    }
}

/// Call waiting: a signaling event of the held call goes to the held call
/// and its saved window state, never to the call shown. Checked once, at
/// the top of the call event handler, before any handler for the call
/// shown. What the held call takes:
/// - re-offers (hold, resume, a share, the mixer's move): answered by its
///   own media;
/// - its end: it's gone (the call shown keeps the echo canceller);
/// - roster updates: its roster, recorder state (recording, transcript)
///   and our server mute (muted by the meeting);
/// - recording consent: its consent state (its gate holds again when it
///   comes back).
///
/// Anything else of it (a held call does nothing) is dropped. The held
/// call's media events (captions, real-time text, control input, video)
/// are held at the media itself (`set_held`). Whether it was the held
/// call's.
pub(super) async fn held_event(json: &str, tag: Option<&str>) -> bool {
    let mut guard = call_slot().lock().await;
    let slot = &mut *guard;
    if merged_leg_ended(slot, json, tag) {
        tracing::info!("call waiting: the merged call's old leg ended");
        return true;
    }
    if held_count(slot) == 0 {
        return false;
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return false;
    };
    // The newest held call first (an untagged end told by its sender may
    // fit more than one only if they're with the same person).
    let at = if slot
        .waiting_held
        .as_ref()
        .is_some_and(|h| held_owns(h, &v, tag))
    {
        None
    } else if let Some(i) = slot.held_more.iter().rposition(|h| held_owns(h, &v, tag)) {
        Some(i)
    } else {
        return false;
    };
    let held = match at {
        None => slot.waiting_held.as_mut(),
        Some(i) => slot.held_more.get_mut(i),
    };
    let Some(held) = held else {
        return false;
    };
    if teams_cli::calling::incoming::is_renegotiation_event(json) {
        // Answered in the held call's queue, without the slot: found by
        // its queue wherever it is by then (shown again, if the window went
        // back to it while a token refresh was awaited).
        let answered = held.active.is_some();
        let queue = match (&held.active, &held.outgoing) {
            (Some(c), _) => c.queue().clone(),
            (None, Some(c)) => c.queue().clone(),
            (None, None) => return true,
        };
        drop(guard);
        let result = if answered {
            let auth = Some(CallAuth::load().await);
            queued_op_on(
                &queue,
                active_by_queue,
                |call: &mut ActiveCall| match loaded_auth(&auth) {
                    Ok(auth) => call.answer_renegotiation_op(auth, &v),
                    Err(e) => Op::fail(e),
                },
            )
            .await
        } else {
            queued_op_on(&queue, outgoing_by_queue, |call: &mut OutgoingCall| {
                call.answer_renegotiation_op(&v)
            })
            .await
        };
        // (whatever came of it: the call shown is watched on its own)
        watch_shown_call().await;
        match result {
            Some(Ok(_)) => tracing::info!("call waiting: the held call's re-offer answered"),
            Some(Err(e)) => tracing::warn!(
                "call waiting: the held call's re-offer: {}",
                short_error(&e)
            ),
            None => {}
        }
        return true;
    }
    if teams_cli::calling::incoming::is_call_end_event(json) {
        let ended = match at {
            None => {
                let top = slot.waiting_held.take();
                slot.waiting_held = slot.held_more.pop();
                top
            }
            Some(i) => Some(slot.held_more.remove(i)),
        };
        if let Some(held) = ended {
            forget_held_content(held.call_id());
            repair_second(slot, &held);
            republish_held(slot);
            // Its other ends (call/end, then the conversation's) are its
            // own too, not the call shown's.
            if let Some(id) = held.call_id() {
                slot.left_calls.push(id);
            }
            slot.left_tags.extend(held.tag());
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
    let mut kept = false;
    // The mixer taking a held 1:1 call over names its media descriptions
    // link: kept with the call, so its camera and share are described
    // after the way back.
    if let Some(link) = teams_cli::calling::outgoing::processor_media_descriptions(json) {
        match (held.outgoing.as_mut(), held.active.as_mut()) {
            (Some(c), _) => {
                c.adopt_media_descriptions(link);
            }
            (None, Some(c)) => {
                c.adopt_media_descriptions(link);
            }
            _ => {}
        }
        kept = true;
    }
    // Its content sharing (PowerPoint Live, Whiteboard...): kept for the
    // way back, where it's handled as it would have been.
    if is_content_event(json) {
        held.ui.content_events.push(json.to_string());
        kept = true;
    }
    // Its lock and attendee restrictions (a conversation update).
    if let Some(c) = held.outgoing.as_mut()
        && c.apply_capability(&v)
    {
        tracing::info!("call waiting: the held meeting's capability changed");
        kept = true;
    }
    if let Some(delta) = teams_cli::calling::roster::roster_delta(json) {
        teams_cli::calling::roster::apply(&mut held.ui.roster, delta);
        // Its people's merge legs, kept with it (Merge Calls of it later).
        if let Some(c) = held.active.as_mut() {
            c.note_roster_legs(json);
        }
        if let Some(c) = held.outgoing.as_mut() {
            c.note_roster_legs(json);
        }
        kept = true;
    }
    if json.contains("conversation/rosterUpdate") {
        if let Some(c) = held.outgoing.as_mut() {
            c.apply_processing(&v);
        } else if let Some(c) = held.active.as_mut() {
            c.apply_processing(&v);
        }
        if let Some(c) = held.outgoing.as_ref()
            && let Some(muted) = c
                .endpoint_id()
                .and_then(|id| teams_cli::calling::roster::own_server_muted(json, id))
        {
            c.set_server_muted(muted);
            held.ui.muted_by_meeting = muted;
            // Muted by the meeting: the mic is muted (as the call shown's
            // would be), so it stays so on Resume whatever the meeting
            // does meanwhile.
            if muted {
                held.ui.muted = true;
                c.set_muted(true);
            }
            tracing::info!(muted, "call waiting: the held meeting changed our mute");
        }
        // Our sharing's server mute (Share's rules) as the held meeting
        // now has it, for when it comes back.
        if let Some(muted) = held
            .outgoing
            .as_ref()
            .and_then(|c| c.endpoint_id())
            .and_then(|id| teams_cli::calling::share_gate::own_sharing_server_muted(&v, id))
        {
            held.ui.sharing_server_muted = muted;
        }
        kept = true;
    }
    if is_consent_event(json) && held_consent(held, &v) {
        tracing::info!("call waiting: the held meeting's recording consent changed");
        kept = true;
    }
    if !kept {
        tracing::debug!(
            event = %json.chars().take(200).collect::<String>(),
            "call waiting: a held call's event, not shown"
        );
    }
    true
}

/// The call in the window ended: back to the held one, still on hold
/// (Teams keeps it so, with Resume). Whether there was one.
pub(super) fn restore(
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
    slot: &mut CallSlot,
) -> bool {
    let Some(held) = slot.waiting_held.take() else {
        return false;
    };
    // A merge into the call that ended is off (its request, if still to
    // go, isn't sent to the call coming back: [`merge_still_for_shown`]).
    if slot.merging.take().is_some() {
        tracing::info!("call waiting: the call a merge was for ended; no merge");
    }
    // (the others stay held; the newest of them comes on top)
    slot.waiting_held = slot.held_more.pop();
    bring_back(qt, slot, held, false);
    true
}

/// Leave and End meeting: the call shown is out of the slot (one we placed
/// or joined first), a meeting's media stopped, and only then the call held
/// behind it comes back (`restore`), still on hold. Before the service is
/// asked: a refused End changes nothing about it. Returns the call, to be
/// left or ended.
pub(super) fn take_shown(
    slot: &mut CallSlot,
    restore: impl FnOnce(&mut CallSlot) -> bool,
) -> (Option<OutgoingCall>, Option<ActiveCall>) {
    let mut outgoing = slot.outgoing.take();
    let active = match outgoing {
        Some(_) => None,
        None => slot.active.take(),
    };
    if outgoing.is_none() && active.is_none() {
        return (None, None);
    }
    if slot.waiting_held.is_some() {
        // The call's late events (its end too) aren't the held call's, nor
        // are its people's legs; the held call keeps the echo canceller and
        // send estimate.
        let placed = outgoing.as_ref().map(|c| c.call_tag().to_string());
        let answered = active.as_ref().and_then(|c| c.call_tag());
        slot.left_tags
            .extend(placed.or_else(|| answered.map(str::to_string)));
        slot.replaced_peer = None;
        slot.roster_legs.clear();
        if let Some(call) = &outgoing {
            call.supersede_media();
        }
        if let Some(call) = &active {
            call.supersede_media();
        }
    }
    if let Some(call) = &mut outgoing {
        call.stop_media();
    }
    restore(slot);
    (outgoing, active)
}

/// What [`restore`] does in the slot, for tests (the window's part needs
/// Qt).
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(super) fn restore_in_slot(slot: &mut CallSlot) -> bool {
    let Some(held) = slot.waiting_held.take() else {
        return false;
    };
    slot.waiting_held = slot.held_more.pop();
    slot.active = held.active;
    slot.outgoing = held.outgoing;
    true
}

/// Show the held call `held` in the window again, on hold. `swapped`: the
/// call that was shown didn't end but was just held in its place (Resume
/// of a held call), so its ends are still its own.
fn bring_back(
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
    slot: &mut CallSlot,
    held: Held,
    swapped: bool,
) {
    republish_held(slot);
    tracing::info!(
        meeting = held.ui.meeting,
        swapped,
        others = held_count(slot),
        "call waiting: back to the held call"
    );
    slot.active = held.active;
    slot.outgoing = held.outgoing;
    slot.superseded_untagged = held.superseded_untagged;
    // Its mute and audio as its window showed them when it was held
    // (TASK-1126, TASK-1131; a mute only, never an unmute): the window and
    // the call agree again whatever the second call chose. (It stays held:
    // its resume is the hold's, apart.)
    if let Some(call) = slot.outgoing.as_ref() {
        call.shown_again(
            held.ui.muted.then_some(true),
            Some(held.ui.has_audio),
            false,
        );
    }
    if let Some(call) = slot.active.as_ref() {
        call.shown_again(held.ui.muted.then_some(true), Some(held.ui.has_audio));
    }
    // A meeting's push watch ended when it left the window: watched again
    // (TASK-0876), its push address only, as a resumed meeting's (a hold
    // may bring no push; Codex).
    if let Some(call) = slot.outgoing.as_ref() {
        watch_meeting_pushes(qt, call, roster_push_watch::PushWatch::resumed());
    }
    // The second call's media may have taken the echo canceller with it
    // (a session that ends stops it): the held call gets it back.
    if teams_cli::calling::apm::current().is_none() {
        let _ = teams_cli::calling::apm::start();
    }
    // The reconnect watch read the other call's media path: it reads this
    // one's own session's again (the other's, still running while it ends
    // or waits on hold, keeps updating its own); with none (an operation
    // has it out), nothing it could judge.
    watch_shown_media(slot);
    // The second call's end (and its conversation's) still to come is not
    // the held call's (unless the second call is only held, not over).
    // Calls held for it are now held for the one coming back.
    if !swapped && let Some(id) = held.second.clone() {
        // (the call coming back is in the slot by now)
        let back = slot_call_id(slot);
        for h in held_calls_mut(slot) {
            if h.second.as_deref() == Some(id.as_str()) {
                h.second.clone_from(&back);
            }
        }
        slot.left_calls.push(id);
    }
    slot.waiting_restored = (!swapped).then(|| Restored {
        at: std::time::Instant::now(),
        call: slot_call_id(slot),
        peer: held.ui.peer_id.to_string().to_ascii_lowercase(),
    });
    // Invitations still on their way were for the second call.
    CALL_GENERATION.fetch_add(1, Ordering::SeqCst);
    let _ = qt.queue(|mut this| this.as_mut().forget_invites());
    let mut ui = held.ui;
    ui.recording_consent = shown_consent(slot);
    ui.capability = slot.outgoing.as_ref().map(|c| c.capability());
    // A meeting's window comes back as a joined one's is made: from the
    // meeting itself (its invitation link, capability, timers, recorder,
    // recording consent, phone audio, town hall...), not from what the
    // window showed.
    ui.joined = slot.outgoing.as_ref().filter(|_| ui.meeting).map(|c| {
        let mut view = JoinedView::of(c);
        view.resumed = true;
        (view, c.in_lobby())
    });
    (ui.e2ee, ui.e2ee_numbers) = match (slot.active.as_ref(), slot.outgoing.as_ref()) {
        (Some(c), _) => (c.is_e2ee(), c.e2ee_numbers().join(" ")),
        (None, Some(c)) => (c.is_e2ee(), c.e2ee_numbers().join(" ")),
        _ => (false, String::new()),
    };
    ui.processing = match (slot.active.as_ref(), slot.outgoing.as_ref()) {
        (Some(c), _) => c.processing(),
        (None, Some(c)) => c.processing(),
        _ => Default::default(),
    };
    // Its mute and audio as the call has them now (after shown_again, and
    // a click since reaches the call, not this older ui): decided here,
    // under the slot's lock; the window follows (TASK-1131).
    let now = match (slot.active.as_ref(), slot.outgoing.as_ref()) {
        (Some(c), _) => Some((c.is_muted(), c.audio_on())),
        // (A meeting with no media of its own has no mute but the window's.)
        (None, Some(c)) => Some((
            if c.mute_flag().is_some() {
                c.is_muted()
            } else {
                ui.muted
            },
            c.audio_on(),
        )),
        _ => None,
    };
    (ui.muted, ui.has_audio) = back_as_the_call_is(now, (ui.muted, ui.has_audio));
    window_shows_muted(ui.muted);
    window_shows_audio(ui.has_audio);
    let ids = call_ids_with_window(slot);
    let _ = qt.queue(move |mut this| {
        show_call_ids(this.as_mut(), ids);
        this.restore_held_call(ui);
    });
}

/// A held call brought back shows the mute and audio the call has (a
/// click between the hold and now set the call's), its held window's only
/// with no call in the slot (TASK-1131).
fn back_as_the_call_is(call: Option<(bool, bool)>, held_window: (bool, bool)) -> (bool, bool) {
    call.unwrap_or(held_window)
}

/// What the window shows of the call shown, kept with it while it's held.
fn shown_ui(r: &calling::CallRust) -> Ui {
    Ui {
        peer: calling::call_peer().clone(),
        peer_id: calling::call_peer_id().clone(),
        meeting: calling::call_meeting(),
        scheduled: calling::call_scheduled(),
        meet_now: calling::call_meet_now(),
        adhoc: calling::call_adhoc_meeting(),
        group: calling::call_group(),
        has_audio: calling::call_has_audio(),
        muted: calling::call_muted(),
        can_video: calling::call_can_video(),
        can_dtmf: calling::call_can_dtmf(),
        can_share: calling::call_can_share(),
        thread: calling::call_thread_id().clone(),
        roster: r.roster.clone(),
        peer_source: r.presenting.control.peer_source,
        peer_roster: r.presenting.control.peer_roster.clone(),
        processing: Default::default(),
        remote_frame: calling::call_remote_frame().clone(),
        recording_consent: Default::default(),
        muted_by_meeting: calling::call_muted_by_meeting(),
        invite_url: calling::call_invite_url().clone(),
        interp: None,
        stream_json: calling::call_stream_json().clone(),
        capability: None,
        joined: None,
        e2ee: false,
        e2ee_numbers: String::new(),
        content_events: Vec::new(),
        held_for: String::new(),
        share_meeting: calling::call_share_meeting().clone(),
        sharing_server_muted: calling::call_sharing_server_muted(),
        connected_at_ms: calling::call_connected_at_ms(),
    }
}

/// Put the call shown on hold here (call waiting, or Resume of another
/// held call): nothing of it is sent or played, our camera and screen
/// stop, a meeting lets go of its videos, give/take control ends, its
/// Interpreter is saved with it. `first`: there is a call shown. Returns
/// its window state with its mic and Interpreter as they are now.
fn hold_shown(
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
    slot: &mut CallSlot,
    ui: Ui,
    first: bool,
) -> Ui {
    // Another call is taken: a transfer asked in the one shown is off.
    call_transfer::call_off();
    // The first call's mic as it is now (before its hold below
    // touches it): it may have been muted or unmuted while the hold
    // was out, after the window's state was saved.
    let mic_muted = slot
        .active
        .as_ref()
        .map(|c| c.is_muted())
        .or_else(|| slot.outgoing.as_ref().map(|c| c.is_muted()));
    // Whatever the service said, nothing of the first call is sent
    // or played while the second is on (its media's own hold); our
    // camera and screen stop now, before the second call's media
    // exists; a meeting's videos and presentation stop coming.
    // (The camera stays off when it's back, also one that the hold
    // before this stopped.)
    slot.camera_resumes = None;
    if let Some(c) = slot.active.as_mut() {
        c.set_held(true);
        // A Resume of it still out doesn't unhold it.
        c.queue().force_hold();
        if let Err(e) = c.set_camera(false, None) {
            tracing::debug!("call waiting: camera: {}", short_error(&e));
        }
        c.stop_share();
        // A camera or share change still waiting for its answer is
        // let go (the answer goes nowhere while it's held).
        c.cancel_reoffer();
    }
    if let Some(c) = slot.outgoing.as_mut() {
        c.set_held(true);
        c.queue().force_hold();
        if let Err(e) = c.set_camera(false, None) {
            tracing::debug!("call waiting: camera: {}", short_error(&e));
        }
        c.stop_share();
        // A camera or share change still waiting for its answer is
        // let go (the answer goes nowhere while it's held).
        c.cancel_reoffer();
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
        // The second call's roster is told to its media in full.
        let _ = qt.queue(|mut this| this.as_mut().rust_mut().presenting_known.clear());
    }
    // Invitations still on their way were for the first call.
    CALL_GENERATION.fetch_add(1, Ordering::SeqCst);
    let _ = qt.queue(|mut this| this.as_mut().forget_invites());
    // The held meeting's Interpreter stays with it; the second call
    // starts with none.
    let mut ui = ui;
    if first && let Some(muted) = mic_muted {
        ui.muted = muted;
    }
    if first {
        let saved = std::mem::take(&mut *interp().lock().unwrap_or_else(|e| e.into_inner()));
        ui.interp = Some((saved, teams_cli::calling::ai_interpreter::listening_state()));
        teams_cli::calling::ai_interpreter::set_listening(None);
        emit_interpreter(qt);
    }
    ui
}

impl calling::qobject::CallBackend {
    /// Answer the waiting call: the call or meeting goes on hold (a 1:1
    /// call with the service's hold, so the other side hears it; a meeting
    /// locally, as the service's hold is for 1:1 calls) and the window
    /// turns to the second call.
    pub fn accept_waiting_call(mut self: Pin<&mut Self>, with_video: bool) {
        // Called into a meeting: its Join page opens, this call goes on.
        if let Some(ring) = self.rust().call_ids.into_meeting[1].clone() {
            calling::set_call_waiting_json(QString::default());
            self.open_rung_meeting(ring);
            return;
        }
        // An unmute asked of the call now held is dropped: on Resume its
        // mic stays shut until clicked again (no mic opening long after).
        self.as_mut().rust_mut().unmute_pending = None;
        let ui = shown_ui(self.rust());
        // (the call shown's Transferring state stays with it: no switch)
        let transferring = calling::call_transfer() == "transferring";
        calling::set_call_waiting_json(QString::default());
        let qt = self.qt_thread();
        // (The first call's hold is awaited before this one is answered.)
        let asked = LOCKS.asked();
        runtime().spawn(async move {
            // A 1:1 first call's hold (the service's) goes out before the
            // switch, in that call's queue without the slot (TASK-0490);
            // taken back if the switch doesn't happen after all.
            // The waiting call accepted and the first call held for it: the
            // switch goes on only with these two (while the hold is out, the
            // waiting call may hang up and another ring in its place).
            let (hold_first, accepted, first_id) = {
                let mut slot = call_slot().lock().await;
                let accepted = slot.waiting.as_ref().map(waiting_key);
                let first_id = MediaCall::of(&mut slot).and_then(|c| media_call_id(&c));
                (
                    holds_first(
                        accept_blocked(&slot, transferring).is_some(),
                        accepted.is_some(),
                        first_id.is_some(),
                        ui.meeting,
                    ),
                    accepted,
                    first_id,
                )
            };
            let mut first_held = if hold_first {
                Some(hold_or_resume(first_id.as_deref(), true).await)
            } else {
                None
            };
            let held_ok = matches!(first_held, Some(Ok(())));
            let mut undo_hold = |slot: &CallSlot| {
                // The hold failed, and the call goes on after all.
                if let Some(Err(failed)) = first_held.take_if(|held| held.is_err()) {
                    runtime().spawn(failed.put_back());
                }
                // Not if a consult started meanwhile needs the first call held.
                if undoes_hold(held_ok, &slot.consult_state) {
                    let Some(first_id) = first_id.clone() else {
                        return;
                    };
                    // Prepared only while no consult holds it (one may begin
                    // before this resume's turn).
                    runtime().spawn(async move {
                        match resume_if_idle(&first_id).await {
                            Some(Err(e)) => {
                                tracing::warn!("call waiting: resume: {}", short_error(&e))
                            }
                            None => tracing::info!(
                                "call waiting: not resumed (the call changed, or a consult holds it)"
                            ),
                            Some(Ok(())) => {}
                        }
                    });
                }
            };
            let mut slot = call_slot().lock().await;
            // Something began after it rang that the switch would break:
            // it goes on ringing.
            if let Some(why) = accept_blocked(&slot, transferring) {
                undo_hold(&slot);
                if let Some(c) = slot.waiting.as_ref() {
                    tracing::info!(why, "call waiting: not now");
                    let toast = toast_json(
                        &c.caller_name(),
                        &c.caller_id().unwrap_or_default(),
                        c.has_video(),
                        &super::incoming_toast_json(c),
                    );
                    let _ = qt.queue(move |_| {
                        calling::set_call_waiting_json(QString::from(toast.as_str()));
                    });
                }
                return;
            }
            // Only the call that was accepted (not one that rang after it
            // hung up), and only while the first call is still the one
            // held for it.
            let first_now = MediaCall::of(&mut slot).and_then(|c| media_call_id(&c));
            if first_changed(&first_now, &first_id) {
                tracing::info!("call waiting: the first call changed; not switched");
                undo_hold(&slot);
                return;
            }
            let Some(call) = slot
                .waiting
                .take_if(|c| accepted.as_ref() == Some(&waiting_key(c)))
            else {
                tracing::info!("call waiting: the accepted call isn't waiting any more");
                undo_hold(&slot);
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
                first_held
                    .map(|held| held.map_err(|failed| failed.why))
                    .unwrap_or_else(|| Err(anyhow::anyhow!("the first call changed")))
            };
            if let Err(e) = held {
                tracing::warn!("call waiting: hold: {}", short_error(&e));
            }
            let mut ui = hold_shown(&qt, &mut slot, ui, first);
            ui.held_for = first_id.clone().unwrap_or_default();
            let id = call.call_id();
            let (peer, peer_id, video, thread) = (
                call.caller_name(),
                call.caller_id().unwrap_or_default(),
                call.has_video(),
                call.thread_id().unwrap_or_default(),
            );
            if first {
                let held = Held {
                    active: slot.active.take(),
                    outgoing: slot.outgoing.take(),
                    ui,
                    second: id.clone(),
                    superseded_untagged: std::mem::take(&mut slot.superseded_untagged),
                    since_ms: now_ms(),
                };
                push_held(&mut slot, held);
                publish_held(&qt, &slot);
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
            // The meeting its content is saved with (content_share's
            // content_of finds it there by this).
            let held_for = first_id.clone().unwrap_or_default();
            let _ = qt.queue(move |mut this| {
                // The held call's content sharing (Whiteboard, PowerPoint
                // Live, Excel Live, Annotate) waits with it; the second
                // call starts with none.
                if first {
                    let recent = this.rust().content.recent.clone();
                    let mut content = std::mem::take(&mut this.as_mut().rust_mut().content);
                    content.held_for = held_for;
                    this.as_mut().rust_mut().held_content.push(content);
                    this.as_mut().rust_mut().content.recent = recent;
                    this.as_mut().show_content();
                }
                calling::set_call_camera_on(false);
                calling::set_call_sharing(false);
                // The held meeting's sharing rules aren't the second call's.
                calling::set_call_share_meeting(QString::default());
                calling::set_call_sharing_server_muted(false);
                // A town hall's stream player stops (it plays on its own,
                // apart from the call's media).
                calling::set_call_stream_json(QString::default());
                calling::set_call_peer(QString::from(peer.as_str()));
                calling::set_call_peer_id(QString::from(peer_id.as_str()));
                calling::set_call_video_offered(video);
                calling::set_call_meeting(false);
                calling::set_call_scheduled(false);
                calling::set_call_meet_now(false);
                calling::set_call_adhoc_meeting(false);
                calling::set_call_group(false);
                calling::set_call_held(false);
                calling::set_call_hold_failed(false);
                calling::set_call_held_by_peer(false);
                calling::set_call_remote_frame(QString::default());
                // The second call's chat (bubbles); the first's is kept in
                // its Ui for the way back.
                calling::set_call_thread_id(QString::from(thread.as_str()));
                this.as_mut().rust_mut().roster.clear();
                calling::set_call_roster_json(QString::from("[]"));
                this.as_mut().answer_rung(with_video, asked);
            });
        });
    }

    /// Resume a held call (the held-call bar's Resume; Teams' Resume on a
    /// held call's window): the call shown goes on hold in its place, as
    /// for a waiting call (a 1:1 call with the service's hold), and the
    /// held one comes back and is resumed.
    pub fn resume_held_call(self: Pin<&mut Self>, call_id: &QString) {
        let target = call_id.to_string();
        let ui = shown_ui(self.rust());
        let transferring = calling::call_transfer() == "transferring";
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let shown_id = {
                let mut slot = call_slot().lock().await;
                if !held_calls(&slot).any(|h| h.call_id().as_deref() == Some(target.as_str())) {
                    tracing::info!("call waiting: resume: that call isn't held");
                    return;
                }
                if let Some(why) = accept_blocked(&slot, transferring) {
                    tracing::info!(why, "call waiting: resume: not now");
                    return;
                }
                MediaCall::of(&mut slot).and_then(|c| media_call_id(&c))
            };
            let first = shown_id.is_some();
            // The call shown's hold (the service's) goes out first, in its
            // queue without the slot; taken back if the switch doesn't
            // happen after all.
            let first_held = if first && !ui.meeting {
                Some(hold_or_resume(shown_id.as_deref(), true).await)
            } else {
                None
            };
            let undo_hold = |first_held: Option<Result<(), HoldFailed>>| match first_held {
                Some(Ok(())) => {
                    let Some(id) = shown_id.clone() else {
                        return;
                    };
                    runtime().spawn(async move {
                        if let Some(Err(e)) = resume_if_idle(&id).await {
                            tracing::warn!("call waiting: resume: {}", short_error(&e));
                        }
                    });
                }
                // It failed, and the call goes on after all.
                Some(Err(failed)) => {
                    runtime().spawn(failed.put_back());
                }
                None => {}
            };
            let mut slot = call_slot().lock().await;
            let now = MediaCall::of(&mut slot).and_then(|c| media_call_id(&c));
            // (a merge asked while the hold was out waits for its outcome)
            if now != shown_id || accept_blocked(&slot, transferring).is_some() {
                tracing::info!("call waiting: resume: the call shown changed; not switched");
                undo_hold(first_held);
                return;
            }
            let Some(back) = take_held(&mut slot, &target) else {
                tracing::info!("call waiting: resume: the held call is gone");
                undo_hold(first_held);
                return;
            };
            // (Its press is over with it: the Resume below waits for that.)
            if let Some(Err(failed)) = first_held {
                tracing::warn!("call waiting: hold: {}", short_error(&failed.why));
            }
            if first
                && ui.meeting
                && let Some(c) = slot.outgoing.as_ref()
            {
                c.set_held(true);
            }
            let mut ui = hold_shown(&qt, &mut slot, ui, first);
            let held_for = shown_id.clone().unwrap_or_default();
            ui.held_for = held_for.clone();
            if first {
                let held = Held {
                    active: slot.active.take(),
                    outgoing: slot.outgoing.take(),
                    ui,
                    second: Some(target.clone()),
                    superseded_untagged: std::mem::take(&mut slot.superseded_untagged),
                    since_ms: now_ms(),
                };
                push_held(&mut slot, held);
                // Its content sharing waits with it (before the other's
                // comes back: queued in order).
                let _ = qt.queue(move |mut this| {
                    let recent = this.rust().content.recent.clone();
                    let mut content = std::mem::take(&mut this.as_mut().rust_mut().content);
                    content.held_for = held_for;
                    this.as_mut().rust_mut().held_content.push(content);
                    this.as_mut().rust_mut().content.recent = recent;
                    this.as_mut().show_content();
                });
            }
            // The call shown's town hall stream player stops (it plays on
            // its own, apart from the call's media); the held call's comes
            // back with it.
            let _ = qt.queue(|_| calling::set_call_stream_json(QString::default()));
            tracing::info!(
                held = held_count(&slot),
                "call waiting: resuming a held call"
            );
            bring_back(&qt, &mut slot, back, true);
            drop(slot);
            // It's resumed as Resume on it does (toggle_hold): shown resumed
            // only once the service took it; refused, it stays on hold with
            // its Resume, and the status line says why.
            let resumed = set_first_held_in(Some(&target), false).await;
            let _ = qt.queue(move |this| {
                if shown_call_id(this.rust()).as_deref() != Some(target.as_str()) {
                    return;
                }
                match resumed {
                    Ok(()) => calling::set_call_held(false),
                    Err(e) => {
                        tracing::warn!("call waiting: resume: {}", short_error(&e));
                        core_status(QString::from(
                            tr("Hold: %1").replace("%1", &short_error(&e)).as_str(),
                        ));
                    }
                }
            });
        });
    }

    /// Decline the waiting call; the call goes on.
    pub fn decline_waiting_call(self: Pin<&mut Self>) {
        calling::set_call_waiting_json(QString::default());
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
    fn restore_held_call(mut self: Pin<&mut Self>, mut ui: Ui) {
        // Share's rules as the call coming back had them (a 1:1 call has
        // none).
        calling::set_call_share_meeting(if ui.meeting {
            ui.share_meeting.clone()
        } else {
            QString::default()
        });
        calling::set_call_sharing_server_muted(ui.meeting && ui.sharing_server_muted);
        // Its clock, from when it connected (the window stays "connected").
        if ui.connected_at_ms > 0.0 {
            calling::set_call_connected_at_ms(ui.connected_at_ms);
        }
        // What was the second call's goes with it (its transfer too).
        teams_cli::calling::meeting_media::clear_control_role();
        calling::set_call_transfer("");
        self.as_mut().rust_mut().presenting_viewing = None;
        self.as_mut().rust_mut().presenting_known.clear();
        self.as_mut().rust_mut().presenting.control = Default::default();
        self.as_mut().rust_mut().presenting.control.peer_source = ui.peer_source;
        self.as_mut().rust_mut().presenting.control.peer_roster = ui.peer_roster;
        // Its content sharing, as it was.
        let saved = self
            .rust()
            .held_content
            .iter()
            .position(|c| c.held_for == ui.held_for);
        if let Some(mut content) = saved.map(|i| self.as_mut().rust_mut().held_content.remove(i)) {
            content.recent = std::mem::take(&mut self.as_mut().rust_mut().content.recent);
            self.as_mut().rust_mut().content = content;
            self.as_mut().show_content();
        }
        // What happened to it meanwhile, in order.
        if !ui.content_events.is_empty() {
            let events = std::mem::take(&mut ui.content_events);
            let qt = self.qt_thread();
            runtime().spawn(async move {
                for e in events {
                    super::content_share::content_event(&e, &qt).await;
                }
            });
        }
        // Captions and real-time text were the second call's (its words,
        // and a composer that would go to the held call).
        self.as_mut().reset_captions();
        calling::set_call_held_by_peer(false);
        calling::set_call_e2ee(ui.e2ee);
        calling::set_call_e2ee_numbers(QString::from(ui.e2ee_numbers.as_str()));
        calling::set_call_camera_on(false);
        calling::set_call_sharing(false);
        calling::set_call_peer(ui.peer);
        let peer = ui.peer_id.to_string().to_ascii_lowercase();
        calling::set_call_peer_id(ui.peer_id);
        calling::set_call_meeting(ui.meeting);
        calling::set_call_scheduled(ui.scheduled);
        calling::set_call_meet_now(ui.meet_now);
        calling::set_call_adhoc_meeting(ui.adhoc);
        calling::set_call_group(ui.group);
        // (Decided and mirrored by bring_back, under the slot's lock.)
        calling::set_call_has_audio_shown(ui.has_audio);
        // The held call's own microphone (the second call's mute was its).
        calling::set_call_muted_shown(ui.muted);
        calling::set_call_muted_by_meeting(ui.muted_by_meeting);
        calling::set_call_invite_url(ui.invite_url);
        calling::set_call_can_video(ui.can_video);
        calling::set_call_can_dtmf(ui.can_dtmf);
        calling::set_call_can_share(ui.can_share);
        calling::set_call_thread_id(ui.thread);
        // A 1:1 call keeps no roster in the window: what its roster said
        // while held is only for its other side's streams (below).
        let (roster, one_to_one_peer) = held_roster(ui.roster, &peer, ui.meeting);
        let json = serde_json::to_string(&roster).unwrap_or_else(|_| "[]".into());
        self.as_mut().rust_mut().roster = roster;
        calling::set_call_roster_json(QString::from(json.as_str()));
        // A meeting asks for its videos and presentation again (they were
        // let go while it was held).
        self.as_mut().show_processing(ui.processing);
        calling::set_call_remote_frame(ui.remote_frame);
        if ui.meeting {
            self.as_mut().apply_roster(Vec::new());
            if let Some((view, in_lobby)) = ui.joined {
                self.as_mut().show_joined(view, in_lobby);
                // The held call's audio as it's brought back with (decided
                // by bring_back; the view's may be older).
                calling::set_call_has_audio_shown(ui.has_audio);
            } else if let Some(cap) = ui.capability {
                self.as_mut().show_capability(cap, false);
            }
            // Its Interpreter as it was (our language group and balance).
            if let Some((i, listening)) = ui.interp {
                *interp().lock().unwrap_or_else(|e| e.into_inner()) = i;
                teams_cli::calling::ai_interpreter::set_listening(listening);
                emit_interpreter(&self.qt_thread());
            }
            // The town hall's stream as it was playing.
            if !ui.stream_json.is_empty() {
                calling::set_call_stream_json(ui.stream_json);
            }
            // Our raised hand as its roster has it.
            calling::set_call_hand_raised(hand_raised(&self.rust().roster, &core_user_mri()));
            // Its lobby (who waits there changed, or the second call's
            // showed).
            self.as_mut().rust_mut().lobby_people.clear();
            runtime().spawn(refresh_lobby(self.qt_thread()));
        } else if let Some(p) = one_to_one_peer {
            // A 1:1 call on Teams' mixer: its other side's streams as its
            // roster last named them (moved there, or changed, while it
            // was held), asked for again.
            self.as_mut().one_to_one_streams(p);
        }
        // The second call's transcript isn't this one's (its own history
        // loads again when the pane opens).
        self.as_mut().show_transcript(Vec::new(), true);
        calling::set_call_held(true);
        calling::set_call_hold_failed(false);
        calling::set_call_state(QString::from("connected"));
        // Its recording consent: while still needed, its mic, camera and
        // sharing stay off (after the mute state above, so the gate wins).
        self.as_mut().show_recording_consent(ui.recording_consent);
        self.as_mut().call_switched();
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    // TASK-1131: a held call brought back shows the mute and audio the call
    // has now, not its held window's: a click since (on the second call's
    // window) reached the call.
    #[test]
    fn a_call_brought_back_shows_the_mute_it_has_now() {
        // Held muted, the second call unmuted, a click unmuted it before the
        // restore ran.
        assert_eq!(
            back_as_the_call_is(Some((false, true)), (true, true)),
            (false, true),
            "the held window's older mute was shown over the call's"
        );
        // Held unmuted, a click muted it.
        assert_eq!(
            back_as_the_call_is(Some((true, true)), (false, true)),
            (true, true)
        );
        // Its audio the same way.
        assert_eq!(
            back_as_the_call_is(Some((false, false)), (false, true)),
            (false, false)
        );
        assert_eq!(back_as_the_call_is(None, (true, false)), (true, false));
    }

    /// A meeting we were invited into whose recording consent is on: asked
    /// for when `asked` (one runs), else not yet.
    fn invited(asked: bool) -> ActiveCall {
        ActiveCall::invited_for_tests(
            serde_json::json!({ "links": {} }),
            Some(serde_json::json!({ "recordingConsentDetails": {
                "explicitRecordingConsentEnabled": true,
                "consentActivelyRequired": asked,
            } })),
        )
    }

    /// A recording starts in the meeting: our agreement is asked for.
    fn recording_asks() -> serde_json::Value {
        serde_json::json!({ "meetingDetails": { "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true,
            "consentActivelyRequired": true,
        } } })
    }

    // The screen's lock shuts the mics of the calls on hold, and they come
    // back shut; the shown call's is a mute of its own.
    #[test]
    fn a_lock_mutes_the_calls_on_hold() {
        let call = || ActiveCall::invited_for_tests(json!({ "links": {} }), None);
        let mut slot = CallSlot {
            active: Some(call()),
            waiting_held: Some(Held::for_tests(Some(call()), None)),
            held_more: vec![Held::for_tests(Some(call()), None)],
            ..Default::default()
        };
        assert!(held_calls(&slot).all(|h| !h.ui.muted));
        assert!(end_media_at_lock(&mut slot).is_none());
        assert_eq!(held_calls(&slot).count(), 2);
        for held in held_calls(&slot) {
            assert!(held.ui.muted, "it comes back unmuted");
            assert!(held.active.as_ref().unwrap().mic_muted_for_tests());
        }
        assert!(!slot.active.as_ref().unwrap().mic_muted_for_tests());
    }

    // TASK-1321: a placed video call's camera starts only after the consent
    // changes that came while it rang were taken; the window is told what
    // the call has, as after a group call and a transfer.
    #[test]
    fn a_placed_video_calls_camera_waits_for_the_consent_kept_while_it_rang() {
        let calling = include_str!("backend_calling.rs");
        for start in [
            "    pub(super) fn place_and_show(",
            "    pub(super) fn start_group_call_as(",
        ] {
            let body = &calling[calling.find(start).unwrap()..];
            let body = &body[..body.find("\n    }\n").unwrap()];
            let at = |what: &str| {
                body.find(what)
                    .unwrap_or_else(|| panic!("{start} has no {what}"))
            };
            let taken = at("adopt_early_consent_placed(&mut slot, &mut call);");
            let stored = at("slot.outgoing = Some(call);");
            assert!(taken < stored);
            assert!(stored < at("tell_stored_consent(&qt, &slot);"));
            if let Some(camera) = body.find("call.set_camera(true") {
                assert!(taken < camera, "the camera starts before the kept consent");
                assert!(
                    body[taken..camera].contains("&& !call.recording_consent_required()"),
                    "the camera starts unasked"
                );
            }
        }
        // Told also when nothing changed since the reply, which can ask.
        let backend = include_str!("backend.rs");
        let tell = &backend[backend.find("fn tell_stored_consent(").unwrap()..];
        let tell = &tell[..tell.find("\n}\n").unwrap()];
        assert!(tell.contains("show_recording_consent(state)"));
    }

    // TASK-1321: a transfer's new call that asks our agreement is muted
    // from the reply on, whatever the old call was, and the window and the
    // others see it muted.
    #[test]
    fn a_transfers_new_call_that_asks_is_shown_and_told_muted() {
        let calling = include_str!("backend_calling.rs");
        let transfer = &calling[calling.find("pub(super) async fn take_transfer(").unwrap()..];
        let transfer: String = transfer[..transfer.find("\n}\n").unwrap()]
            .split_whitespace()
            .collect();
        let order = [
            "mute.load(Ordering::SeqCst))||call.recording_consent_required();call.set_muted(muted);",
            "adopt_early_consent_placed(&mutslot,&mutcall);",
            "letmuted=slot.transfer_hand_over(&mute)||call.recording_consent_required();",
            "lettell=call.take_over_mute(muted);",
            "settle_start_gated(",
            "slot.outgoing=Some(call);",
            "show_started_mute(&qt,muted);",
            "tell_stored_consent(&qt,&slot);",
            "drop(slot);",
        ];
        let mut from = 0;
        for step in order {
            let at = transfer[from..]
                .find(step)
                .unwrap_or_else(|| panic!("missing, or too early: {step}"));
            from += at + step.len();
        }
    }

    // TASK-1324: a consult takes its own recording consent while it's a
    // consult (nobody can be asked yet: its mic stays shut), and the window
    // is told it in the step that makes the consult the call shown.
    #[test]
    fn a_consults_recording_consent_is_taken_and_told_when_its_the_call() {
        let backend = include_str!("backend.rs");
        let calling = include_str!("backend_calling.rs");
        let body = |text: &'static str, start: &str, end: &str| {
            let from = &text[text.find(start).unwrap()..];
            &from[..from.find(end).unwrap()]
        };
        let in_order = |text: &str, steps: &[&str]| {
            let mut from = 0;
            for step in steps {
                let at = text[from..].find(step);
                from += at.unwrap_or_else(|| panic!("missing, or too early: {step}")) + step.len();
            }
        };
        // Its events reach it, also while it rings.
        let elsewhere = body(backend, "\nfn consent_elsewhere(", "\n}\n");
        assert!(elsewhere.contains("let consult = slot.consult.as_mut();"));
        assert!(elsewhere.contains("preheat, consult]"));
        assert!(elsewhere.contains("own(slot.consult_tag.as_deref())"));
        // Answered: what came while it rang, before its mic can open.
        in_order(
            body(calling, "    pub fn consult_call(", "\n    }\n"),
            &[
                "adopt_early_consent_placed(&mut slot, &mut call);",
                "settle_start_gated(",
                "first_takes_window_mute(&slot);",
                "slot.consult = Some(call);",
            ],
        );
        // A click on Unmute meanwhile, before any call is unmuted.
        in_order(
            body(calling, "    fn mute_to(", "\n    }\n"),
            &[
                "if !muted && consult_blocks(&slot) {",
                "show_consult_muted(&qt, &slot);",
                "return;",
                "call.set_muted(muted);",
            ],
        );
        // It becomes the call: merged, or the held call ended.
        in_order(
            body(calling, "    pub fn consult_merge(", "\n    }\n"),
            &[
                "slot.outgoing = slot.consult.take();",
                "tell_stored_consent(&qt, &slot);",
                "drop(slot);",
            ],
        );
        in_order(
            &backend[backend
                .find("the held call ended; the consult call carries on")
                .unwrap()..],
            &[
                "slot.outgoing = Some(consult);",
                "tell_stored_consent(qt, &slot);",
                "drop(slot);",
            ],
        );
    }

    // TASK-1321: when OST can't be sure what a call was told, it asks. Kept
    // changes don't age while a call rings, another call's stay for it, and
    // one let go for want of room makes its call ask, unless something
    // newer says it needn't.
    #[test]
    fn a_call_that_lost_a_kept_change_asks() {
        let other = serde_json::json!({ "meetingDetails": {
            "meetingCapability": { "isRecapEnabled": true } } });
        let not_asked = serde_json::json!({ "meetingDetails": { "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true,
            "consentActivelyRequired": false,
        } } });
        for (last, required) in [(&other, true), (&not_asked, false)] {
            let mut slot = CallSlot::default();
            let mut call = invited(false).tagged_for_tests(Some("aaaaaaaaaaaa"));
            let tag = "aaaaaaaaaaaa".to_string();
            slot.keep_early_consent(tag.clone(), &recording_asks().to_string());
            slot.keep_early_consent("bbbbbbbbbbbb".into(), &recording_asks().to_string());
            for _ in 0..6 {
                slot.keep_early_consent(tag.clone(), &other.to_string());
            }
            assert!(slot.early_consent_lost.is_empty());
            slot.keep_early_consent(tag.clone(), &last.to_string());
            assert_eq!(slot.early_consent_lost, [tag]);
            super::super::adopt_early_consent(&mut slot, &mut call);
            assert_eq!(call.recording_consent_required(), required);
            assert!(slot.early_consent_lost.is_empty());
            let left: Vec<&str> = slot.early_consent.iter().map(|(t, _)| t.as_str()).collect();
            assert_eq!(left, ["bbbbbbbbbbbb"], "another call's change was dropped");
        }
    }

    // TASK-1321: a recording consent change is taken by the call it is for
    // also while another is shown: the main meeting on hold for a breakout
    // room or waiting in its lobby, the meeting a move is leaving (it still
    // sends), the pre-join's preheated call. Before, the handlers for those
    // calls ended the event, and back in the meeting nobody was asked.
    #[test]
    fn a_consent_change_reaches_its_call_when_another_is_shown() {
        let backend = include_str!("backend.rs");
        let body = |start: &str| {
            let text = &backend[backend.find(start).unwrap()..];
            &text[..text.find("\n}\n").unwrap()]
        };
        let elsewhere = body("\nfn consent_elsewhere(");
        for place in [
            "slot.held_main.as_mut()",
            "slot.lobby_return.as_mut()",
            "slot.moved_from.as_mut()",
            "slot.preheat.as_mut()",
        ] {
            assert!(elsewhere.contains(place), "{place} isn't looked at");
        }
        assert!(elsewhere.contains("[held, lobby, slot.moved_from.as_mut(), preheat, consult]"));
        assert!(elsewhere.contains("placed_consent(call, v)"));
        assert!(elsewhere.contains("slot.keep_early_consent("));
        // Its mic is shut there, whichever call it is.
        let placed = body("\nfn placed_consent(");
        assert!(
            placed.contains("if changed && call.recording_consent_required() && !was {")
                && placed.contains("call.set_muted(true);")
        );
        // Before any handler that ends at such a call's other news.
        let event = body("\nasync fn on_call_event(");
        let taken = event.find("&& consent_elsewhere(").unwrap();
        for handler in [
            "slot.consult_tag.as_deref() == Some(tag.as_str())",
            "call_replacement::is_left_event(",
            "slot.preheat.as_mut().filter(",
            ".lobby_return",
            ".held_main",
        ] {
            assert!(
                taken < event.find(handler).unwrap(),
                "{handler} comes first"
            );
        }
    }

    /// The code from `from` on, up to where the call `call` goes into the
    /// slot: under one lock it takes its kept consent changes first, then
    /// the window's mute, is resumed, and only then read for the window.
    fn takes_its_kept_consent_first(source: &str, from: &str, call: &str, resume: bool) {
        let way = &source[source.find(from).unwrap_or_else(|| panic!("no {from}"))..];
        let stored = way.find(&format!("slot.outgoing = Some({call});")).unwrap();
        let locked = way[..stored].rfind("call_slot().lock().await;").unwrap();
        let way = &way[locked..stored];
        let at = |step: String| {
            way.find(&step)
                .unwrap_or_else(|| panic!("not there: {step}"))
        };
        let taken = at(format!(
            "adopt_early_consent_placed(&mut slot, &mut {call});"
        ));
        let shown = at(format!("as_window_shows(&{call}, {resume});"));
        assert!(taken < shown, "resumed before the consent is read");
        assert!(shown < at(format!("JoinedView::of(&{call})")));
    }

    // TASK-1321: leaving the room is awaited while the main meeting is in no
    // slot. A recording that begins to ask just then shuts its mic before
    // it's resumed, not only once the window shows the meeting again.
    #[test]
    fn back_from_a_room_the_meeting_takes_its_kept_consent_before_its_resumed() {
        takes_its_kept_consent_first(
            include_str!("backend_calling.rs"),
            "    pub fn leave_room(",
            "main",
            true,
        );
    }

    // The same, let in from the main meeting's lobby.
    #[test]
    fn let_in_from_its_lobby_the_meeting_takes_its_kept_consent_first() {
        takes_its_kept_consent_first(
            include_str!("backend.rs"),
            "// The main meeting we're going back to, held in its lobby while we",
            "call",
            false,
        );
    }

    // The same, when the room ends while the lobby still holds us.
    #[test]
    fn the_room_ended_the_meeting_in_its_lobby_takes_its_kept_consent_first() {
        takes_its_kept_consent_first(
            include_str!("backend.rs"),
            "if let Some(id) = ended_id.clone() {",
            "call",
            false,
        );
    }

    // TASK-1200: a meeting we were invited into (answered) takes its
    // recording consent as a joined one does. When the meeting asks our
    // agreement, the call is muted under the slot's lock, before the
    // window hears of it; nothing opens its mic until we agree.
    #[test]
    fn an_answered_meetings_consent_shuts_its_mic_under_the_lock() {
        let mut slot = CallSlot {
            active: Some(invited(false)),
            ..Default::default()
        };
        assert!(!consent_blocks(&slot));
        let state = super::super::consent_update(&mut slot, &recording_asks())
            .expect("the answered call's recording consent wasn't read");
        assert!(state.0.required(state.1));
        let call = slot.active.as_ref().unwrap();
        assert!(call.mic_muted_for_tests(), "the mic stayed open");
        assert!(consent_blocks(&slot), "an unmute could open the mic");
        // The same again: nothing new, nothing shown again.
        assert!(super::super::consent_update(&mut slot, &recording_asks()).is_none());

        // Someone else's agreement isn't ours.
        let theirs = serde_json::json!({ "body": { "participants": { "8:orgid:abc": {
            "publishedStates": [{ "stateType": "consentToRecording" }] } } } });
        assert!(super::super::consent_update(&mut slot, &theirs).is_none());
        assert!(consent_blocks(&slot));

        // Ours: the mic may open again (a click, or the prompt's Yes).
        let ours = serde_json::json!({ "body": { "participants": { "8:orgid:me": {
            "publishedStates": [{ "stateType": "consentToRecording" }] } } } });
        let state = super::super::consent_update(&mut slot, &ours).unwrap();
        assert!(!state.0.required(state.1));
        assert!(!consent_blocks(&slot));

        // Answered while it asks: the window shows it from the attach.
        let slot = CallSlot {
            active: Some(invited(true)),
            ..Default::default()
        };
        assert!(consent_blocks(&slot));
        assert!(shown_consent(&slot).0.required(shown_consent(&slot).1));
        // No call: nothing.
        let mut slot = CallSlot::default();
        assert!(super::super::consent_update(&mut slot, &recording_asks()).is_none());
        assert_eq!(shown_consent(&slot), Default::default());
    }

    // TASK-1200: a held answered meeting takes its own consent update (the
    // shown call's stays as it was); held, it's muted, and Resume reads the
    // consent from the call and asks.
    #[test]
    fn a_held_answered_meeting_takes_its_consent_and_resume_asks() {
        let mut held = Held {
            active: Some(invited(false)),
            outgoing: None,
            ui: Ui::default(),
            second: None,
            superseded_untagged: false,
            since_ms: 0,
        };
        let mut slot = CallSlot {
            active: Some(ActiveCall::invited_for_tests(
                serde_json::json!({ "links": {} }),
                None,
            )),
            ..Default::default()
        };
        assert!(
            held_consent(&mut held, &recording_asks()),
            "the held answered call's consent wasn't read"
        );
        assert!(held.ui.muted, "brought back unmuted");
        assert!(held.active.as_ref().unwrap().mic_muted_for_tests());
        // The call shown is another: its consent and mic are untouched.
        assert!(!consent_blocks(&slot));
        assert!(!slot.active.as_ref().unwrap().mic_muted_for_tests());
        assert!(!held_consent(&mut held, &recording_asks()), "nothing new");

        // Brought back: the window takes the call's consent and asks.
        slot.active = held.active.take();
        let (details, consent) = shown_consent(&slot);
        assert!(details.required(consent));
        let source = include_str!("call_waiting.rs");
        let back = &source[source.find("fn bring_back(").unwrap()..];
        let back = &back[..back.find("\n}\n").unwrap()];
        let restored = back.find("slot.active = held.active;").unwrap();
        let read = back
            .find("ui.recording_consent = shown_consent(slot);")
            .expect("Resume reads the consent of the call brought back");
        assert!(restored < read);
        let restore = &source[source.find("fn restore_held_call(").unwrap()..];
        assert!(restore.contains("show_recording_consent(ui.recording_consent)"));

        // The prompt is drawn for an answered meeting too (its window isn't
        // a joined meeting's), whenever the meeting's consent is on.
        let window = include_str!("../qml/CallWindow.qml");
        let prompt = &window[window.find("id: recordingConsent").unwrap()..];
        let visible = prompt.lines().nth(1).unwrap();
        assert!(
            visible.contains("(win.meeting || win.calls.callRecordingConsentEnabled)"),
            "{visible}"
        );
    }

    /// A call on hold whose recording consent is `c`'s.
    fn held_asks(held: &Held) -> bool {
        held.active.as_ref().map_or_else(
            || held.outgoing.as_ref().unwrap().recording_consent_required(),
            ActiveCall::recording_consent_required,
        )
    }

    /// An update that names no call, as the push channel gives it, handled
    /// as on_call_event does: the held call's if it says so, else the
    /// consent the window is told.
    fn untagged(slot: &mut CallSlot, body: serde_json::Value) -> Option<bool> {
        let v = json!({ "callAgentPath": "conversation/conversationUpdate/", "body": body });
        assert!(
            held_calls(slot).all(|h| !held_owns(h, &v, None)),
            "the held call took it, and the one shown never heard of it"
        );
        super::super::consent_event(slot, None, &v.to_string(), &v).map(|(d, c)| d.required(c))
    }

    /// The slot with `shown` and one call on hold.
    fn beside(shown: ActiveCall, held: Held) -> CallSlot {
        CallSlot {
            active: Some(shown),
            waiting_held: Some(held),
            ..Default::default()
        }
    }

    // An answered call shown while a meeting is on hold: an update that
    // names no call went to the held meeting, whose recording it was taken
    // for. The answered call's mic stayed open, and nobody was asked.
    #[test]
    fn a_recording_that_names_no_call_asks_in_the_call_shown_and_the_held_one() {
        let _server = teams_cli::test_support::MockServer::start();
        let meeting = teams_cli::calling::outgoing::test_call::call();
        let mut slot = beside(invited(false), Held::for_tests(None, Some(meeting)));
        slot.held_more = vec![Held::for_tests(Some(invited(false)), None)];
        assert_eq!(untagged(&mut slot, recording_asks()), Some(true));
        let shown = slot.active.as_ref().unwrap();
        assert!(shown.recording_consent_required());
        assert!(shown.mic_muted_for_tests(), "the mic stayed open");
        assert_eq!(held_count(&slot), 2);
        for held in held_calls(&slot) {
            assert!(held_asks(held), "Resume wouldn't ask");
            assert!(held.ui.muted, "brought back unmuted");
        }
    }

    // The same with a meeting shown and an answered call on hold.
    #[test]
    fn a_recording_that_names_no_call_asks_in_a_held_answered_call_too() {
        let _server = teams_cli::test_support::MockServer::start();
        let mut slot = CallSlot {
            outgoing: Some(teams_cli::calling::outgoing::test_call::call()),
            waiting_held: Some(Held::for_tests(Some(invited(false)), None)),
            ..Default::default()
        };
        assert_eq!(untagged(&mut slot, recording_asks()), Some(true));
        assert!(consent_blocks(&slot));
        let held = slot.waiting_held.as_ref().unwrap();
        assert!(held_asks(held) && held.ui.muted);
        assert!(held.active.as_ref().unwrap().mic_muted_for_tests());
    }

    // Whose recording ended can't be told: both go on asking.
    #[test]
    fn a_recordings_end_that_names_no_call_opens_neither() {
        let mut slot = beside(invited(true), Held::for_tests(Some(invited(true)), None));
        let ended = json!({ "meetingDetails": { "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true,
            "consentActivelyRequired": false,
        } } });
        assert_eq!(untagged(&mut slot, ended.clone()), None);
        assert!(consent_blocks(&slot), "another call's end opened this one");
        assert!(held_asks(slot.waiting_held.as_ref().unwrap()));
        // With no call on hold it's the call shown's, all of it.
        slot.waiting_held = None;
        assert_eq!(untagged(&mut slot, ended), Some(false));
        assert!(!consent_blocks(&slot));
    }

    // Nor whose question we agreed to: neither counts as agreed.
    #[test]
    fn an_agreement_that_names_no_call_counts_in_neither() {
        let mut slot = beside(invited(true), Held::for_tests(Some(invited(true)), None));
        let agreed = json!({ "participants": { "8:orgid:me": {
            "publishedStates": [{ "stateType": "consentToRecording" }] } } });
        assert_eq!(untagged(&mut slot, agreed.clone()), None);
        assert!(consent_blocks(&slot), "agreed in a call never asked in");
        assert!(held_asks(slot.waiting_held.as_ref().unwrap()));
        slot.waiting_held = None;
        assert_eq!(untagged(&mut slot, agreed), Some(false));
    }

    // Without a tag, only its own id gives the call shown an update whole.
    // One with an id nobody here knows may still be its own: its question is
    // put, in a held call too; its end, or an agreement, opens nothing.
    #[test]
    fn an_untagged_consent_with_an_unknown_call_id_only_asks() {
        use teams_cli::calling::outgoing::test_call;
        let _server = teams_cli::test_support::MockServer::start();
        let of = |id: &str, asks: bool| {
            json!({ "debugContent": { "callId": id }, "meetingDetails": {
                "recordingConsentDetails": {
                    "explicitRecordingConsentEnabled": true,
                    "consentActivelyRequired": asks,
                } } })
        };
        let me = test_call::me_mri();
        let agreed = json!({ "debugContent": { "callId": "another" }, "participants": {
            me: { "publishedStates": [{ "stateType": "consentToRecording" }] },
        } });
        for held in [false, true] {
            let mut slot = CallSlot {
                outgoing: Some(test_call::call()),
                waiting_held: held.then(|| Held::for_tests(Some(invited(false)), None)),
                ..Default::default()
            };
            let own = test_call::CALL_ID;
            assert_eq!(untagged(&mut slot, of(own, true)), Some(true));
            assert_eq!(untagged(&mut slot, of(own, false)), Some(false));
            if let Some(held) = &slot.waiting_held {
                assert!(!held_asks(held), "the call shown's went to the held one");
            }
            assert_eq!(
                untagged(&mut slot, of("another", true)),
                Some(true),
                "a question with an unknown id was dropped"
            );
            assert_eq!(untagged(&mut slot, of("another", false)), None);
            assert_eq!(untagged(&mut slot, agreed.clone()), None);
            assert!(consent_blocks(&slot), "opened by an unknown call's news");
            if let Some(held) = &slot.waiting_held {
                assert!(held_asks(held) && held.ui.muted, "Resume wouldn't ask");
            }
        }
        // An answered call shown, known by no id: muted and asked too.
        let mut slot = CallSlot {
            active: Some(invited(false)),
            ..Default::default()
        };
        assert_eq!(untagged(&mut slot, of("another", true)), Some(true));
        assert!(slot.active.as_ref().unwrap().mic_muted_for_tests());
    }

    // TASK-1200, as Teams' mixin has it for every call kind (the call's own
    // data, no call type): an answered 1:1 call without consent data keeps
    // its mic usable and no prompt is drawn; one with it is gated AND
    // drawn, so there's always a way to agree (never a locked mic alone).
    #[test]
    fn an_answered_one_to_one_call_is_gated_only_by_its_own_data() {
        // The window draws the prompt for a meeting, or whenever the
        // call's consent is on (CallWindow's rule, checked below).
        let drawn = |meeting: bool, slot: &CallSlot| meeting || shown_consent(slot).0.enabled;
        let mut slot = CallSlot {
            active: Some(ActiveCall::invited_for_tests(
                serde_json::json!({ "links": {} }),
                None,
            )),
            ..Default::default()
        };
        assert!(
            !consent_blocks(&slot),
            "a 1:1 call without consent data was gated"
        );
        assert!(!drawn(false, &slot));
        // A recording notice with no consent data: none of it asked.
        assert!(
            super::super::consent_update(&mut slot, &serde_json::json!({ "body": {} })).is_none()
        );
        assert!(!consent_blocks(&slot));

        // With its data, asked: gated, and the prompt is drawn.
        let slot = CallSlot {
            active: Some(invited(true)),
            ..Default::default()
        };
        assert!(consent_blocks(&slot));
        assert!(drawn(false, &slot), "gated with no prompt to agree");
        let window = include_str!("../qml/CallWindow.qml");
        let prompt = &window[window.find("id: recordingConsent").unwrap()..];
        assert!(
            prompt
                .lines()
                .nth(1)
                .unwrap()
                .contains("visible: (win.meeting || win.calls.callRecordingConsentEnabled) &&")
        );
    }

    // TASK-1200: when the meeting asks while mic, camera and sharing are
    // all on, all three stop (the mic at once, under the slot's lock:
    // consent_update, tested above; we don't wait for the server's mute as
    // Teams does for 5 s); every later press asks again while it stands
    // (declined too); after Yes only what was asked for opens.
    #[test]
    fn the_consent_gate_stops_all_three_and_yes_opens_only_what_was_asked() {
        let calling = include_str!("backend_calling.rs");
        let show = &calling[calling
            .find("pub(super) fn show_recording_consent(")
            .unwrap()..];
        let show = &show[..show.find("\n    }\n").unwrap()];
        let flip = &show[show.find("if required && !was {").unwrap()..];
        for stop in [
            "if calling::call_camera_on() {\n                self.as_mut().toggle_camera();",
            "if calling::call_sharing() {\n                self.as_mut().toggle_share();",
            "if !calling::call_muted() {\n                self.as_mut().mute_mic();",
        ] {
            assert!(flip.contains(stop), "{stop}");
        }
        // Each press asks while it stands: the mic, the camera, sharing.
        let mute_to = &calling[calling.find("    fn mute_to(").unwrap()..];
        assert!(mute_to.starts_with(
            "    fn mute_to(mut self: Pin<&mut Self>, muted: bool) {\n        if !muted && calling::call_recording_consent_required() {\n            self.as_mut().ask_recording_consent(\"mic\");\n            return;"
        ));
        assert!(calling.contains("if on && calling::call_recording_consent_required() {"));
        // After Yes: what was asked, nothing else.
        let answer = &calling[calling.find("    pub fn recording_consent(").unwrap()..];
        let answer = &answer[..answer.find("\n    }\n").unwrap()];
        let after = &answer[answer
            .find("if !agree {\n                    return;")
            .unwrap()..];
        assert_eq!(after.matches("toggle_camera()").count(), 1);
        assert!(
            after.contains(
                "\"camera\" if !calling::call_camera_on() => this.as_mut().toggle_camera()"
            )
        );
        assert!(after.contains("\"mic\" if calling::call_muted() => this.as_mut().toggle_mute()"));
        assert_eq!(after.matches("toggle_mute()").count(), 1);
        assert_eq!(after.matches("start_share(").count(), 1);
    }

    // TASK-1200: a consent change that comes while the call is answered
    // (after the attach's answer, before the call is stored) is kept by its
    // tag and taken by that call as it's stored, muting it there; another
    // call's kept change isn't its own.
    #[test]
    fn a_consent_change_while_answering_is_kept_for_the_call() {
        let mut slot = CallSlot::default();
        let asks = recording_asks();
        let json = asks.to_string();
        assert!(
            super::super::consent_event(&mut slot, Some("a1b2c3d4e5f6".into()), &json, &asks)
                .is_none()
        );
        // (Another call's, and one with no tag: not ours.)
        let theirs = serde_json::json!({ "meetingDetails": { "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": false } } });
        super::super::consent_event(
            &mut slot,
            Some("ffffffffffff".into()),
            &theirs.to_string(),
            &theirs,
        );
        super::super::consent_event(&mut slot, None, &json, &asks);
        let mut call = invited(false);
        assert!(!call.recording_consent_required());
        super::super::adopt_early_consent(&mut slot, &mut call);
        assert!(
            call.recording_consent_required(),
            "a consent change while answering was lost"
        );
        let (details, _) = call.recording_consent();
        assert!(details.enabled, "another call's change was taken");
        // Taken once: none left for a later call.
        let mut later = invited(false);
        super::super::adopt_early_consent(&mut slot, &mut later);
        assert!(!later.recording_consent_required());

        // Stored as the answer stores it: the kept changes are taken under
        // the slot's lock before the camera, the mute and the window's
        // consent are decided, and the window is told there, from the
        // call's state then (an event after it queues after it).
        let calling = include_str!("backend_calling.rs");
        let answer = &calling[calling.find("    pub(super) fn answer_rung(").unwrap()..];
        let block = &answer[answer.find("let stored = {").unwrap()..];
        let block = &block[..block.find("\n                    };\n").unwrap()];
        let at = |s: &str| {
            block
                .find(s)
                .unwrap_or_else(|| panic!("not in the store block: {s}"))
        };
        let lock = at("let mut slot = call_slot().lock().await;");
        let adopt = at("adopt_early_consent(&mut slot, &mut active);");
        let needed = at("let consent_needed = active.recording_consent_required();");
        let camera = at("&& !consent_needed");
        let read = at("let consent = active.recording_consent();");
        let shown = at("show_recording_consent(consent)");
        let stored = at("slot.active = Some(active);");
        assert!(lock < adopt && adopt < needed && needed < camera);
        assert!(
            read < shown && shown < stored,
            "the window is told after the lock"
        );
        assert!(
            !answer[..answer.find("let stored = {").unwrap()].contains("set_camera(true"),
            "the camera starts before the consent is decided"
        );
        // And an event's change is queued while the slot is still held.
        let backend = include_str!("backend.rs");
        let event = &backend[backend.find("if let Some(state) = consent_event(").unwrap()..];
        let queued = event.find("show_recording_consent(state)").unwrap();
        assert!(queued < event.find("drop(slot);").unwrap());
    }

    // TASK-1200: a consent change tagged for another call (one answered
    // while this one is still in the slot, such as a transfer's
    // replacement) is kept for that call: the call here isn't gated by it,
    // and the other takes it once stored. So it is when the call here was
    // answered from an invitation without a call id: it has a tag of its own
    // too. One without a tag is taken here.
    #[test]
    fn another_calls_consent_change_is_kept_for_it_not_taken_here() {
        // A in the slot (tag a1b2c3d4e5f6); B being answered (bbbbbbbbbbbb).
        let mut slot = CallSlot {
            active: Some(invited(false)),
            ..Default::default()
        };
        let asks = recording_asks();
        let json = asks.to_string();
        assert!(
            super::super::consent_event(&mut slot, Some("bbbbbbbbbbbb".into()), &json, &asks)
                .is_none()
        );
        let a = slot.active.as_ref().unwrap();
        assert!(
            !a.recording_consent_required(),
            "the call here was gated by another call's consent"
        );
        assert!(!a.mic_muted_for_tests());
        assert!(!consent_blocks(&slot));
        // B, stored after it, takes it.
        let mut b = invited(false).tagged_for_tests(Some("bbbbbbbbbbbb"));
        super::super::adopt_early_consent(&mut slot, &mut b);
        assert!(
            b.recording_consent_required(),
            "B never heard of its consent"
        );

        // A's own tag, in either case: taken by A.
        assert!(
            super::super::consent_event(&mut slot, Some("A1B2C3D4E5F6".into()), &json, &asks)
                .is_some()
        );
        assert!(consent_blocks(&slot));
        // No tag on the event: taken here, as before.
        let mut slot = CallSlot {
            active: Some(invited(false)),
            ..Default::default()
        };
        assert!(super::super::consent_event(&mut slot, None, &json, &asks).is_some());
        // The call here had no call id in its invitation: B's is still B's.
        // Taken here, B's mic and camera went on unasked, and this call was
        // shut for a recording that isn't its own.
        let own = tag_without_an_id(1);
        let mut slot = CallSlot {
            active: Some(invited(false).tagged_for_tests(own.as_deref())),
            ..Default::default()
        };
        assert!(
            super::super::consent_event(&mut slot, Some("bbbbbbbbbbbb".into()), &json, &asks)
                .is_none(),
            "a call without an id took another call's consent"
        );
        let a = slot.active.as_ref().unwrap();
        assert!(!a.recording_consent_required() && !a.mic_muted_for_tests());
        let mut b = invited(false).tagged_for_tests(Some("bbbbbbbbbbbb"));
        super::super::adopt_early_consent(&mut slot, &mut b);
        assert!(
            b.recording_consent_required(),
            "B never heard of its consent"
        );
        // Its own have its tag: it's asked by them.
        assert!(super::super::consent_event(&mut slot, own, &json, &asks).is_some());
        assert!(consent_blocks(&slot));
        // (Were a call without a tag, no event with one would be its own.)
        slot.active = Some(invited(false).tagged_for_tests(None));
        assert!(!super::super::tag_owns(&slot, "bbbbbbbbbbbb"));
    }

    /// The callback tag of an invitation that names no call id, the `n`th of
    /// them (by its link).
    fn tag_without_an_id(n: u8) -> Option<String> {
        let push = serde_json::json!({ "callNotification": { "links": {
            "attach": format!("https://cc.example/attach/{n}") } } });
        let call = IncomingCall::parse(&push.to_string()).expect("an invitation");
        assert_eq!(call.call_id(), None);
        call.callback_tag()
    }

    // TASK-1200: an invitation that names no call id has a tag too, from its
    // link, so a recording that asks while it's being answered is kept for
    // it and for no other such call (it was nobody's, and the call was
    // stored unasked).
    #[test]
    fn what_asks_while_a_call_without_an_id_is_answered_is_kept_for_it() {
        let (a, b) = (tag_without_an_id(1), tag_without_an_id(2));
        assert!(a.is_some() && b.is_some(), "a call without a tag");
        // With no call here, and with another one still in the slot.
        for shown in [None, Some(invited(false))] {
            let mut slot = CallSlot {
                active: shown,
                ..Default::default()
            };
            let asks = recording_asks();
            super::super::consent_event(&mut slot, a.clone(), &asks.to_string(), &asks);
            assert!(!consent_blocks(&slot), "the call here was asked for it");
            let mut other = invited(false).tagged_for_tests(b.as_deref());
            super::super::adopt_early_consent(&mut slot, &mut other);
            assert!(!other.recording_consent_required(), "taken by another call");
            let mut call = invited(false).tagged_for_tests(a.as_deref());
            super::super::adopt_early_consent(&mut slot, &mut call);
            assert!(
                call.recording_consent_required(),
                "the recording asks nobody"
            );
        }
    }

    // TASK-1200: a camera or share the window hears of only after the
    // recording began asking (the call has stopped it by then) is told to
    // the call as stopped and shown off; and what a call starts with is
    // shown as the call has it, in the order of its changes (Codex on
    // #1139). (Read in the source: the window is a QObject of a running Qt
    // application.)
    #[test]
    fn a_start_the_window_hears_of_too_late_is_shown_off() {
        let calling = include_str!("backend_calling.rs");
        let body = |start: &str| {
            let from = &calling[calling.find(start).unwrap_or_else(|| panic!("no {start}"))..];
            &from[..from.find("\n    }\n").unwrap()]
        };
        let in_order = |text: &str, steps: &[&str]| {
            let mut from = 0;
            for step in steps {
                let at = text[from..].find(step);
                from += at.unwrap_or_else(|| panic!("missing, or too early: {step}")) + step.len();
            }
        };
        in_order(
            body("    pub(super) fn show_call_camera("),
            &[
                "calling::set_call_camera_on(on);",
                "if on && calling::call_recording_consent_required() {",
                "self.as_mut().toggle_camera();",
                "calling::set_call_camera_on(false);",
                "return;",
            ],
        );
        in_order(
            body("    pub(super) fn show_call_sharing("),
            &[
                "calling::set_call_sharing(on);",
                "if on && calling::call_recording_consent_required() {",
                "self.as_mut().toggle_share();",
                "calling::set_call_sharing(false);",
            ],
        );
        // Every share start is shown through it.
        for shown in [
            "calling::set_call_sharing(true)",
            "calling::set_call_sharing(s)",
        ] {
            assert!(!calling.contains(shown), "a share shown unchecked: {shown}");
        }
        // The answered call: its camera read again under the lock, after
        // everything it waited for.
        in_order(
            body("    pub(super) fn answer_rung("),
            &[
                "slot.active = Some(active);",
                "let slot = call_slot().lock().await;",
                ".map_or(camera, |c| c.camera_on());",
                "this.as_mut().show_answered_camera(camera, camera_now);",
                "drop(slot);",
            ],
        );
        in_order(
            body("    pub(super) fn show_answered_camera("),
            &[
                "self.as_mut().show_call_camera(started);",
                "if started && !now && calling::call_camera_on() {",
                "self.as_mut().toggle_camera();",
                "calling::set_call_camera_on(false);",
            ],
        );
        // The placed call: shown before the slot is let go.
        in_order(
            body("    pub(super) fn place_and_show("),
            &[
                "adopt_early_consent_placed(&mut slot, &mut call);",
                "let camera = camera && call.camera_on();",
                "slot.outgoing = Some(call);",
                "tell_stored_consent(&qt, &slot);",
                "this.as_mut().show_call_camera(camera);",
                "drop(slot);",
            ],
        );
        // A join shows what was read before its call was stored: the consent
        // it has now is told after that, whether or not a change was kept.
        let replay = &calling[calling.find("async fn replay_early_rosters(").unwrap()..];
        in_order(
            &replay[..replay.find("\n}\n").unwrap()],
            &[
                "consent_update(&mut slot, &v)",
                "\n        }\n",
                "if tag.is_some() {",
                "tell_stored_consent(&qt, &slot);",
            ],
        );
    }

    // TASK-1200: an answer to the recording question goes to the call it was
    // given in and to no other (Codex on #1139). The placed call A ends
    // while its Yes is out, and the answered call B is in the slot by then:
    // B is told nothing, still asks, and its mic and camera stay shut. The
    // same when A is gone before its turn. B's own answer reaches B, which
    // has no id (an invitation may name none).
    #[test]
    fn a_consent_answer_goes_to_the_call_it_was_given_in_only() {
        use super::super::{CALL_SLOT_TESTS, call_slot, consent_answer_op};
        use std::time::Duration;
        use teams_cli::calling::outgoing::test_call;
        use teams_cli::calling::recording_consent::Consent;
        use teams_cli::test_support::{MockServer, Reply};
        let _serial = CALL_SLOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let server = MockServer::start();
        server.sign_in();
        let (link_a, link_b) = (
            test_call::l("publishState"),
            test_call::l("answeredPublishState"),
        );
        // A's reply waits until A has ended and B is in the slot.
        let (reply, held) = std::sync::mpsc::channel::<()>();
        let held = std::sync::Mutex::new(held);
        server.on("POST", &link_a, move |_| {
            let _ = held.lock().unwrap().recv_timeout(Duration::from_secs(20));
            Reply::json(200, serde_json::json!({}))
        });
        server.json("POST", &link_b, 200, serde_json::json!({}));
        let mut a = test_call::call();
        assert!(a.apply_recording_consent(&recording_asks()));
        let b = ActiveCall::invited_for_tests(
            serde_json::json!({ "links": { "publishState": link_b } }),
            Some(serde_json::json!({ "recordingConsentDetails": {
                "explicitRecordingConsentEnabled": true,
                "consentActivelyRequired": false,
            } })),
        );
        assert_eq!(b.call_id(), None);
        let (call_a, call_b) = (a.queue().clone(), b.queue().clone());
        // B as it stands: what was published over its link, its consent,
        // whether that still shuts its mic and camera, its mic.
        let state_of_b = |slot: &CallSlot| {
            let b = slot.active.as_ref().expect("B is in the slot");
            (
                server.requests_to(&link_b).len(),
                b.recording_consent().1,
                consent_blocks(slot),
                b.mic_muted_for_tests(),
            )
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (while_out, b_then, by_its_turn, b_after, own, b_own) = rt.block_on(async {
            call_slot().lock().await.outgoing = Some(a);
            let swap = async {
                while server.requests_to(&link_a).is_empty() {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                let mut slot = call_slot().lock().await;
                slot.outgoing = None;
                slot.active = Some(b);
                super::super::consent_update(&mut slot, &recording_asks());
                drop(slot);
                let _ = reply.send(());
            };
            let (while_out, swapped) = tokio::join!(
                consent_answer_op(&call_a, true),
                tokio::time::timeout(Duration::from_secs(20), swap)
            );
            swapped.expect("A's answer never went out");
            let b_then = state_of_b(&*call_slot().lock().await);
            let by_its_turn = consent_answer_op(&call_a, true).await;
            let b_after = state_of_b(&*call_slot().lock().await);
            let own = consent_answer_op(&call_b, true).await;
            let mut slot = call_slot().lock().await;
            let b_own = state_of_b(&slot);
            slot.active = None;
            (while_out, b_then, by_its_turn, b_after, own, b_own)
        });
        let shut = (0, Consent::None, true, true);
        assert_eq!(b_then, shut, "A's Yes was given to B");
        assert!(while_out.is_none(), "an answer whose call ended did more");
        assert_eq!(b_after, shut, "the answer of a call that's gone went to B");
        assert!(by_its_turn.is_none());
        assert_eq!(server.requests_to(&link_a).len(), 1);
        // B's own answer: over its link, and it opens.
        assert_eq!(own.unwrap().unwrap().1, Consent::Agreed);
        assert_eq!(b_own, (1, Consent::Agreed, false, true));
    }

    // TASK-1200: which call an answer is for is settled as the person
    // answers: the one shown, if the question was put in it. A question
    // still open from another call answers for no call (Codex on #1139).
    #[test]
    fn a_consent_answer_is_for_the_call_the_question_was_put_in() {
        use super::super::{CallIds, WindowCall, consent_answer_call, consent_update, slot_call};
        let _server = teams_cli::test_support::MockServer::start();
        let placed = teams_cli::calling::outgoing::test_call::call();
        let (a, b) = (placed.queue().clone(), invited(false).queue().clone());
        let window = |call: Option<&OpQueue>, generation| WindowCall {
            call: call.cloned(),
            generation,
        };
        let put_in_a = || Some(window(Some(&a), 7));
        let goes_to = consent_answer_call;
        assert_eq!(goes_to(put_in_a(), window(Some(&a), 7)), Some(a.clone()));
        assert_eq!(goes_to(put_in_a(), window(Some(&b), 7)), None);
        assert_eq!(goes_to(put_in_a(), window(Some(&a), 8)), None);
        assert_eq!(goes_to(put_in_a(), window(None, 7)), None);
        // Put before the window knew its call: by the generation.
        let early = || Some(window(None, 7));
        assert_eq!(goes_to(early(), window(Some(&a), 7)), Some(a.clone()));
        assert_eq!(goes_to(early(), window(Some(&b), 8)), None);
        assert_eq!(goes_to(None, window(Some(&a), 7)), None);
        // The window knows an answered call without an id too. With both
        // kinds in the slot, the question and its answer are for the one
        // whose consent is taken: the placed one.
        let mut slot = CallSlot {
            active: Some(invited(false)),
            ..Default::default()
        };
        let answered = slot.active.as_ref().unwrap();
        assert_eq!(answered.call_id(), None);
        assert_eq!(CallIds::of(&slot).call.as_ref(), Some(answered.queue()));
        slot.outgoing = Some(placed);
        assert!(consent_update(&mut slot, &recording_asks()).is_some());
        assert!(slot.outgoing.as_ref().unwrap().recording_consent_required());
        assert!(!slot.active.as_ref().unwrap().recording_consent_required());
        assert_eq!(slot_call(&slot), Some(&a));
        assert_eq!(CallIds::of(&slot).call, Some(a));
        // The window's side: the question notes its call before it's shown;
        // the answer's call is settled before anything is awaited, is the
        // only one it's sent to, and what was asked for follows only while
        // that call is shown.
        let calling = include_str!("backend_calling.rs");
        let body = |from: &str| {
            let f = &calling[calling.find(from).unwrap()..];
            &f[..f.find("\n    }\n").unwrap()]
        };
        let ask = body("    pub(super) fn ask_recording_consent(");
        assert!(
            ask.find("let question = WindowCall::shown(self.rust());")
                .unwrap()
                < ask.find("self.recording_consent_asked(").unwrap()
        );
        let answer = body("    pub fn recording_consent(");
        let steps = [
            "consent_question.take()",
            "consent_answer_call(question, WindowCall::shown(self.rust()))",
            "runtime().spawn(",
            "let Some(result) = consent_answer_op(&asked, agree).await else {",
            "this.rust().call_ids.call.as_ref() == Some(&asked)",
            "if !shown(&this) {",
            "show_recording_consent(state)",
            "match action.as_str() {",
        ];
        let at: Vec<_> = steps
            .iter()
            .map(|s| answer.find(s).unwrap_or_else(|| panic!("no {s}")))
            .collect();
        assert!(at.is_sorted(), "{at:?}");
        assert_eq!(answer.matches("_op(").count(), 1, "sent a second way");
    }

    // TASK-1200: a camera click asks the consent only of the call it was
    // made in. Another call shown by the time it has the lock is neither
    // turned nor asked, and the question waits on that call still being
    // shown (Codex on #1139).
    #[test]
    fn a_camera_click_asks_only_the_call_it_was_for() {
        use super::super::{CameraClick, camera_click, camera_switch::Start};
        let _server = teams_cli::test_support::MockServer::start();
        let mut slot = CallSlot::default();
        assert_eq!(
            camera_click(&mut slot, true, None, Start::default()),
            CameraClick::NoCall
        );
        let mut placed = teams_cli::calling::outgoing::test_call::call();
        let id = placed.call_id().to_string();
        placed.apply_recording_consent(&recording_asks());
        assert!(placed.recording_consent_required());
        slot.outgoing = Some(placed);
        assert_eq!(
            camera_click(&mut slot, true, Some(&id), Start::default()),
            CameraClick::Ask
        );
        assert_eq!(
            camera_click(&mut slot, true, Some("another-call"), Start::default()),
            CameraClick::CallChanged,
            "another call's consent asked for this click"
        );
        // Turning it off is never held back.
        assert_eq!(
            camera_click(&mut slot, false, Some(&id), Start::default()),
            CameraClick::Turn
        );
        // An answered call whose consent isn't asked: turned.
        let mut slot = CallSlot {
            active: Some(invited(false)),
            ..Default::default()
        };
        assert_eq!(
            camera_click(&mut slot, true, None, Start::default()),
            CameraClick::Turn
        );
        // The questions put once the lock is let go: only while the call
        // they were asked for is still shown.
        let calling = include_str!("backend_calling.rs");
        let camera = &calling[calling.find("    pub fn toggle_camera(").unwrap()..];
        let camera = &camera[..camera.find("\n    }\n").unwrap()];
        let ask = &camera[camera.find("CameraClick::Ask => {").unwrap()..];
        let ask = &ask[..ask.find("return;").unwrap()];
        assert!(
            ask.find("if call_generation() == generation {").unwrap()
                < ask.find("ask_recording_consent(\"camera\")").unwrap(),
            "the camera's question goes to whatever call is shown"
        );
        let mute = &calling[calling.find("    fn mute_to(").unwrap()..];
        let mute = &mute[..mute.find("\n    }\n").unwrap()];
        let held = &mute[mute
            .find("unmute held back: recording consent asked")
            .unwrap()..];
        assert!(
            held.find("if call_generation() == generation {").unwrap()
                < held.find("ask_recording_consent(\"mic\")").unwrap(),
            "the mic's question goes to whatever call is shown"
        );
    }

    // TASK-1200: an unmute opens the mic of the call it was clicked in, as a
    // camera click turns only its own: another call in the slot by its turn
    // keeps its mic. A click while the call was still being placed or
    // answered is that call's.
    #[test]
    fn an_unmute_opens_only_the_call_it_was_clicked_in() {
        use super::super::{CallIds, WindowCall, slot_call};
        let _server = teams_cli::test_support::MockServer::start();
        let click_in = |slot: &CallSlot| WindowCall {
            call: CallIds::of(slot).call,
            generation: 7,
        };
        let mut slot = CallSlot::default();
        let starting = click_in(&slot);
        slot.outgoing = Some(teams_cli::calling::outgoing::test_call::call());
        let placed = click_in(&slot);
        assert!(placed.is(slot_call(&slot), 7));
        assert!(starting.is(slot_call(&slot), 7), "a click as it connected");
        // The placed call ended, the answered one is shown.
        slot.outgoing = None;
        slot.active = Some(invited(false));
        assert!(
            !placed.is(slot_call(&slot), 7),
            "another call's mic is opened"
        );
        assert!(
            !starting.is(slot_call(&slot), 8),
            "another call's mic is opened"
        );
        // An answered call without an id, the same.
        let answered = click_in(&slot);
        assert!(answered.is(slot_call(&slot), 7));
        slot.active = Some(invited(false));
        assert!(
            !answered.is(slot_call(&slot), 7),
            "another call's mic is opened"
        );
        assert!(!answered.is(None, 7));
        // Noted as it's clicked; checked under the slot's lock, before
        // anything is asked or opened. A mute isn't held back.
        let calling = include_str!("backend_calling.rs");
        let mute = &calling[calling.find("    fn mute_to(").unwrap()..];
        let mute = &mute[..mute.find("\n    }\n").unwrap()];
        let steps = [
            "let clicked = WindowCall::shown(self.rust());",
            "runtime().spawn(",
            "let slot = call_slot().lock().await;",
            "if !muted && !clicked.is(slot_call(&slot), call_generation()) {",
            "if !muted && consent_blocks(&slot) {",
            "let route = mute_route(",
            "window_shows_muted(muted);",
        ];
        let at: Vec<_> = steps
            .iter()
            .map(|s| mute.find(s).unwrap_or_else(|| panic!("no {s}")))
            .collect();
        assert!(at.is_sorted(), "{at:?}");
        let gone = &mute[at[3]..at[4]];
        assert!(gone.contains("return;") && !gone.contains("set_muted"));
    }

    // TASK-1200: the camera and sharing ask the call's own consent under the
    // slot's lock before they start: a turn on in the window's one hop, a
    // start that waited for the lock while the meeting began asking, or a
    // re-offer answered after it, starts nothing and asks.
    #[test]
    fn camera_and_share_starts_check_the_calls_own_consent_under_the_lock() {
        // The call's own state, placed or answered, read under the lock.
        let mut slot = CallSlot {
            active: Some(invited(false)),
            ..Default::default()
        };
        super::super::consent_update(&mut slot, &recording_asks());
        assert!(consent_blocks(&slot));
        let calling = include_str!("backend_calling.rs");
        let camera = &calling[calling.find("    pub fn toggle_camera(").unwrap()..];
        let camera = &camera[..camera.find("\n    }\n").unwrap()];
        let check = camera
            .find("match camera_click(slot, on, expected.as_deref(), start) {")
            .expect("toggle_camera doesn't check the call's consent under the lock");
        assert!(
            camera
                .find("let mut guard = call_slot().lock().await;")
                .unwrap()
                < check
        );
        assert!(check < camera.find("set_camera(on, device)").unwrap());
        assert!(camera[check..].contains("ask_recording_consent(\"camera\")"));
        let reoffer = &calling[calling.find("pub(crate) async fn reoffer_reply(").unwrap()..];
        let blocked = reoffer.find("let blocked = consent_blocks(slot);").unwrap();
        assert!(
            blocked
                < reoffer
                    .find("Ok(ReofferStep::StartCamera) if blocked =>")
                    .unwrap()
        );
        assert!(
            reoffer
                .find("Ok(ReofferStep::StartCamera) if blocked =>")
                .unwrap()
                < reoffer.find("Ok(ReofferStep::StartCamera) =>").unwrap()
        );
        assert!(
            reoffer
                .find("Ok(ReofferStep::StartShare(_)) if blocked =>")
                .unwrap()
                < reoffer
                    .find("Ok(ReofferStep::StartShare((capture, frames))) =>")
                    .unwrap()
        );
        let backend = include_str!("backend.rs");
        let share = &backend[backend.find("async fn offer_capture(").unwrap()..];
        assert!(
            share.find("if consent_blocks(slot) {").unwrap()
                < share.find("call.start_share(capture, frames)?;").unwrap()
        );
        let undo = &backend[backend.find("async fn undo_unconsented(").unwrap()..];
        assert!(
            undo[..undo.find("\n}\n").unwrap()]
                .contains("stop_unconsented(slot, queue, camera, share)")
        );
    }

    // TASK-1200: a camera or share that started while its meeting was being
    // told is shown as running only if it still does. The consent's change
    // stops it; agreed to before the meeting's answer came, nothing asks any
    // more, and the window would show what doesn't run (Codex on #1139).
    #[test]
    fn a_start_stopped_while_the_meeting_is_told_isnt_shown_running() {
        use super::super::{Started, stop_unconsented};
        let _server = teams_cli::test_support::MockServer::start();
        let mut slot = CallSlot::default();
        // (The test's call has no media: nothing of ours runs in it.)
        let call = teams_cli::calling::outgoing::test_call::call();
        let queue = call.queue().clone();
        slot.outgoing = Some(call);
        assert_eq!(
            stop_unconsented(&mut slot, &queue, false, false),
            Started::Runs
        );
        for (camera, share) in [(true, false), (false, true)] {
            assert_eq!(
                stop_unconsented(&mut slot, &queue, camera, share),
                Started::Stopped,
                "camera {camera}, share {share}: shown though it doesn't run"
            );
        }
        let placed = slot.outgoing.as_mut().unwrap();
        placed.apply_recording_consent(&recording_asks());
        for (camera, share) in [(true, false), (false, true)] {
            assert_eq!(
                stop_unconsented(&mut slot, &queue, camera, share),
                Started::Asks,
                "camera {camera}, share {share}"
            );
        }
        // Its call is gone: what comes after is for the call shown then.
        slot.outgoing = None;
        assert_eq!(
            stop_unconsented(&mut slot, &queue, true, false),
            Started::Runs
        );
    }

    /// Merge Calls: the server ends the held call's old leg (sent by its
    /// other side) after the merge took it; that's not the merged call's
    /// end, for a while.
    #[test]
    fn a_merged_calls_old_leg_end_is_its_own_for_a_while() {
        let end = |sender: &str| {
            serde_json::json!({
                "callAgentPath": "conversation/conversationEnd",
                "body": {"code": 0, "callControllerTransactionEnd": {"sender": {"id": sender}}}
            })
            .to_string()
        };
        let mut slot = CallSlot::default();
        assert!(!merged_leg_ended(&mut slot, &end("8:orgid:aaa"), None));
        slot.merged_away = Some(MergedAway {
            owner: Owner {
                call_id: Some("held-call".into()),
                answered_peer: Some("8:orgid:AAA".into()),
                ..Default::default()
            },
            me: Some("8:orgid:me".into()),
            at: std::time::Instant::now(),
        });
        assert!(merged_leg_ended(&mut slot, &end("8:orgid:aaa"), None));
        assert!(
            !merged_leg_ended(&mut slot, &end("8:orgid:bbb"), None),
            "the merged call's own end (its other side hung up)"
        );
        // Live: its conversation's end, then its call/end, with no sender.
        let conversation_end = serde_json::json!({
            "callAgentPath": "conversation/conversationEnd/",
            "body": {"code": 0, "subCode": 5010, "sender": null,
                "phrase": "This conversation has ended as only one participant was remaining in the conversation"}
        })
        .to_string();
        let call_end = serde_json::json!({
            "callAgentPath": "call/end/",
            "body": {"callEnd": {"code": 0, "subCode": 5003, "sender": null}, "debugContent": null}
        })
        .to_string();
        assert!(merged_leg_ended(&mut slot, &conversation_end, None));
        assert!(merged_leg_ended(&mut slot, &call_end, None));
        assert!(
            merged_leg_ended(&mut slot, &end("8:orgid:ME"), None),
            "our leaving it"
        );
        assert!(
            !merged_leg_ended(&mut slot, &call_end, Some("tag-of-another")),
            "a tagged end is its tag's"
        );
        let roster = serde_json::json!({"participants": {"8:orgid:aaa": {}}}).to_string();
        assert!(!merged_leg_ended(&mut slot, &roster, None), "only its end");
        if let Some(m) = slot.merged_away.as_mut()
            && let Some(at) = std::time::Instant::now().checked_sub(MERGED_LEG_ENDS * 2)
        {
            m.at = at;
        }
        assert!(!merged_leg_ended(&mut slot, &end("8:orgid:aaa"), None));
        assert!(slot.merged_away.is_none(), "forgotten once past");
    }

    /// Merge Calls waits for the service's add of the held person, as
    /// Teams (it leaves the held call only then): their success or failure
    /// on the call shown answers it; anyone else's add doesn't.
    #[test]
    fn a_merge_is_answered_by_the_held_persons_add() {
        let pending = || PendingMerge {
            person: "8:orgid:AAA".into(),
            me: None,
            shown: Default::default(),
            call_id: None,
            into: None,
            at: std::time::Instant::now(),
        };
        let ok = |id: &str| {
            serde_json::json!({
                "callAgentPath": "conversation/addParticipantSuccess/",
                "body": {"participants": [id]}
            })
        };
        let mut slot = CallSlot::default();
        assert_eq!(
            merge_outcome(&mut slot, &ok("8:orgid:aaa")),
            None,
            "no merge asked"
        );
        slot.merging = Some(pending());
        assert_eq!(merge_outcome(&mut slot, &ok("8:orgid:bbb")), None);
        assert!(slot.merging.is_some(), "someone else's add");
        assert_eq!(merge_outcome(&mut slot, &ok("8:orgid:aaa")), Some(true));
        assert!(slot.merging.is_none());
        // Live (2026-12-10): leaving the held call first.
        slot.merging = Some(pending());
        let failed = serde_json::json!({
            "callAgentPath": "conversation/addParticipantFailure/",
            "body": {"participantInfos": [{
                "participant": {"id": "8:orgid:aaa"},
                "transactionEnd": {"code": 404, "subCode": 10202, "phrase": "Replacement call was not found."}
            }]}
        });
        assert_eq!(merge_outcome(&mut slot, &failed), Some(false));
        assert!(slot.merging.is_none());
    }

    /// A merge's request goes only to the call shown when it was asked:
    /// not once that call ended and another came back in its place, nor
    /// for a merge since abandoned (Codex on #382).
    #[test]
    fn a_merge_goes_only_to_the_call_it_was_asked_for() {
        let mut slot = CallSlot::default();
        let token = begin_merge(&mut slot, "8:orgid:aaa".into(), None, "B, A".into(), None);
        assert!(merge_still_for_shown(&slot, token));
        // (the call shown changed while the chat was made)
        if let Some(m) = slot.merging.as_mut() {
            m.into = Some("call-b".into());
        }
        assert!(!merge_still_for_shown(&slot, token));
        merge_abandoned(&mut slot, token);
        assert!(slot.merging.is_none());
        assert!(!merge_still_for_shown(&slot, token));
        // A later merge isn't the earlier one's.
        std::thread::sleep(std::time::Duration::from_millis(2));
        let later = begin_merge(&mut slot, "8:orgid:aaa".into(), None, "B, A".into(), None);
        assert!(merge_still_for_shown(&slot, later));
        assert!(!merge_still_for_shown(&slot, token));
    }

    // End meeting with a 1:1 call held behind the meeting: that call is the
    // slot's again before the service is asked, so also when it refuses, and
    // the meeting's late events aren't its own.
    #[tokio::test]
    async fn the_call_held_behind_a_meeting_is_back_once_the_meeting_is_ended() {
        use teams_cli::calling::outgoing::test_call;
        use teams_cli::test_support::MockServer;
        let server = MockServer::start();
        for (nth, status) in [(1, 200), (2, 403)] {
            server.json("DELETE", test_call::CONV, status, serde_json::json!({}));
            let asked = || server.requests_to(test_call::CONV).len();
            let one_to_one =
                ActiveCall::invited_for_tests(serde_json::json!({ "links": {} }), None)
                    .tagged_for_tests(Some("bbbbbbbbbbbb"));
            let queue = one_to_one.queue().clone();
            let mut slot = CallSlot {
                outgoing: Some(test_call::call()),
                replaced_peer: Some("8:orgid:abc".into()),
                ..Default::default()
            };
            slot.roster_legs
                .insert("8:orgid:abc".into(), serde_json::json!({}));
            push_held(&mut slot, Held::for_tests(Some(one_to_one), None));
            // (`restore`'s own part in the slot: the window's needs Qt.)
            let (ended, _) = take_shown(&mut slot, |slot| {
                assert!(slot.outgoing.is_none(), "the meeting is still shown");
                restore_in_slot(slot)
            });
            let ended = ended.expect("the meeting shown is the one to end");
            let back = slot.active.as_ref().expect("the held call is lost");
            assert!(back.queue().same(&queue), "another call came back");
            assert_eq!(asked(), nth - 1, "the service was asked first");
            assert!(slot.is_left_call_event(Some(ended.call_tag())));
            assert!(!slot.is_left_call_event(back.call_tag()));
            assert!(slot.replaced_peer.is_none() && slot.roster_legs.is_empty());

            let answer = ended.end_for_everyone().await;
            assert_eq!(answer.is_ok(), status == 200, "HTTP {status}");
            assert_eq!(asked(), nth);
        }
        // Nothing held: the meeting just goes. No call: nothing is done.
        let mut slot = CallSlot {
            outgoing: Some(test_call::call()),
            ..Default::default()
        };
        assert!(take_shown(&mut slot, |_| false).0.is_some());
        assert!(slot.outgoing.is_none() && slot.left_tags.is_empty());
        let (placed, answered) = take_shown(&mut slot, |_| panic!("no call went"));
        assert!(placed.is_none() && answered.is_none());
    }

    // The step End meeting takes back to the held call is Leave's; the
    // meeting's media has stopped by then, and the service is asked last.
    #[test]
    fn end_meeting_goes_back_to_the_held_call_as_leave_does() {
        let calling = include_str!("backend_calling.rs");
        let waiting = include_str!("call_waiting.rs");
        let body = |source: &'static str, from: &str, to: &str| {
            let at = source.find(from).unwrap_or_else(|| panic!("{from}"));
            &source[at..at + source[at..].find(to).unwrap()]
        };
        let in_order = |body: &str, steps: &[&str]| {
            let mut from = 0;
            for step in steps {
                let at = body[from..].find(step);
                from += at.unwrap_or_else(|| panic!("missing, or too early: {step}"));
            }
        };
        let end = body(calling, "    pub fn end_meeting(mut self", "\n    }\n");
        in_order(
            end,
            &[
                "end_call_ui();",
                "pressed.take_ended(&mut slot, |slot| call_waiting::restore(&qt, slot));",
                "drop(slot);",
                "call.end_for_everyone().await",
            ],
        );
        let leave = body(calling, "    pub fn hang_up(mut self", "\n    }\n");
        in_order(
            leave,
            &[
                "end_call_ui();",
                "pressed.take_left(&mut slot, |slot| call_waiting::restore(&qt, slot));",
                "drop(slot);",
                "call.hang_up().await",
            ],
        );
        let step = body(waiting, "fn take_shown(", "\n}\n");
        in_order(
            step,
            &[
                "slot.outgoing.take();",
                "call.supersede_media();",
                "call.stop_media();",
                "restore(slot);",
            ],
        );
    }

    /// The replacement of a held call never leaves that call behind: its
    /// events stay its own (it comes back with Resume). (In the app
    /// `held_event` drops such a replacement first, as Teams does.)
    #[test]
    fn a_held_call_is_never_left_behind_for_its_replacement() {
        let event = serde_json::json!({
            "callAgentPath": "call/replacement/",
            "body": {
                "callInvitation": { "links": { "acceptance": "https://x" } },
                "debugContent": { "callId": "n1" },
            },
        });
        let call = teams_cli::calling::incoming::replacement_invitation(&event.to_string())
            .expect("a replacement's invitation");
        let a = ActiveCall::invited_for_tests(serde_json::json!({ "links": {} }), None);
        let a = a.tagged_for_tests(Some("aaaaaaaaaaaa"));
        let mut slot = CallSlot::default();
        push_held(&mut slot, Held::for_tests(Some(a), None));
        let tag = Some("aaaaaaaaaaaa");
        let does = super::super::call_replacement::replacement(&mut slot, &call, tag, false);
        assert!(matches!(
            does,
            super::super::call_replacement::Replacement::Rings
        ));
        assert!(
            !slot.is_left_call_event(tag),
            "the held call's events are lost when it's back"
        );
    }

    /// A joined meeting's call about to be stored (`settle_joined`), its
    /// mic on: the mute the window then shows, the call's own mute, and
    /// whether what the window shows of it asks for our agreement.
    fn joined_with_the_mic_on(slot: &mut CallSlot, call: &mut OutgoingCall) -> (bool, bool, bool) {
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        let mute = std::sync::Arc::new(AtomicBool::new(false));
        let mut view = JoinedView::of(call);
        let shown = super::super::settle_joined(slot, call, &mute, &mut view);
        let (details, consent) = view.recording_consent;
        (shown, mute.load(SeqCst), details.required(consent))
    }

    /// The recording asks, and this update has our agreement (`agreed`).
    fn asks_with_our_answer(agreed: bool) -> serde_json::Value {
        let state = if agreed {
            "consentToRecording"
        } else {
            "denyConsentToRecording"
        };
        let mut v = recording_asks();
        v["roster"]["participants"][teams_cli::calling::outgoing::test_call::me_mri()] =
            serde_json::json!({ "publishedStates": [{ "stateType": state }] });
        v
    }

    /// Join now joins muted while our agreement is needed, and always with
    /// the mic off or with "Don't use audio".
    #[test]
    fn join_now_joins_muted_while_our_agreement_is_needed() {
        use super::super::joins_muted;
        // (mic on, with the computer's audio, asked for our agreement)
        assert!(!joins_muted(true, true, false));
        assert!(joins_muted(true, true, true), "the mic opens unasked");
        for asks in [true, false] {
            assert!(joins_muted(false, true, asks), "the mic was off");
            assert!(joins_muted(true, false, asks), "Don't use audio");
            assert!(joins_muted(false, false, asks));
        }
    }

    /// Our agreement needed before Join now: the join is stored muted and
    /// the window shows it. Agreed before (the meeting shows our answer), or
    /// not asked, the mic is as chosen.
    #[test]
    fn a_join_is_stored_muted_while_our_agreement_is_needed() {
        use teams_cli::calling::outgoing::test_call;
        let _server = teams_cli::test_support::MockServer::start();
        let mut slot = CallSlot::default();
        let mut asked = test_call::call();
        asked.apply_recording_consent(&asks_with_our_answer(false));
        assert_eq!(
            joined_with_the_mic_on(&mut slot, &mut asked),
            (true, true, true),
            "joined with the mic open, unasked"
        );
        let mut agreed = test_call::call();
        agreed.apply_recording_consent(&asks_with_our_answer(true));
        assert_eq!(
            joined_with_the_mic_on(&mut slot, &mut agreed),
            (false, false, false),
            "agreed before joining, and the mic stays shut"
        );
        let mut not_asked = test_call::call();
        assert_eq!(
            joined_with_the_mic_on(&mut slot, &mut not_asked),
            (false, false, false)
        );
    }

    /// The recording begins to ask while the join is on its way: the call
    /// takes it as it's stored, before the window or the camera go on.
    /// Another call's change stays for that call, and our answer in the
    /// same update counts.
    #[test]
    fn a_join_takes_the_consent_that_came_while_it_was_on_its_way() {
        use teams_cli::calling::outgoing::test_call;
        let _server = teams_cli::test_support::MockServer::start();
        let kept = |slot: &mut CallSlot, tag: &str, v: &serde_json::Value| {
            let none = super::super::consent_event(slot, Some(tag.into()), &v.to_string(), v);
            assert!(none.is_none());
        };
        let mut slot = CallSlot::default();
        let mut call = test_call::call();
        let own = call.call_tag().to_string();
        kept(&mut slot, "another", &recording_asks());
        assert_eq!(
            joined_with_the_mic_on(&mut slot, &mut call),
            (false, false, false),
            "another call's change shut this one's mic"
        );
        kept(&mut slot, &own, &recording_asks());
        let (shown, muted, _) = joined_with_the_mic_on(&mut slot, &mut call);
        assert!(shown && muted, "what came while it joined didn't shut it");
        assert!(call.recording_consent_required());
        let mut call = test_call::call();
        kept(&mut slot, &own, &asks_with_our_answer(true));
        assert_eq!(
            joined_with_the_mic_on(&mut slot, &mut call),
            (false, false, false),
            "our agreement in it didn't count"
        );
    }

    /// The window shows the consent the join has as it's stored, not the
    /// one read before: its camera starts after that, and asks first.
    #[test]
    fn a_join_shows_the_consent_it_has_as_its_stored() {
        use teams_cli::calling::outgoing::test_call;
        let _server = teams_cli::test_support::MockServer::start();
        let mut slot = CallSlot::default();
        let mut call = test_call::call();
        let (tag, v) = (call.call_tag().to_string(), recording_asks());
        super::super::consent_event(&mut slot, Some(tag), &v.to_string(), &v);
        let (_, _, asks) = joined_with_the_mic_on(&mut slot, &mut call);
        assert!(asks, "the window shows the consent from before");
    }

    /// The steps of a join, in this order, in the function `from` starts.
    fn joins_in_order(from: &str, steps: &[&str]) {
        let calling = include_str!("backend_calling.rs");
        let body = &calling[calling.find(from).unwrap()..];
        let body = &body[..body.find("\n    }\n").unwrap()];
        let mut at = 0;
        for step in steps {
            let next = body[at..].find(step);
            at += next.unwrap_or_else(|| panic!("missing, or too early: {step}")) + step.len();
        }
        assert!(!body.contains("settle_start("), "stored without the gate");
    }

    /// Join now on the pre-join's call: its mute is set from the consent it
    /// has, before the join goes out, and settled with it as it's stored.
    #[test]
    fn join_now_asks_the_pre_joins_call_before_its_mic() {
        joins_in_order(
            "    pub(super) fn join_meeting_picked(",
            &[
                "joins_muted(mic_on, with_audio, call.recording_consent_required());",
                "Some(flag) => begin_mute_of(flag, muted),",
                "calling::set_call_muted(muted);",
                ".join_preheated_as_set(with_audio, answers.as_ref())",
                "call_slot().lock().await;",
                "let shown = settle_joined(&mut slot, &mut call, &mute, &mut view);",
                "show_started_mute(&qt, shown);",
                "slot.outgoing = Some(call);",
                "this.as_mut().show_joined(view, in_lobby);",
                "this.as_mut().unmute_as_shown(id, true);",
            ],
        );
    }

    /// A join without a preheat (a move between meetings too): settled the
    /// same way, also when it waits in the main meeting's lobby.
    #[test]
    fn a_fresh_join_is_settled_with_its_consent() {
        joins_in_order(
            "    pub(super) fn start_meeting_join(",
            &[
                "outgoing::join_meeting_with(&link, &call_tag, how, cancel_rx),",
                "call_slot().lock().await;",
                "// (Its start is over; the window shows the room.)",
                "settle_joined(&mut slot, &mut call, &mute, &mut view);",
                "slot.lobby_return.replace((call,",
                "let shown = settle_joined(&mut slot, &mut call, &mute, &mut view);",
                "show_started_mute(&qt, shown);",
                "slot.outgoing = Some(call);",
                "this.as_mut().show_joined(view, in_lobby);",
            ],
        );
    }

    /// Up to three held calls (Teams desktop): the newest on top, then
    /// the others newest first; a waiting call rings only while fewer are
    /// held.
    #[test]
    fn held_calls_stack_newest_first_up_to_three() {
        let held = |name: &str| Held {
            active: None,
            outgoing: None,
            ui: Ui {
                peer: QString::from(name),
                ..Default::default()
            },
            second: None,
            superseded_untagged: false,
            since_ms: 0,
        };
        let names = |slot: &CallSlot| {
            held_calls(slot)
                .map(|h| h.ui.peer.to_string())
                .collect::<Vec<_>>()
        };
        let mut slot = CallSlot::default();
        assert_eq!(held_count(&slot), 0);
        for n in ["A", "B", "C"] {
            push_held(&mut slot, held(n));
        }
        assert_eq!(held_count(&slot), MAX_HELD);
        assert_eq!(names(&slot), ["C", "B", "A"]);
        // The shown call ended: the newest comes back (restore), the next
        // newest goes on top.
        let back = slot.waiting_held.take();
        slot.waiting_held = slot.held_more.pop();
        assert_eq!(back.map(|h| h.ui.peer.to_string()).as_deref(), Some("C"));
        assert_eq!(names(&slot), ["B", "A"]);
    }
}
