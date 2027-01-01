// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Call waiting's decisions (call_waiting.rs), apart from the CallBackend
//! QObject's invokables, the live calls and the Qt-thread glue that run
//! them, so they're measured and unit-tested: when a second call can
//! wait, what keeps the window from turning to it, whose a signaling
//! event is, which ends are the second call's, and what the held call's
//! window shows when it comes back.

use super::*;

/// How long after going back to the held call the second call's untagged
/// ends (its conversation's, with no call id) may still come.
pub(super) const SECOND_CALL_ENDS: std::time::Duration = std::time::Duration::from_secs(30);

/// Whether a second call can wait: we're in a call or meeting (not placing
/// one or consulting), or another call still rings (TASK-1138: Teams 26334
/// rings both, each with its toast; not a Teams Rooms device, `room`, whose
/// one invitation goes to its auto-join check), nothing else waits, and
/// fewer than [`MAX_HELD`] calls are on hold (Teams desktop: up to three).
pub(super) fn can_wait(slot: &CallSlot, room: bool) -> bool {
    let rings = slot.ringing.is_some();
    (slot.active.is_some() || slot.outgoing.is_some() || rings)
        && !(rings && room)
        && cancel_placing().is_none()
        && slot.waiting.is_none()
        && held_count(slot) < MAX_HELD
        && switch_blocked(slot).is_none()
}

/// What keeps the window from turning to a waiting call (checked when it
/// rings and again, under the call lock, when it's accepted):
/// - a consult, placed or on (its media isn't held with the call);
/// - a breakout room (its main meeting, held, is left with the room);
/// - the way back from one, in the main meeting's lobby (its admission
///   takes the window over).
pub(super) fn switch_blocked(slot: &CallSlot) -> Option<&'static str> {
    if slot.consult.is_some()
        || slot.cancel_consult.is_some()
        || slot.consult_state != teams_cli::calling::consult::Consult::Idle
    {
        Some("a consult call")
    } else if slot.outgoing.as_ref().is_some_and(|c| c.in_lobby()) {
        Some("a meeting's lobby")
    } else if slot.held_main.is_some() {
        Some("a breakout room")
    } else if slot.lobby_return.is_some() {
        Some("back to a meeting's lobby")
    } else {
        None
    }
}

/// What keeps the window from switching to another call now (a waiting
/// call accepted, a held call resumed): what blocks any switch, a merge
/// still out, or the call shown being transferred (`transferring`): their
/// outcomes are the call shown's, which must stay shown until they come;
/// or our answer to a call still out (it would come on beside the other,
/// with no window). A waiting call rings on.
pub(super) fn accept_blocked(slot: &CallSlot, transferring: bool) -> Option<&'static str> {
    switch_blocked(slot)
        .or_else(|| slot.answering.is_some().then_some("a call being answered"))
        .or_else(|| merge_pending(slot).then_some("a merge"))
        .or_else(|| transferring.then_some("a transfer"))
}

/// Accepting: a 1:1 first call's hold (the service's) goes out before the
/// switch, when it can happen (nothing blocks it, the call accepted is
/// waiting, and there's a first call). A meeting is held locally.
pub(super) fn holds_first(blocked: bool, accepted: bool, first: bool, meeting: bool) -> bool {
    !blocked && accepted && first && !meeting
}

/// The first call changed while its hold was out (another took its place).
pub(super) fn first_changed(now: &Option<String>, held: &Option<String>) -> bool {
    now.is_some() && now != held
}

/// A switch that didn't happen takes the first call's hold back, if it
/// went out, unless a consult started meanwhile needs the call held.
pub(super) fn undoes_hold(held: bool, consult: &teams_cli::calling::consult::Consult) -> bool {
    held && matches!(consult, teams_cli::calling::consult::Consult::Idle)
}

/// The toast's text for the waiting call: who, whether it's a video
/// call, and Teams' header and lines (`toast`).
pub(super) fn toast_json(name: &str, id: &str, video: bool, toast: &str) -> String {
    let toast = serde_json::from_str::<serde_json::Value>(toast).unwrap_or_default();
    serde_json::json!({ "name": name, "id": id, "video": video, "toast": toast }).to_string()
}

/// The call `key` still ringing here, as the ringing or the waiting one.
pub(super) fn rung_mut(slot: &mut CallSlot, key: InviteKey) -> Option<&mut IncomingCall> {
    [slot.ringing.as_mut(), slot.waiting.as_mut()]
        .into_iter()
        .flatten()
        .find(|c| c.invite_key() == key)
}

