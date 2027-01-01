// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A conversation's update: what it changes for the call shown (its lock,
//! what attendees may do, its layout, notes, timer, phone audio) and when a
//! call becomes a group call, decided apart from on_call_event's Qt-thread
//! glue so it's measured and unit-tested (TASK-0943.01). on_call_event asks
//! these in the same order as when they stood there, each under a lock of
//! the call slot of its own, and publishes what they say. An update for a
//! call that ended meanwhile finds no call in the slot: nothing changes.

use super::*;
use teams_cli::calling::{
    ai_interpreter::MeetingState, live_event::LiveEvent, meeting_options::MeetingCapability,
    meeting_timer::Timers, phone_audio::PhoneAudio,
};

/// Whether an event may say something of the call's conversation: an
/// update, or a meeting's capability or layout wherever it comes.
pub(super) fn is_update(json: &str) -> bool {
    json.contains("conversationUpdate")
        || json.contains("meetingCapability")
        || json.contains("layoutDetails")
}

/// Whether the update names its conversation a group call (a chat's call
/// we joined, not a Meet now meeting).
pub(super) fn names_group_call(json: &str, v: &serde_json::Value) -> bool {
    json.contains("conversation/conversationUpdate")
        && teams_cli::calling::incoming::is_group_call(v)
}

/// What the window shows the call as.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct ShownAs {
    pub meeting: bool,
    pub group: bool,
    pub scheduled: bool,
    pub adhoc_meeting: bool,
    pub test: bool,
}

impl ShownAs {
    /// Read on the Qt thread.
    pub(super) fn now() -> Self {
        ShownAs {
            meeting: calling::call_meeting(),
            group: calling::call_group(),
            scheduled: calling::call_scheduled(),
            adhoc_meeting: calling::call_adhoc_meeting(),
            test: calling::call_test(),
        }
    }

    /// Whether a call that names itself a group call is shown as one from
    /// now on: a joined conversation that isn't one yet, nor a scheduled
    /// meeting, a Meet now meeting or the test call.
    pub(super) fn becomes_group_call(self) -> bool {
        self.meeting && !self.group && !self.scheduled && !self.adhoc_meeting && !self.test
    }
}

/// Whether a conversation that turned multi-party makes the call shown a
/// group call: a connected 1:1 call (`state`: the window's).
pub(super) fn one_to_one_escalates(meeting: bool, state: &str) -> bool {
    !meeting && state == "connected"
}

/// The meeting locked or unlocked, or changed what attendees may do: its
/// capability now, when that changed.
pub(super) fn capability_changed(
    slot: &mut CallSlot,
    v: &serde_json::Value,
) -> Option<MeetingCapability> {
    match (slot.outgoing.as_mut(), slot.active.as_mut()) {
        (Some(call), _) => call.apply_capability(v).then(|| call.capability()),
        // (A meeting that called us in: TASK-1238.)
        (None, Some(call)) => call.apply_capability(v).then(|| call.capability())?,
        (None, None) => None,
    }
}

/// The call whose meeting was asked last how it stands (its id), and after
/// how many losses (backend::ask_shown_meeting; TASK-1221).
pub(super) struct AskedLast(Option<(String, u64)>);

impl AskedLast {
    pub(super) const fn new() -> Self {
        Self(None)
    }

    /// Whether loss `lost` is still unasked for call `id`: it is asked from
    /// here on.
    pub(super) fn unasked(&mut self, id: &str, lost: u64) -> bool {
        let new = !self.is(id, lost);
        if new {
            self.0 = Some((id.to_string(), lost));
        }
        new
    }

    /// Whether that was the last one asked.
    pub(super) fn is(&self, id: &str, lost: u64) -> bool {
        self.0.as_ref().is_some_and(|(i, l)| i == id && *l == lost)
    }

    /// Call `id` isn't the one shown as its question comes up: nobody was
    /// asked, so that loss is unasked for it once it's shown again.
    fn not_shown(&mut self, id: &str) {
        self.0.take_if(|(i, _)| i == id);
    }
}

/// Whether the word on hiding names of the call shown (`id`) is from after
/// the last of `losses` losses. True too when that call isn't shown any
/// more: nothing to ask, until it is again.
pub(super) fn meeting_known(slot: &CallSlot, id: &str, losses: u64, last: &mut AskedLast) -> bool {
    let Some(call) = slot.outgoing.as_ref().filter(|c| c.call_id() == id) else {
        last.not_shown(id);
        return true;
    };
    call.after_loss().word_known(losses)
}

/// The question on loss `lost` is still in line for its turn 60 s after it:
/// noted on the call shown (`id`), which is given back. None when that call
/// isn't shown any more.
pub(super) fn not_asked_in_time<'a>(
    slot: &'a mut CallSlot,
    id: &str,
    lost: u64,
    last: &mut AskedLast,
) -> Option<&'a OutgoingCall> {
    let Some(call) = slot.outgoing.as_mut().filter(|c| c.call_id() == id) else {
        last.not_shown(id);
        return None;
    };
    call.not_asked_in_time(lost);
    Some(call)
}

/// What a conversation answered (`reply`, none when it didn't) to a request
/// sent when updates had been lost `asked` times, noted on its call: the
/// one `key` names (as `key_of` does), shown or the main meeting held. That
/// call, whether it's the one shown, and whether the answer changed what the
/// meeting says of hiding names (OutgoingCall::apply_answer; TASK-1221).
/// None when the call is gone or held for a waiting one (it is asked how it
/// stands once it's shown again).
pub(super) fn links_answer<'a>(
    slot: &'a mut CallSlot,
    key: &str,
    key_of: fn(&OutgoingCall) -> &str,
    reply: Option<&serde_json::Value>,
    asked: u64,
) -> Option<(&'a OutgoingCall, bool, bool)> {
    let (shown, call) = links_update::call_now(
        slot.outgoing.as_mut(),
        slot.held_main.as_mut().map(|(c, _, _)| c),
        key,
        key_of,
    )?;
    let changed = reply.is_some_and(|r| call.apply_answer(r, asked));
    Some((call, shown, changed))
}

