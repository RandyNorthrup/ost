// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call that goes over to another one, another leg or someone else,
//! decided apart from on_call_event's Qt-thread glue and the live calls,
//! so it's measured and unit-tested (TASK-0943.06). on_call_event asks
//! these under the same locks and in the same order as when they stood
//! there, and applies what they say.

use super::*;

/// What a replacement says to the window as it rings.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Ringing {
    /// Its answer starts muted.
    pub start_muted: bool,
    pub peer: String,
    pub peer_id: String,
}

/// Whether the call shown is on a hold of yours: a replacement is neither
/// answered nor rung then, and the call stays as it is, as in Teams (26334:
/// the app finds the call on local hold and leaves the invitation).
pub(super) fn on_your_hold(slot: &mut CallSlot) -> bool {
    let counts = slot.own_hold_counts();
    MediaCall::of(slot).is_some_and(|shown| is_your_hold(counts, shown.is_held()))
}

/// The call's media is held, and not for a merge or a consult of ours
/// (`counts`: [`CallSlot::own_hold_counts`]).
fn is_your_hold(counts: bool, held: bool) -> bool {
    counts && held
}

/// A replacement takes the place of the call shown, whichever that is: an
/// answered one's person and id are noted (its end isn't the new call's),
/// and both kinds leave the slot, for the caller to hang up.
pub(super) fn take_replaced(slot: &mut CallSlot) -> Dropped {
    let old = slot.active.as_ref().map(|c| (c.peer_id(), c.call_id()));
    if let Some((peer, id)) = old {
        note_replaced(slot, peer, id);
    } else if slot.outgoing.is_some() {
        // (A placed call's events are told by its tag; the person of an
        // earlier replacement may be the new call's.)
        slot.replaced_peer = None;
    }
    // The new call is answered (untagged): its end is ours, whatever
    // an earlier transfer or park left behind.
    slot.superseded_untagged = false;
    Dropped {
        active: slot.active.take(),
        outgoing: slot.outgoing.take(),
    }
}

/// The answered call a replacement replaces: whose ends (by who sends
/// them, by its id) aren't those of the call we're in from now on.
fn note_replaced(slot: &mut CallSlot, peer: Option<String>, id: Option<String>) {
    slot.replaced_peer = peer;
    slot.left_calls.extend(id);
}

/// Whether there was a call to replace: its share ends, and it is left.
/// (It may have ended while the replacement was on its way.)
pub(super) fn replaces_a_call(replaced: &Dropped) -> bool {
    replaced.active.is_some() || replaced.outgoing.is_some()
}

/// What `call` takes over from the call it replaces: its mic as it was
/// shut there. (A replaced placed call's events are left behind.)
pub(super) fn carry_over(slot: &mut CallSlot, replaced: &Dropped, call: &IncomingCall) {
    let hold = slot.own_hold_counts();
    carry_mute(
        slot,
        replaced.active.as_ref().map(|c| c.mic_shut(hold)),
        replaced.outgoing.as_ref().map(|c| c.mic_shut(hold)),
        call,
    );
    if let Some(old) = &replaced.outgoing {
        slot.left_tags.push(old.call_tag().to_string());
    }
}

/// Answered as muted as the call it replaces (Teams keeps your mute),
/// this invitation only; "Don't use audio" or a hold of ours there
/// keeps its mic shut too (`mic_shut`: else the answer opened it,
/// Codex on #981).
fn carry_mute(
    slot: &mut CallSlot,
    active: Option<bool>,
    outgoing: Option<bool>,
    call: &IncomingCall,
) {
    slot.replacement_muted =
        carried_mute(active, outgoing).then(|| call_waiting::waiting_key(call));
}

/// The replacement is the call ringing now, and what the window shows of
/// it.
pub(super) fn ring_replacement(slot: &mut CallSlot, call: IncomingCall) -> Ringing {
    let ringing = Ringing {
        start_muted: slot.replacement_muted.is_some(),
        peer: call.caller_name(),
        peer_id: call.caller_id().unwrap_or_default(),
    };
    slot.ringing = Some(call);
    ringing
}