/// The call ringing first is gone unanswered (declined, rung out, given up,
/// taken elsewhere, or its answer failed) and no call is on: the one that
/// rang beside it, if any, is the ringing one from here (its keys, a
/// headset's button, a third call beside it). Whether it is.
pub(super) fn ring_the_waiting(slot: &mut CallSlot, placing: bool) -> bool {
    if slot.ringing.is_some()
        || slot.active.is_some()
        || slot.outgoing.is_some()
        || slot.answering.is_some()
        || held_count(slot) > 0
        || placing
        || switch_blocked(slot).is_some()
    {
        return false;
    }
    let Some(call) = slot.waiting.take() else {
        return false;
    };
    let id = call.call_id();
    // Noted as not ours while the other rang: it's ours now.
    slot.unanswered_while_busy
        .retain(|u| Some(u) != id.as_ref());
    slot.ringing = Some(call);
    true
}

/// `call`, which waited, is being answered: the ringing one from here. A
/// call it rang beside, still ringing, waits in its place, over the call
/// (Teams 26334 keeps its toast up for its full ring). Whether one does.
pub(super) fn answer_the_waiting(slot: &mut CallSlot, call: IncomingCall) -> bool {
    // Noted as not ours while it rang: it's ours now.
    let id = call.call_id();
    slot.unanswered_while_busy
        .retain(|u| Some(u) != id.as_ref());
    let Some(other) = slot.ringing.replace(call) else {
        return false;
    };
    slot.note_unanswered(other.call_id());
    slot.waiting = Some(other);
    true
}

/// The call declined in the window (`key`; none: no call rang), gone from
/// here: the ringing one, or the waiting one (then true: its toast's), when
/// the call it rang beside was accepted just before.
pub(super) fn take_declined(
    slot: &mut CallSlot,
    key: Option<InviteKey>,
) -> Option<(IncomingCall, bool)> {
    let its = |c: &IncomingCall| key == Some(c.invite_key());
    if let Some(call) = slot.take_rung(its) {
        return Some((call, false));
    }
    let call = slot.waiting.take_if(|c| its(c))?;
    slot.leave_rung(&call);
    Some((call, true))
}

/// Leave, for a call placed or answered that wasn't on yet: its `cancel`
/// sent, if it was still kept, and a call being answered taken out of the
/// slot (not another, being answered since: `placing`). Its own task ends
/// that call, should it still come on ([`super::clear_cancel_placing`],
/// [`still_answering`]), and what still comes of an answered one is its own.
/// Nothing else is hung up then: a held call may be back in the window. False
/// when neither was there: the call may be on by now, and is hung up like
/// any other.
pub(crate) fn left_before_it_was_on(
    slot: &mut CallSlot,
    cancel: Option<tokio::sync::oneshot::Sender<()>>,
    placing: bool,
) -> bool {
    // (Unheard, when it's just finishing: it looks once more.)
    let told = cancel.is_some();
    if let Some(cancel) = cancel {
        let _ = cancel.send(());
    }
    let answering = !placing && slot.answering.is_some();
    if answering {
        slot.withdraw_answer();
    }
    told || answering
}

/// Whether our answer to the call `key` is still wanted: looked at under the
/// lock its call is stored under. Left or lost to another device meanwhile,
/// it's out of the slot.
pub(crate) fn still_answering(slot: &CallSlot, key: InviteKey) -> bool {
    slot.answering_invite.as_ref().is_some_and(|a| a.key == key)
}

/// Our answer to a call failed or was withdrawn, and is no longer in the
/// slot: whether another call has the window by now, so this end leaves it
/// alone. After Leave the call that rang beside it rings there, is being
/// answered or is on, or a call was placed since (`placing`: its cancel is
/// kept). A call that only waits hasn't got it.
pub(crate) fn window_is_anothers(slot: &CallSlot, placing: bool) -> bool {
    placing
        || slot.ringing.is_some()
        || slot.answering.is_some()
        || slot.active.is_some()
        || slot.outgoing.is_some()
}

/// What becomes of a click on the waiting toast's Accept that was kept
/// while the window's own call connected ([`super::CLICK_KEEPS`]).
#[derive(Debug, PartialEq)]
pub(super) enum KeptClick {
    /// Still connecting: kept.
    Keep,
    /// Accepted as the waiting call.
    Waits,
    /// The window's own call went, this one rings there: accepted there.
    Rings,
    /// Its call is gone, or was accepted or declined meanwhile.
    Gone,
}

/// `clicked`, the call accepted, against what the window shows now: its
/// call's `state`, the call on the waiting toast and the one ringing.
pub(super) fn kept_click(
    state: &str,
    clicked: InviteKey,
    toasted: Option<InviteKey>,
    ringing: Option<InviteKey>,
) -> KeptClick {
    if state == "ringing" && ringing == Some(clicked) {
        KeptClick::Rings
    } else if toasted != Some(clicked) {
        KeptClick::Gone
    } else if state == "connecting" {
        KeptClick::Keep
    } else {
        KeptClick::Waits
    }
}

