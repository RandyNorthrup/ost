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

/// Whether the event is an update of its call's conversation that is older
/// than one the call has had (of the call shown, one held, the one we go
/// back to or the pre-join's): Teams leaves such an update out whole, so a
/// stopped timer doesn't run again and an older notes link doesn't come
/// back (TASK-1286). Asked once for each event, before anything reads it.
pub(super) fn is_late_update(slot: &mut CallSlot, tag: Option<&str>, json: &str) -> bool {
    let Ok(event) = serde_json::from_str::<serde_json::Value>(json) else {
        return false;
    };
    let Some(tag) = tag else {
        // (An answered call without a tag of its own has untagged updates;
        // with a call held beside it, whose this one is isn't certain.)
        return call_waiting::held_count(slot) == 0
            && slot
                .active
                .as_mut()
                .is_some_and(|c| c.call_tag().is_none() && c.is_late_update(&event));
    };
    let placed = [
        slot.outgoing.as_mut(),
        slot.held_main.as_mut().map(|(c, _, _)| c),
        slot.lobby_return.as_mut().map(|(c, _, _)| c),
        slot.preheat.as_mut().and_then(|p| p.call.as_mut()),
    ];
    if let Some(call) = placed.into_iter().flatten().find(|c| c.call_tag() == tag) {
        return call.is_late_update(&event);
    }
    if let Some(call) = slot.active.as_mut().filter(|c| c.call_tag() == Some(tag)) {
        return call.is_late_update(&event);
    }
    call_waiting::held_late_update(slot, tag, &event)
}

/// What an update left out as older ([`is_late_update`]) still says of its
/// call's recording consent (TASK-1200): the newer one that came first may
/// have been about something else, and then nobody would be asked. The call
/// itself knows which of them said it last. The state for the window when
/// the call shown changed; that of one held or not shown is read when it
/// comes back ([`consent_elsewhere`]).
pub(super) fn late_consent(
    slot: &mut CallSlot,
    tag: Option<&str>,
    json: &str,
) -> Option<(
    teams_cli::calling::recording_consent::Details,
    teams_cli::calling::recording_consent::Consent,
)> {
    if !json.contains("recordingConsentDetails") {
        return None;
    }
    let event = serde_json::from_str::<serde_json::Value>(json).ok()?;
    // Only that of it: the rest of an older update is out of date.
    let consent = teams_cli::calling::recording_consent::consent_details(&event)?;
    let event = serde_json::json!({
        "callAgentPath": event["callAgentPath"],
        "body": {
            "sequenceNumber": event["body"]["sequenceNumber"],
            "meetingDetails": { "recordingConsentDetails": consent },
        },
    });
    if let Some(tag) = tag {
        if call_waiting::held_late_consent(slot, tag, &event) {
            return None;
        }
        // The main meeting on hold or waiting in its lobby, the pre-join's.
        if consent_elsewhere(slot, tag, &event) {
            tracing::info!("a late update changed the recording consent of a call not shown");
            return None;
        }
    }
    let shown = match (slot.outgoing.as_ref(), slot.active.as_ref()) {
        (Some(c), _) => tag == Some(c.call_tag()),
        (None, Some(c)) => tag == c.call_tag(),
        (None, None) => false,
    };
    shown.then(|| consent_update(slot, &event)).flatten()
}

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
            Some(call) => {
                call.note_compliance(&v);
                // (Its capability as it changes meanwhile: the call
                // joined shows the meeting by it.)
                call.apply_capability(&v);
            }
            None if json.contains("\"28:") || json.contains("meetingCapability") => {
                if p.early.len() >= PREHEAT_EARLY_KEPT {
                    p.early.remove(0);
                }
                p.early.push((teams_cli::calling::after_loss::losses(), v));
            }
            None => {}
        }
    }
    true
}