/// What of ours the call sends besides its audio: described to the leg it
/// moved to, and what stops when that leg wasn't told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Sending {
    pub camera: bool,
    pub sharing: bool,
}

/// The latest camera and share turns ([`CAMERA_TURNS`], [`SHARE_TURNS`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Turns {
    pub camera: u64,
    pub share: u64,
}

impl Turns {
    pub(super) fn now() -> Self {
        Turns {
            camera: CAMERA_TURNS.load(Ordering::SeqCst),
            share: SHARE_TURNS.load(Ordering::SeqCst),
        }
    }
}

/// The service moved our leg (`links`, named by `event`): the placed call
/// shown takes the new leg's links. That call and what it sends, when that
/// must now be described to the new leg; None when nothing need be, or no
/// placed call is shown (hung up meanwhile, or the call is an answered one:
/// its keep-alives and hang-up follow its leg, TASK-1042).
pub(super) fn leg_moved<'a>(
    slot: &'a mut CallSlot,
    links: teams_cli::calling::outgoing::LegLinks,
    event: &str,
) -> Option<(&'a mut OutgoingCall, Sending)> {
    let Some(call) = slot.outgoing.as_mut() else {
        if slot.active.as_mut().is_some_and(|c| c.retarget(event)) {
            tracing::info!("the answered call's leg moved");
        }
        return None;
    };
    if !call.retarget(links) {
        return None;
    }
    let sent = Sending {
        camera: call.camera_on(),
        sharing: call.is_sharing(),
    };
    Some((call, sent))
}

impl Sending {
    /// What of it is still what was described (`asked`: the turns then):
    /// a camera or share turn after that (stopped, or another started) is
    /// newer than what the description was of: its failure leaves that
    /// alone.
    pub(super) fn unless_newer(self, asked: Turns, now: Turns) -> Self {
        Sending {
            camera: self.camera && now.camera == asked.camera,
            sharing: self.sharing && now.share == asked.share,
        }
    }

    /// What the window shows off after the description failed: nothing
    /// once another call (or none) is shown.
    pub(super) fn shown_off(self, same_call: bool, asked: Turns, now: Turns) -> Self {
        if !same_call {
            return Sending::default();
        }
        self.unless_newer(asked, now)
    }

    /// What the status line says went off: the share before the camera,
    /// nothing when neither did.
    pub(super) fn failure_text(self) -> Option<String> {
        if self.sharing {
            Some(tr("Couldn't share your content"))
        } else {
            self.camera.then(|| tr("Your camera failed"))
        }
    }
}

/// What an event says of the transfer we asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TransferEvent {
    /// Its completion: they took the call, or the phrase it failed with.
    Outcome(Result<(), String>),
    /// The one transferred has taken it; whether that ends it:
    /// [`acceptance_ends`].
    Accepted,
}

impl TransferEvent {
    /// The completion is read before the acceptance.
    pub(super) fn read(json: &str) -> Option<Self> {
        match teams_cli::calling::incoming::transfer_outcome(json) {
            Some(outcome) => Some(TransferEvent::Outcome(outcome)),
            None if teams_cli::calling::incoming::transfer_accepted(json) => {
                Some(TransferEvent::Accepted)
            }
            None => None,
        }
    }
}

/// Whether a transfer's or a park's outcome (its event's callback tag,
/// `tag`) is for the call shown: tagged as that call, or not at all. One
/// tagged for a call that has ended says nothing of the call we're in now.
/// With no call left it still tells how that one went, but not over a call
/// that rings or is being placed.
pub(super) fn outcome_counts(slot: &CallSlot, tag: Option<&str>) -> bool {
    use teams_cli::calling::incoming::tag_owns;
    match (&slot.active, &slot.outgoing) {
        (Some(shown), _) => tag_owns(shown.call_tag(), tag),
        (None, Some(shown)) => tag_owns(Some(shown.call_tag()), tag),
        (None, None) => tag.is_none() || !slot.busy(),
    }
}

