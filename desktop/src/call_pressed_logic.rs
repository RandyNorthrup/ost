// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which call a press in the window is for (Leave, End meeting, and what the
//! window asks of its meeting: mute all, lock, admit): the one it
//! showed then. The press waits for the call slot, and by its turn that
//! call may have ended by itself and one held behind it be shown in its
//! place (its End would end another meeting for everyone), or it may be on
//! hold for a call accepted just before. Decided under the slot's lock,
//! apart from the window, so it can be tested.

use super::*;

/// The call the window showed at a press, and those on hold then, from its
/// mirror of the slot ([`CallIds`]). By their queues: an answered call may
/// have no id.
#[derive(Clone, Debug, Default)]
pub(super) struct Pressed {
    call: Option<OpQueue>,
    /// The id of a meeting joined, but not in the slot yet
    /// ([`publish_placed_ahead`]).
    joining: Option<String>,
    held: Vec<OpQueue>,
}

/// Where the call pressed is once the slot is locked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum At {
    /// Shown, as it was.
    Shown,
    /// On hold: another call was accepted, or resumed, over it.
    Held,
    /// Neither. What is shown (if anything) took its place and is over with
    /// it: a transfer's replacement, the room or meeting moved to, the
    /// consult that carried on, the call placed or answered meanwhile.
    Replaced,
    /// It ended by itself, and a call that was on hold at the press is
    /// shown: the press was never for that one.
    Gone,
}

impl At {
    /// Whether the call shown now goes, with what the slot keeps of it.
    pub(super) fn takes_shown(self) -> bool {
        matches!(self, Self::Shown | Self::Replaced)
    }
}

/// What End meeting ends (boxed: a call is some kilobytes, `Nothing` none).
pub(super) enum EndMeeting {
    /// The meeting End was pressed in, which we placed or joined: ended for
    /// everyone.
    ForEveryone(Box<OutgoingCall>),
    /// Another placed or joined call that took its place: only left.
    Leave(Box<OutgoingCall>),
    /// A call we answered: there is no End meeting for it, so it's hung up
    /// rather than left going on behind a closed window (Codex on #1131).
    HangUp(Box<ActiveCall>),
    Nothing,
}

impl Pressed {
    /// The call the window shows now.
    pub(super) fn now(ids: &CallIds) -> Self {
        Self {
            call: ids.call.clone(),
            joining: ids
                .placed
                .as_ref()
                .filter(|_| ids.call.is_none())
                .map(|p| p.0.clone()),
            held: ids.held_calls.clone(),
        }
    }

    /// Whether the slot's call shown is the one pressed.
    fn is_shown(&self, slot: &CallSlot) -> bool {
        match &self.call {
            Some(call) => slot_call(slot).is_some_and(|c| c.same(call)),
            None => slot
                .outgoing
                .as_ref()
                .is_some_and(|c| self.joining.as_deref() == Some(c.call_id())),
        }
    }

    /// Where the call pressed is now.
    pub(super) fn at(&self, slot: &CallSlot) -> At {
        if self.is_shown(slot) {
            return At::Shown;
        }
        let on_hold = self.call.as_ref().is_some_and(|call| {
            call_waiting::held_calls(slot).any(|h| h.queue().is_some_and(|q| q.same(call)))
        });
        if on_hold {
            At::Held
        } else if slot_call(slot).is_some_and(|c| self.held.iter().any(|h| h.same(c))) {
            At::Gone
        } else {
            At::Replaced
        }
    }

    /// Whether the window (its mirror `ids`) still shows the call pressed; one
    /// that was in no slot yet at the press counts as shown.
    pub(super) fn is_windows(&self, ids: &CallIds) -> bool {
        self.call.is_none() || self.call == ids.call
    }

