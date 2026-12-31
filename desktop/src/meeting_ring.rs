// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call into a meeting (someone there added you from its People pane):
//! it rings like any call, but isn't answered. Accept opens the meeting's
//! Join page, as Join in its chat does: nothing goes out before you press
//! Join there, and what the meeting asks first is asked there.

use super::*;

/// The meeting a ringing (or waiting) call calls us into, and which call it
/// is ([`call_waiting::waiting_key`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct MeetingRing {
    thread: String,
    /// Its post in a channel, else "0".
    post: String,
    key: (Option<String>, Option<String>),
}

impl MeetingRing {
    /// (Teams Rooms answers every invitation as itself.)
    pub(super) fn of(call: &IncomingCall) -> Option<Self> {
        let (thread, post) = call.meeting()?;
        (!teams_cli::calling::room_mode::is_active()).then(|| Self {
            thread,
            post,
            key: call_waiting::waiting_key(call),
        })
    }

    /// Whether the window's call (`state`, on `thread`, joined by `link`)
    /// is that meeting: being joined, in its lobby or in it. A channel's
    /// meetings share the thread and are told apart by their post.
    fn shown(&self, state: &str, thread: &str, link: &str) -> bool {
        !matches!(state, "" | "ended")
            && self.thread == thread
            && (self.post == "0"
                || outgoing::MeetingLink::parse(link).is_some_and(|l| l.message_id == self.post))
    }

    /// The accepted call leaves the slot unanswered. Its end isn't that of
    /// the call we're in, nor of the meeting once we've joined it (as with a
    /// group chat's call, joined instead of answered).
    fn take(&self, slot: &mut CallSlot) -> Option<IncomingCall> {
        let rung = [&mut slot.ringing, &mut slot.waiting]
            .into_iter()
            .find_map(|r| r.take_if(|c| call_waiting::waiting_key(c) == self.key))?;
        if let Some(id) = rung.call_id() {
            slot.unanswered_while_busy.retain(|u| *u != id);
            slot.left_calls.push(id);
        }
        slot.left_tags.extend(rung.callback_tag());
        if slot.active.is_none() && slot.outgoing.is_none() {
            slot.group_invite_at = Some(std::time::Instant::now());
        }
        Some(rung)
    }
}

/// Called into a meeting again, under the call id of a ring we took to its
/// Join page: this ring's end is its own.
pub(super) fn rings_again(slot: &mut CallSlot, call: &IncomingCall) {
    if let (Some(_), Some(id)) = (call.meeting(), call.call_id()) {
        slot.left_calls.retain(|left| *left != id);
    }
}

impl calling::qobject::CallBackend {
    fn shows(&self, ring: &MeetingRing) -> bool {
        ring.shown(
            &calling::call_state().to_string(),
            &calling::call_thread_id().to_string(),
            &self.rust().last_join.0.to_string(),
        )
    }

    /// Accept of a call into a meeting: the call is taken unanswered and the
    /// meeting's Join page opens. Not if we're in that meeting already.
    pub(super) fn open_rung_meeting(self: Pin<&mut Self>, ring: MeetingRing) {
        let there = self.shows(&ring);
        tracing::info!(thread = %ring.thread, there, "called into a meeting: to its Join page");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            // (The attach sent while it rings finishes first: its answer
            // names the meeting.)
            drop(ringing_probe().lock().await);
            let Some(mut rung) = ring.take(&mut *call_slot().lock().await) else {
                tracing::info!("the call accepted isn't the one ringing now; no Join page");
                return;
            };
            if there {
                return;
            }
            // (Sent now if it wasn't: a ring over a call, a video call's.)
            if let Ok(auth) = CallAuth::load().await {
                auth.probe_video(&mut rung).await;
            }
            let page = rung.join_page();
            let _ = qt.queue(move |mut this| match page {
                _ if this.shows(&ring) => {}
                Some((url, title)) => {
                    let title = if title.is_empty() {
                        tr("Meeting")
                    } else {
                        title
                    };
                    this.as_mut().prejoin_requested(
                        QString::from(url.as_str()),
                        QString::from(title.as_str()),
                    );
                }
                None => core_status(QString::from(
                    tr("OST couldn't open this meeting's Join page. Join from the meeting's chat.")
                        .as_str(),
                )),
            });
        });
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "meeting_ring_tests.rs"]
mod tests;
