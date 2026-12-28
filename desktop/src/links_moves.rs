// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which of OST's calls are told of a new push address beyond the placed
//! calls' conversations (`move_call_links`): each call's leg (TASK-1042),
//! an answered call's conversation (TASK-1041) and a main meeting's kept
//! without a call while we're in a breakout room. Taken out of the call slot
//! in one look and sent without it, with [`links_update`]'s one retry.

use super::*;
use teams_cli::calling::call_links::LegUpdate;
use teams_cli::calling::outgoing::LinksUpdate;

/// What one call has to be told.
struct Move {
    /// Its callback tag ("" for an answered call without one).
    tag: String,
    conversation: Option<LinksUpdate>,
    leg: Option<LegUpdate>,
}

/// The calls to be told of one address.
#[derive(Default)]
pub(super) struct Moves(Vec<Move>);

/// The placed and joined calls of the slot, wherever they are: shown, held
/// under a breakout room or for a waiting call, consulted, preheated, or
/// waiting in the main meeting's lobby.
fn placed(slot: &CallSlot) -> impl Iterator<Item = &OutgoingCall> {
    let held = slot.held_main.iter().chain(&slot.lobby_return);
    let preheated = slot.preheat.as_ref().and_then(|p| p.call.as_ref());
    slot.outgoing
        .iter()
        .chain(held.map(|(c, _, _)| c))
        .chain(&slot.consult)
        .chain(preheated)
        .chain(call_waiting::held_calls(slot).filter_map(|h| h.placed()))
}

/// Whether a call of the slot is still to be told of the live address.
pub(super) fn behind(slot: &CallSlot) -> bool {
    placed(slot).any(|c| c.leg_behind_live_session())
        || slot
            .active
            .iter()
            .chain(call_waiting::held_calls(slot).filter_map(|h| h.answered()))
            .any(|c| c.links_behind_live_session())
        || slot
            .kept_main
            .as_ref()
            .is_some_and(|k| k.links_behind_live_session())
}

/// What the slot's calls are to be told of the address (`surl`, `epid`),
/// each once per address. (A placed call's conversation isn't here: the one
/// shown and the main meeting held are `move_call_links`'s own, another's
/// is moved as it's shown again, with its roster read.)
pub(super) fn take(slot: &mut CallSlot, surl: &str, epid: &str) -> Moves {
    let mut moves: Vec<Move> = placed(slot)
        .map(|c| Move {
            tag: c.call_tag().to_string(),
            conversation: None,
            leg: c.leg_update_for(surl, epid),
        })
        .collect();
    let mut answered = |c: &mut ActiveCall| {
        let (conversation, leg) = c.links_updates_for(surl, epid);
        moves.push(Move {
            tag: c.call_tag().unwrap_or_default().to_string(),
            conversation,
            leg,
        });
    };
    slot.active.iter_mut().for_each(&mut answered);
    call_waiting::held_calls_mut(slot)
        .filter_map(|h| h.answered_mut())
        .for_each(&mut answered);
    if let Some(k) = slot.kept_main.as_mut() {
        moves.push(Move {
            tag: k.call_tag().to_string(),
            conversation: k.links_update_for(surl, epid),
            leg: None,
        });
    }
    moves.retain(|m| m.conversation.is_some() || m.leg.is_some());
    Moves(moves)
}

impl Moves {
    /// The leg of the call tagged `tag`, right after its conversation.
    pub(super) async fn send_leg(&mut self, tag: &str, wanted: impl Fn() -> bool) {
        if let Some(i) = self.0.iter().position(|m| m.tag == tag) {
            self.0.swap_remove(i).send(&wanted).await;
        }
    }

    /// All that are left, each call's conversation before its leg.
    pub(super) async fn send_rest(self, wanted: impl Fn() -> bool) {
        for m in self.0 {
            m.send(&wanted).await;
        }
    }
}

impl Move {
    async fn send(self, wanted: &impl Fn() -> bool) {
        let told = |what: &str, sent: anyhow::Result<serde_json::Value>| match sent {
            Ok(_) => {
                tracing::info!("calls: {what} took the call's callbacks at the new push address")
            }
            Err(e) => {
                tracing::warn!(
                    "calls: {what} wasn't told of the new push address: {}",
                    short_error(&e)
                )
            }
        };
        // (Not begun once the address changed again: the newer one's turn
        // comes next, and it tells each call once.)
        if let Some(u) = self.conversation.as_ref().filter(|_| wanted()) {
            let answered = |_: &serde_json::Value| u.answered(roster_pushes_of(&self.tag));
            let sent = links_update::send_recorded(|| u.send(), wanted, answered).await;
            told("the conversation", sent);
        }
        if let Some(u) = self.leg.as_ref().filter(|_| wanted()) {
            told(
                "the leg",
                links_update::send_retried(|| u.send(), wanted).await,
            );
        }
    }
}

#[cfg(test)]
#[path = "links_moves_tests.rs"]
mod tests;