    /// The call pressed, when it's one we placed or joined (or what took
    /// its place): shown, or on hold by now.
    pub(super) fn placed<'a>(&self, slot: &'a mut CallSlot) -> Option<&'a mut OutgoingCall> {
        match (self.at(slot), &self.call) {
            (At::Shown | At::Replaced, _) => slot.outgoing.as_mut(),
            (At::Held, Some(call)) => outgoing_by_queue(slot, call),
            _ => None,
        }
    }

    /// The call pressed itself: shown, on hold for a waiting call, or the
    /// main meeting held while we're in one of its rooms. What the window
    /// asks of its call goes to this one or to nobody, never to what took
    /// its place, nor to the same meeting joined again.
    pub(super) fn itself<'a>(&self, slot: &'a mut CallSlot) -> Option<MediaCall<'a>> {
        let at = self.at(slot);
        let Some(call) = &self.call else {
            // (It was being joined at the press.)
            let joined = slot.outgoing.as_mut().filter(|_| at == At::Shown);
            return joined.map(MediaCall::Placed);
        };
        let main = slot.held_main.as_ref().map(|(c, _, _)| c.queue());
        let there = matches!(at, At::Shown | At::Held) || main.is_some_and(|q| q.same(call));
        there.then(|| media_by_queue(slot, call)).flatten()
    }

    /// The call pressed, as the calls under way are told apart.
    pub(super) fn queue(&self) -> Option<&OpQueue> {
        self.call.as_ref()
    }

    /// The auth of the call pressed when it's one we answered, loaded before
    /// the slot is locked for a request.
    /// None for a placed or joined call, which signs its own.
    pub(super) async fn answered_auth(&self) -> Option<anyhow::Result<CallAuth>> {
        let answered = match self.itself(&mut *call_slot().lock().await)? {
            MediaCall::Answered(_) => true,
            MediaCall::Placed(_) => false,
        };
        if !answered {
            return None;
        }
        Some(CallAuth::load().await)
    }

    /// [`Self::itself`], when it's one we placed or joined.
    fn itself_placed<'a>(&self, slot: &'a mut CallSlot) -> Option<&'a mut OutgoingCall> {
        match self.itself(slot)? {
            MediaCall::Placed(call) => Some(call),
            MediaCall::Answered(_) => None,
        }
    }

    /// Send a request of the call pressed, prepared under the slot's lock
    /// and sent once it's let go; None once that call is gone.
    pub(super) async fn request<T>(
        &self,
        prepare: impl FnOnce(&mut OutgoingCall) -> Request<T>,
    ) -> Option<anyhow::Result<T>> {
        let request = self
            .itself_placed(&mut *call_slot().lock().await)
            .map(prepare)?;
        Some(request.await)
    }

    /// An operation in the queue of the call pressed; None once that call is
    /// gone.
    pub(super) async fn op<T: 'static>(
        &self,
        prepare: impl FnOnce(&mut OutgoingCall) -> Op<OutgoingCall, T>,
    ) -> Option<anyhow::Result<T>> {
        let queue = self
            .itself_placed(&mut *call_slot().lock().await)
            .map(|call| call.queue().clone())?;
        queued_op_on(&queue, outgoing_by_queue, prepare).await
    }

    /// What `read` says of the call pressed; None once that call is gone.
    pub(super) async fn read<T>(&self, read: impl FnOnce(&OutgoingCall) -> T) -> Option<T> {
        self.itself_placed(&mut *call_slot().lock().await)
            .map(|call| read(call))
    }

    /// The staged event of the call pressed; None once that call is gone.
    pub(super) async fn event(&self) -> Option<teams_cli::calling::live_event::LiveEvent> {
        self.read(OutgoingCall::event).await
    }

    /// Take the call Leave leaves out of the slot: the one pressed, or what
    /// took its place. The call held behind the one shown comes back
    /// (`restore`); one held at the press never goes.
    pub(super) fn take_left(
        &self,
        slot: &mut CallSlot,
        restore: impl FnOnce(&mut CallSlot) -> bool,
    ) -> (Option<OutgoingCall>, Option<ActiveCall>) {
        match self.at(slot) {
            At::Shown | At::Replaced => call_waiting::take_shown(slot, restore),
            At::Held => self
                .call
                .as_ref()
                .and_then(|call| call_waiting::take_held_call(slot, call))
                .unwrap_or_default(),
            At::Gone => {
                tracing::info!("the call to leave had ended; the one held behind it goes on");
                (None, None)
            }
        }
    }

    /// Take the call End meeting ends out of the slot, as [`Self::take_left`]
    /// does. Only the meeting pressed is ended for everyone.
    pub(super) fn take_ended(
        &self,
        slot: &mut CallSlot,
        restore: impl FnOnce(&mut CallSlot) -> bool,
    ) -> EndMeeting {
        let at = self.at(slot);
        match self.take_left(slot, restore) {
            (Some(call), _) if at == At::Replaced => EndMeeting::Leave(Box::new(call)),
            (Some(call), _) => EndMeeting::ForEveryone(Box::new(call)),
            (None, Some(call)) => EndMeeting::HangUp(Box::new(call)),
            (None, None) => EndMeeting::Nothing,
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_pressed_logic_tests.rs"]
mod tests;
