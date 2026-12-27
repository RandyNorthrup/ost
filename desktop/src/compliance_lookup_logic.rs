// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The participant list asked about compliance recorders named only in
//! reduced form: whom to ask about, which call's list, and what its answer
//! says, decided apart from the live calls and the Qt thread, so it's
//! measured and unit-tested (TASK-0943.10). fetch_compliance_of applies
//! these under its own locks and does the asking and trying again;
//! route_compliance_answer takes the answer where [`goes_to`] says.

use super::*;
use teams_cli::calling::compliance::{self, ComplianceRecording};

/// The participant list's request, ready to send.
pub(super) type ListRequest =
    std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<serde_json::Value>> + Send>>;

/// The asked list (COMPLIANCE_ASKED) is call `call`'s from here on: another
/// call's goes.
pub(super) fn keep_asked_of(asked: &mut (String, Vec<String>), call: &str) {
    if asked.0 != call {
        *asked = (call.to_string(), Vec::new());
    }
}

/// Those of `bots` not asked about yet in the asked list's call, noted as
/// asked.
pub(super) fn not_asked_yet(asked: &mut (String, Vec<String>), bots: Vec<String>) -> Vec<String> {
    let new: Vec<String> = bots.into_iter().filter(|b| !asked.1.contains(b)).collect();
    asked.1.extend(new.iter().cloned());
    new
}

/// The request for the participant list of the call in `slot`: a placed
/// call's, or an answered one's with its call auth (Codex).
pub(super) fn list_request(
    slot: &CallSlot,
    auth: &Option<CallAuth>,
) -> anyhow::Result<ListRequest> {
    match (&slot.outgoing, &slot.active, auth) {
        (Some(c), _, _) => c.participants_reply_request().map(|r| Box::pin(r) as _),
        (None, Some(a), Some(auth)) => a.participants_reply_request(auth).map(|r| Box::pin(r) as _),
        _ => Err(anyhow::anyhow!("No call auth for the answered call")),
    }
}

/// How often each of `bots` has left the call by now (`departures`).
pub(super) fn departed(bots: &[String], departures: impl Fn(&str) -> u64) -> Vec<(String, u64)> {
    bots.iter().map(|b| (b.clone(), departures(b))).collect()
}

/// What a participant list says of the recorders it was asked about.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Answer {
    /// The recorders' states it gives, but for those that left since.
    pub found: Vec<ComplianceRecording>,
    /// Those asked about it leaves open: asked about again.
    pub missing: Vec<String>,
}

/// The participant list `reply` to a question about `bots`. `departed`: how
/// often each had left as it was asked; `departures`: how often by now.
pub(super) fn answer(
    reply: &serde_json::Value,
    bots: &[String],
    departed: &[(String, u64)],
    departures: impl Fn(&str) -> u64,
) -> Answer {
    let found: Vec<_> = compliance::compliance_in_participants(reply)
        .into_iter()
        .filter(|r| {
            departed
                .iter()
                .find(|(b, _)| *b == r.bot)
                .is_none_or(|(b, n)| departures(b) == *n)
        })
        .collect();
    // A bot asked about that the list doesn't resolve (a 200
    // without its compliance details), and that hasn't left
    // meanwhile, is asked about again too (Codex).
    let missing = unresolved_compliance_bots(bots, &found, |b| {
        departed
            .iter()
            .find(|(d, _)| d == b)
            .is_some_and(|(d, n)| departures(d) != *n)
    });
    Answer { found, missing }
}

/// Where a lookup's answer goes: to its own call, wherever that is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GoesTo {
    /// Its call is the one shown: into the window.
    Shown,
    /// Its call is the main meeting held during a breakout room.
    HeldMain,
    /// Its call is held for a waiting one, and has the answer now.
    HeldCall,
    /// Another call is shown: this one's gone, and the answer with it.
    Gone,
    /// No call at all: out of the slot for a moment, looked for again.
    NotSeen,
}

/// Where the answer `found` for call `call` (its compliance key) goes. A
/// call held for a waiting one takes it here, under the slot's lock.
pub(super) fn goes_to(slot: &mut CallSlot, call: &str, found: &[ComplianceRecording]) -> GoesTo {
    if compliance_call_key(slot).as_deref() == Some(call) {
        return GoesTo::Shown;
    }
    if slot
        .held_main
        .as_ref()
        .is_some_and(|(c, _, _)| c.call_tag() == call)
    {
        return GoesTo::HeldMain;
    }
    if call_waiting::compliance_answer_for_held(slot, call, found) {
        return GoesTo::HeldCall;
    }
    // Another call shown: this one's gone. None at all: out of the
    // slot for a moment, looked for again.
    if slot.outgoing.is_some() || slot.active.is_some() {
        GoesTo::Gone
    } else {
        GoesTo::NotSeen
    }
}

/// The held main meeting's compliance state (`held`, as the window's JSON)
/// with the answer `found`, which only fills in the recorders it has no
/// state for.
pub(super) fn filled_window(held: &str, found: &[ComplianceRecording]) -> String {
    compliance::window_json(&compliance::filled(
        &compliance::bots_from_window_json(held),
        found,
    ))
}

#[cfg(test)]
#[path = "compliance_lookup_logic_tests.rs"]
mod tests;