/// A call that rang until its time was up ([`super::ring_out`]).
#[derive(Debug, PartialEq)]
pub(super) enum RangOut {
    /// The ringing one: the window's.
    Ringing,
    /// The waiting one: its toast's.
    Waiting,
}

/// The call `key`'s ring time is up: it's gone, if it still rang.
pub(super) fn rang_out(slot: &mut CallSlot, key: InviteKey) -> Option<RangOut> {
    let rings = |c: &Option<IncomingCall>| c.as_ref().is_some_and(|c| c.invite_key() == key);
    let (call, out) = if rings(&slot.ringing) {
        (slot.ringing.take()?, RangOut::Ringing)
    } else if rings(&slot.waiting) {
        (slot.waiting.take()?, RangOut::Waiting)
    } else {
        return None;
    };
    slot.leave_rung(&call);
    Some(out)
}

/// A call accepted over another went before its answer began: back to the
/// one held for it (`restore`). Not when a call is on: its end brought that
/// one back already, and one held below it stays there. Whether it did.
pub(crate) fn back_to_first(
    slot: &mut CallSlot,
    restore: impl FnOnce(&mut CallSlot) -> bool,
) -> bool {
    slot.active.is_none() && slot.outgoing.is_none() && restore(slot)
}

/// What an event is to the waiting call ([`super::waiting_event`]).
#[derive(Debug, PartialEq)]
pub(super) enum WaitingEvent {
    /// Its end: it no longer waits.
    Ended,
    /// Its own, and nothing to show: its toast stays.
    Its,
    /// Another call's.
    Other,
}

/// An event with the waiting call's callback tag is its own (attached as
/// it rings, everything it sends carries that tag, and its end no call id:
/// live, 2026-12-22): its end takes it out of the slot; a roster update and
/// a change of the recording's consent are kept for its answer (as those
/// that come while a call is answered: TASK-1200).
pub(super) fn waiting_calls_event(
    slot: &mut CallSlot,
    json: &str,
    tag: Option<&str>,
    now: std::time::Instant,
) -> WaitingEvent {
    let its = |c: &IncomingCall| tag.is_some() && c.callback_tag().as_deref() == tag;
    if !slot.waiting.as_ref().is_some_and(its) {
        return WaitingEvent::Other;
    }
    if !teams_cli::calling::incoming::is_call_end_event(json) {
        slot.keep_early_roster(now, json);
        if is_consent_event(json)
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(json)
        {
            consent_event(slot, tag.map(str::to_string), &v);
        }
        return WaitingEvent::Its;
    }
    if let Some(call) = slot.waiting.take() {
        slot.leave_rung(&call);
    }
    WaitingEvent::Ended
}

/// What a call's end that isn't the one in the window, nor the held
/// one's, is (see [`super::ended`]).
#[derive(Debug, PartialEq)]
pub(super) enum Ended {
    /// The second call's late conversation end, just after going back to
    /// the held call.
    SecondCall,
    /// The waiting call's: its caller gave up, or it was answered on
    /// another device. It no longer waits; its toast goes.
    Waiting,
    /// Neither.
    Other,
}

/// A call ended that isn't the one in the window, nor the held one: the
/// waiting call's takes it out of the slot.
pub(super) fn ended_call(
    slot: &mut CallSlot,
    ended_id: Option<&str>,
    tag: Option<&str>,
    sender: Option<&str>,
) -> Ended {
    let Some(id) = ended_id else {
        let current = slot
            .active
            .as_ref()
            .and_then(|c| c.call_id())
            .or_else(|| slot.outgoing.as_ref().map(|c| c.call_id().to_string()));
        return if second_calls_end(slot.waiting_restored.as_ref(), current, tag, sender) {
            Ended::SecondCall
        } else {
            Ended::Other
        };
    };
    if slot
        .waiting
        .as_ref()
        .is_some_and(|c| c.call_id().as_deref() == Some(id))
    {
        if let Some(call) = slot.waiting.take() {
            slot.leave_rung(&call);
        }
        return Ended::Waiting;
    }
    Ended::Other
}