/// The meeting turned attendees' mics on or off: it gives or takes away
/// the link that asks it to unmute us (TASK-1152). Whether it can be asked
/// now, when the link changed.
pub(super) fn placed_unmute_link(slot: &mut CallSlot, v: &serde_json::Value) -> Option<bool> {
    slot.outgoing
        .as_mut()
        .and_then(|call| call.apply_unmute_link(v).then(|| call.can_ask_unmute()))
}

/// An answered call's, the same way (TASK-1149).
pub(super) fn answered_unmute_link(slot: &mut CallSlot, v: &serde_json::Value) -> Option<bool> {
    slot.active
        .as_mut()
        .and_then(|call| call.apply_unmute_link(v).then(|| call.can_ask_unmute()))
}

/// Interpreter turned on or off, or its language groups changed.
pub(super) fn interpretation_changed(
    slot: &mut CallSlot,
    v: &serde_json::Value,
) -> Option<MeetingState> {
    slot.outgoing.as_mut().and_then(|call| {
        call.apply_interpretation(v)
            .then(|| call.interpretation().clone())
    })
}

/// A town hall or webinar started or ended for attendees, or its layout
/// changed.
pub(super) fn event_changed(slot: &mut CallSlot, v: &serde_json::Value) -> Option<LiveEvent> {
    slot.outgoing
        .as_mut()
        .and_then(|call| call.apply_event(v).then(|| call.event()))
}

/// What an update says of the meeting's notes, for the log: how many
/// resources, and who the call elected (ids and status only).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct CollabDetails {
    pub resources: usize,
    pub leaders: Vec<String>,
}

/// The meeting's notes were made or claimed.
pub(super) fn collab_details(v: &serde_json::Value) -> Option<CollabDetails> {
    let d = [
        "/body/meetingDetails/collabDetails",
        "/meetingDetails/collabDetails",
        "/conversationUpdate/meetingDetails/collabDetails",
    ]
    .iter()
    .find_map(|p| v.pointer(p))?;
    let resources = d
        .get("resources")
        .and_then(|r| r.as_array())
        .map(|r| r.len())
        .unwrap_or(0);
    let leaders = d
        .get("collabLeaders")
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
        .map(|l| {
            format!(
                "{}:{}:{}",
                l["type"].as_str().unwrap_or(""),
                l.pointer("/participant/id")
                    .and_then(|x| x.as_str())
                    .unwrap_or(""),
                l["status"]
            )
        })
        .collect();
    Some(CollabDetails { resources, leaders })
}

/// The notes' link now ("": none), when the call's notes changed.
pub(super) fn notes_changed(slot: &mut CallSlot, v: &serde_json::Value) -> Option<String> {
    slot.outgoing.as_mut().and_then(|call| {
        call.apply_notes(v)
            .then(|| call.notes().resource_uri.clone())
    })
}

/// The acknowledgement to send when the call names you auto-elected to
/// make its notes (status 0), also after you shared your link.
pub(super) fn notes_claim(slot: &CallSlot) -> Option<Request<()>> {
    slot.outgoing.as_ref().and_then(|call| {
        let me = call.my_endpoint().0;
        let elected = call.notes().leaders.as_ref().is_some_and(|l| {
            l.iter()
                .any(|x| x.status == 0 && x.id.eq_ignore_ascii_case(&me))
        });
        elected.then(|| {
            call.publish_meeting_states_request(call.notes().claim(), "Meeting notes claim")
        })
    })
}

/// The meeting's dial-in or PSTN capability changed: both as they are now
/// (the dial-in as the window's JSON).
pub(super) fn phone_changed(
    slot: &mut CallSlot,
    v: &serde_json::Value,
) -> Option<(PhoneAudio, Option<serde_json::Value>)> {
    slot.outgoing.as_mut().and_then(|call| {
        call.apply_phone_audio(v).then(|| {
            let p = call.phone_audio();
            tracing::info!(available = p.available, "phone audio changed");
            (p, call.dial_in().map(|d| d.to_json()))
        })
    })
}

/// The window's phone JSON (`shown`) with the meeting's phone audio as it
/// is now; the rest of it (a "Call me" under way) stays.
pub(super) fn phone_shown(shown: &str, p: PhoneAudio, dial: Option<serde_json::Value>) -> String {
    let mut j: serde_json::Value =
        serde_json::from_str(shown).unwrap_or_else(|_| serde_json::json!({}));
    j["available"] = p.available.into();
    j["dialIn"] = p.dial_in.into();
    j["dialOut"] = p.dial_out.into();
    j["dial"] = dial.unwrap_or(serde_json::Value::Null);
    j.to_string()
}

/// The meeting timer changed (someone's start, pause, …).
pub(super) fn timers_changed(slot: &mut CallSlot, v: &serde_json::Value) -> Option<Timers> {
    slot.outgoing
        .as_mut()
        .and_then(|call| call.apply_timer(v).then(|| call.timers().clone()))
}

/// Teams' clock skew, measured from a live update's stamp; None when it
/// has none (the skew known before stays).
pub(super) fn timer_skew(t: &Timers, now_ms: impl FnOnce() -> i64) -> Option<i64> {
    t.stamp_ms.map(|stamp| now_ms() - stamp)
}

#[cfg(test)]
#[path = "conversation_update_logic_tests.rs"]
mod tests;