/// The events kept while the preheated call was being placed
/// (`Preheat::early`), noted on it now that it is, in their order. One from
/// before updates were lost says nothing of how the meeting stands since
/// (TASK-1221; Codex security review).
pub(super) fn note_early(call: &mut OutgoingCall, early: Vec<(u64, serde_json::Value)>) {
    for (came, v) in early {
        call.note_compliance(&v);
        call.apply_capability_from(&v, came);
    }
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

/// What an event of the main meeting we're going back to means.
pub(super) enum LobbyReturn {
    /// We go on waiting in its lobby.
    Waits,
    /// It ended, or we weren't let in: we stay in the room.
    Ended,
    /// Let in: it takes over.
    LetIn(Box<LetIn>),
}

/// The main meeting that let us in, with its link and title, and the
/// room's call, which is left (its events and its end are its own from
/// now on).
pub(super) struct LetIn {
    pub call: OutgoingCall,
    pub url: QString,
    pub title: QString,
    pub room: Option<OutgoingCall>,
}

/// The main meeting we're going back to, held in its lobby while we stay in
/// the room: let in, it takes over and the room is left (Teams leaves the
/// room once the main meeting's call is connected). None when the event
/// isn't its.
pub(super) fn lobby_return_event(
    slot: &mut CallSlot,
    tag: &str,
    json: &str,
) -> Option<LobbyReturn> {
    let (pending, _, _) = slot
        .lobby_return
        .as_mut()
        .filter(|(c, _, _)| c.call_tag() == tag)?;
    if let Some(links) = teams_cli::calling::outgoing::leg_retarget(json) {
        // Not our call yet: what it sends is described once it is.
        let _ = pending.retarget(links);
    }
    // A recorder starting or stopping while we wait: kept with the
    // call and shown once it is let in, as the preheated call's
    // (Codex).
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json) {
        pending.note_compliance(&v);
    }
    if teams_cli::calling::incoming::is_call_end_event(json) {
        tracing::info!("the main meeting's lobby call ended; staying in the room");
        slot.lobby_return = None;
        return Some(LobbyReturn::Ended);
    }
    if let Some(update) = teams_cli::calling::outgoing::lobby_admission(json)
        && let Some((mut call, url, title)) = slot.lobby_return.take()
    {
        call.admit_from_lobby(&update);
        let room = slot.outgoing.take();
        if let Some(r) = room.as_ref() {
            slot.left_calls.push(r.call_id().to_string());
            slot.left_tags.push(r.call_tag().to_string());
        }
        return Some(LobbyReturn::LetIn(Box::new(LetIn {
            call,
            url,
            title,
            room,
        })));
    }
    Some(LobbyReturn::Waits)
}

/// Whether the event is the held main meeting's: its rooms (managed from
/// the room too) and its end; the room's window shows nothing else of it.
pub(super) fn is_held_main(slot: &CallSlot, tag: &str) -> bool {
    slot.held_main
        .as_ref()
        .is_some_and(|(c, _, _)| c.call_tag() == tag)
}

/// The held main meeting ended: it is let go, and the room's call goes on.
/// Whether this event is that.
pub(super) fn held_main_ended(slot: &mut CallSlot, json: &str) -> bool {
    if !teams_cli::calling::incoming::is_call_end_event(json) {
        return false;
    }
    tracing::info!("the held main meeting ended");
    slot.held_main = None;
    true
}

/// What the held main meeting's event says for its way back, kept with it.
pub(super) fn note_held_main(slot: &mut CallSlot, event: &serde_json::Value) {
    if let Some((c, _, _)) = slot.held_main.as_mut() {
        // Its recorders named only in reduced form, asked about then
        // (Codex).
        c.note_reduced_bots(event);
        // Its capability updates (Allow reactions, attendee
        // restrictions, the lock...): kept with it, so the way back
        // shows the meeting as it allows things now (TASK-0897).
        if c.apply_capability(event) {
            tracing::info!("the held main meeting's capability changed");
        }
    }
}

/// Its compliance recorders' newest states (`compliance` locks them), kept
/// with it until the organizer returns (TASK-0642).
pub(super) fn held_main_recorders<'a>(
    tag: &str,
    event: Option<&serde_json::Value>,
    compliance: impl Fn() -> std::sync::MutexGuard<'a, String>,
) {
    let recorders = event
        .map(teams_cli::calling::compliance::compliance_recordings)
        .unwrap_or_default();
    if !recorders.is_empty() {
        use teams_cli::calling::compliance;
        let mut held = compliance();
        *held = compliance::window_json(&compliance::merged(
            &compliance::bots_from_window_json(&held),
            &recorders,
        ));
    }
    // (A recorder leaving, or back after leaving, as the call
    // shown's: Codex.)
    let reduced = event
        .map(teams_cli::calling::compliance::reduced_bots)
        .unwrap_or_default();
    let mut held = compliance();
    if let Some(v) = held_compliance_rejoins(tag, &recorders, &reduced, &held) {
        *held = v;
    }
}

/// Your own role changing while it's held (a demotion, a promotion): kept
/// with it, so you come back as it has you now, and its masking with you
/// (TASK-0904, Codex). Your entries in its roster update; `me`, your MRI, is
/// asked for only when it is one.
pub(super) fn held_main_self(
    json: &str,
    me: impl FnOnce() -> String,
) -> Vec<teams_cli::calling::roster::Participant> {
    teams_cli::calling::roster::roster_delta(json)
        .map(|delta| held_main_roster_self(delta, &me()))
        .unwrap_or_default()
}

/// Your entries (`mine`, [`held_main_self`]'s) in the held main meeting's
/// roster update: your role is known again after lost updates (TASK-1221).
pub(super) fn held_main_role_heard(
    slot: &mut CallSlot,
    mine: &[teams_cli::calling::roster::Participant],
) {
    if let Some((c, _, _)) = slot.held_main.as_mut() {
        c.hear_roster(mine);
    }
}

/// The held main meeting's rooms, as the window's JSON, when it lists them.
pub(super) fn held_main_rooms(json: &str) -> Option<String> {
    let rooms = teams_cli::calling::breakout::all_rooms(json)?;
    Some(serde_json::to_string(&rooms).unwrap_or_default())
}

#[cfg(test)]
#[path = "tagged_call_logic_tests.rs"]
mod tests;