/// The second call's conversation ends too, untagged and with no call id
/// (live: conversationEnd "all participants left the audio-video
/// modality", its transaction's sender us): just after going back to the
/// held call, while it's still the call (`current`), that's the second
/// call's, unless its sender is the held call's other side (they hung up).
pub(super) fn second_calls_end(
    restored: Option<&Restored>,
    current: Option<String>,
    tag: Option<&str>,
    sender: Option<&str>,
) -> bool {
    tag.is_none()
        && restored.is_some_and(|r| {
            r.at.elapsed() < SECOND_CALL_ENDS
                && r.call.is_some()
                && r.call == current
                && !sender.is_some_and(|s| !r.peer.is_empty() && s.eq_ignore_ascii_case(&r.peer))
        })
}

/// An event's call id (`debugContent.callId`).
pub(super) fn event_call_id(v: &serde_json::Value) -> Option<&str> {
    v.pointer("/body/debugContent/callId")
        .or_else(|| v.pointer("/debugContent/callId"))
        .and_then(|c| c.as_str())
}

/// What tells the held call's events (see [`super::held_owns`]).
#[derive(Default)]
pub(super) struct Owner {
    /// A placed call's or meeting's callback tag.
    pub(super) tag: Option<String>,
    pub(super) call_id: Option<String>,
    /// An answered call's other side (`8:orgid:…`).
    pub(super) answered_peer: Option<String>,
    /// A placed call or meeting (its recording consent).
    pub(super) placed: bool,
}

/// Whether a signaling event is the held call's. The one owner check for
/// everything the held call gets (call waiting):
/// - a callback tag decides alone: the held placed call's or meeting's
///   (never the call shown's, nor anyone else's);
/// - untagged, a call id decides alone: the held call's;
/// - untagged with neither, only for a held answered 1:1 call: its end
///   sent by its other side, or a roster update naming only them;
/// - and a meeting's recording consent with neither, when the call shown
///   (a 1:1 call answered) has none of its own.
pub(super) fn owns(
    o: &Owner,
    v: &serde_json::Value,
    tag: Option<&str>,
    shown_placed: bool,
) -> bool {
    if let Some(t) = tag {
        return o.tag.as_deref() == Some(t);
    }
    if let Some(id) = event_call_id(v) {
        return o.call_id.as_deref() == Some(id);
    }
    let json = v.to_string();
    if let Some(peer) = &o.answered_peer {
        let peer = peer.to_ascii_lowercase();
        if teams_cli::calling::incoming::is_call_end_event(&json) {
            return teams_cli::calling::incoming::end_sender(&json)
                .is_some_and(|s| s.eq_ignore_ascii_case(&peer));
        }
        if let Some(delta) = teams_cli::calling::roster::roster_delta(&json) {
            let oid = peer.rsplit(':').next().unwrap_or_default().to_string();
            let others: Vec<_> = delta.iter().filter(|p| !p.id.starts_with("28:")).collect();
            return !oid.is_empty()
                && !others.is_empty()
                && others
                    .iter()
                    .all(|p| p.id.to_ascii_lowercase().ends_with(&oid));
        }
    }
    o.placed && !shown_placed && is_consent_event(&json)
}

/// A meeting's recording consent, or our answer to it.
pub(super) fn is_consent_event(json: &str) -> bool {
    json.contains("recordingConsentDetails")
        || json.contains("meetingCapability")
        || json.contains("onsentToRecording")
}

/// A held call's content sharing (PowerPoint Live, Whiteboard...): kept
/// for the way back, where it's handled as it would have been.
pub(super) fn is_content_event(json: &str) -> bool {
    json.contains("conversation/addModality") || json.contains("conversation/contentSharing")
}

/// The held call's roster as its window shows it when it comes back
/// (`peer`: its other side, lowercase): a meeting's as it is; a 1:1 call
/// keeps none in the window, but its other side's entry, when its roster
/// named their streams while it was held (Teams' mixer), is asked for
/// again.
pub(super) fn held_roster(
    mut roster: Vec<teams_cli::calling::roster::Participant>,
    peer: &str,
    meeting: bool,
) -> (
    Vec<teams_cli::calling::roster::Participant>,
    Option<teams_cli::calling::roster::Participant>,
) {
    if meeting {
        return (roster, None);
    }
    let oid = peer.rsplit(':').next().unwrap_or_default();
    let one_to_one_peer = roster
        .iter()
        .find(|p| p.streams_known && !oid.is_empty() && p.id.to_ascii_lowercase().ends_with(oid))
        .cloned();
    roster.clear();
    (roster, one_to_one_peer)
}

/// Our raised hand as a roster has it (`me`: our MRI).
pub(super) fn hand_raised(roster: &[teams_cli::calling::roster::Participant], me: &str) -> bool {
    roster
        .iter()
        .any(|p| p.id.eq_ignore_ascii_case(me) && p.hand.is_some())
}

#[cfg(test)]
#[path = "call_waiting_logic_tests.rs"]
mod tests;