/// Whether a transfer's acceptance is its outcome: a blind one's, still
/// out.
pub(super) fn acceptance_ends(slot: &CallSlot) -> bool {
    slot.blind_transfer_out
}

/// The call was transferred. A consult transfer replaced the consult call:
/// it is over, and returned to be hung up.
pub(super) fn consult_replaced(slot: &mut CallSlot) -> Option<OutgoingCall> {
    slot.consult_state = Default::default();
    slot.consult_tag = None;
    slot.consult.take()
}

/// Whether Leave room was pressed already and the room's answer is out: a
/// second click has nothing more to leave. (A room joined since is left.)
pub(super) fn on_the_way_back(slot: &CallSlot) -> bool {
    slot.way_back.is_some() && slot.outgoing.is_none()
}

/// Leave room (`back`) or Leave meeting from a breakout room: what is left
/// now, the room's call (its own end isn't the main meeting's) and, for
/// Leave meeting, the main meeting held behind it. For Leave room that one
/// stays in the slot, on hold, until the room has answered
/// ([`comes_back`]): OST quitting meanwhile finds it there and leaves it
/// too, and its end and its changes still reach it (TASK-1361).
pub(super) fn leave_from_room(
    slot: &mut CallSlot,
    back: bool,
) -> (Option<OutgoingCall>, Option<OutgoingCall>) {
    let room = slot.outgoing.take();
    slot.left_tags
        .extend(room.as_ref().map(|r| r.call_tag().to_string()));
    let main = slot.held_main.take_if(|_| !back).map(|(call, _, _)| call);
    slot.way_back = slot
        .held_main
        .as_ref()
        .map(|(call, _, _)| call.call_tag().to_string());
    (room, main)
}

/// The room has answered: the main meeting with `tag`, taken to be the call
/// shown again, with its link and title. None when it ended or was left
/// meanwhile, and when another call is shown by now (a transfer that went
/// through): that one keeps the window, the meeting stays on hold.
pub(super) fn comes_back(
    slot: &mut CallSlot,
    tag: &str,
) -> Option<(OutgoingCall, QString, QString)> {
    if slot.way_back.as_deref() == Some(tag) {
        slot.way_back = None;
    }
    if slot.outgoing.is_some() || slot.active.is_some() {
        return None;
    }
    slot.held_main
        .take_if(|(call, _, _)| call.call_tag() == tag)
}

/// The breakout room's call (none when the room never came) hung up.
pub(super) async fn leave_room_call(room: Option<OutgoingCall>) {
    if let Some(room) = room
        && let Err(e) = room.hang_up().await
    {
        tracing::warn!("leaving the room: {}", short_error(&e));
    }
}

/// Leave meeting from a breakout room: the room's call and the main meeting
/// held behind it are hung up together. The main meeting's hang-up never
/// waits for the answer to the room's: OST quitting while the room was slow
/// to answer lost it, and we stayed in the meeting (TASK-1360).
pub(super) async fn leave_room_and_main(room: Option<OutgoingCall>, main: OutgoingCall) {
    let main = async {
        if let Err(e) = main.hang_up().await {
            tracing::warn!("leaving the meeting: {}", short_error(&e));
        }
    };
    tokio::join!(main, leave_room_call(room));
}

/// The transfer failed: the call stays with us, a consult call too.
pub(super) fn transfer_failed(slot: &mut CallSlot) {
    // (no longer out: a later transfer's acceptance isn't this one's)
    slot.blind_transfer_out = false;
    let (next, _) = slot
        .consult_state
        .step(teams_cli::calling::consult::Event::Failed);
    slot.consult_state = next;
}

/// Whether the window says that the transfer failed: only while it shows
/// one out (`shown`: its transfer state).
pub(super) fn failure_shows(shown: &str) -> bool {
    shown == "transferring"
}

#[cfg(test)]
#[path = "call_handover_logic_tests.rs"]
mod tests;
