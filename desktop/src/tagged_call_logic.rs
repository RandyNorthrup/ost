// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The events of a call of ours that isn't the one shown, told by its
//! callback tag: the pre-join's preheated call, the main meeting kept or
//! held while we're in a breakout room, and the main meeting we go back to
//! through its lobby. Decided apart from on_call_event's Qt-thread glue so
//! it's measured and unit-tested (TASK-0943.04). on_call_event asks these
//! one after the other, each under the call slot's lock it took for that
//! call, and publishes what they say. An event whose tag isn't such a call's
//! (one closed or let go meanwhile) changes nothing here and goes on.

use super::*;

/// The pre-join's preheated call: its watcher (preheat_for_prejoin) reads
/// its events; it isn't a call of ours until Join now. Whether the event is
/// its (noted on it here, for Join now).
pub(super) fn preheat_event(slot: &mut CallSlot, tag: &str, json: &str) -> bool {
    let Some(p) = slot.preheat.as_mut().filter(|p| p.tag == tag) else {
        return false;
    };
    if json.contains("breakoutDetails")
        && let Some(rooms) = teams_cli::calling::breakout::assigned_rooms(json)
    {
        tracing::info!(
            rooms = rooms.len(),
            open = rooms.iter().filter(|r| r.open).count(),
            "pre-join: breakout rooms (kept for Join now)"
        );
        p.breakout = Some(serde_json::to_string(&rooms).unwrap_or_default());
    }
    // A compliance recorder starting or stopping before Join now:
    // kept with the call, shown when it is joined; while the call
    // is still being placed, kept for it (Preheat::early).
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json) {
        match p.call.as_mut() {
            Some(call) => call.note_compliance(&v),
            None if json.contains("\"28:") => {
                if p.early.len() >= PREHEAT_EARLY_KEPT {
                    p.early.remove(0);
                }
                p.early.push(v);
            }
            None => {}
        }
    }
    true
}

/// The main meeting's conversation we keep while in a breakout room: its
/// updates (its meeting code, our assignments) and its end, which leaves the
/// room's call alone. Whether the event is its.
pub(super) fn kept_main_event(slot: &mut CallSlot, tag: &str, json: &str) -> bool {
    let Some(k) = slot.kept_main.as_mut().filter(|k| k.call_tag() == tag) else {
        return false;
    };
    if teams_cli::calling::incoming::is_call_end_event(json) {
        tracing::info!("the main meeting's kept conversation ended");
        slot.kept_main = None;
        return true;
    }
    k.note_event(json);
    if json.contains("breakoutDetails")
        && let Some(rooms) = teams_cli::calling::breakout::assigned_rooms(json)
    {
        tracing::info!(
            rooms = rooms.len(),
            open = rooms.iter().filter(|r| r.open).count(),
            "main meeting (kept): breakout rooms"
        );
    }
    true
}
