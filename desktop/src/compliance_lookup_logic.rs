// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The participant list asked about compliance recorders named only in
//! reduced form: whom to ask about, which call's list, and what its answer
//! says, decided apart from the live calls and the Qt thread, so it's
//! measured and unit-tested (TASK-0943.10). fetch_compliance_of applies
//! these under its own locks and does the asking and trying again.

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

#[cfg(test)]
#[path = "compliance_lookup_logic_tests.rs"]
mod tests;
