// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A joined call's roster as it starts: our own mute in the join's roster,
//! and what the participant list asked for meanwhile still adds once its
//! answer comes, decided apart from the live call and the Qt thread, so
//! it's measured and unit-tested (TASK-0943.10). seed_roster applies these
//! under its own locks; it notes the list's names for the masking itself,
//! before [`missing`] takes any out.

use super::*;
use std::collections::HashSet;
use teams_cli::calling::roster::Participant;

/// Whether the meeting has us muted as we join: our own endpoint (`ep`) in
/// the join's roster. None when it isn't there.
pub(super) fn own_server_muted(joined: &[Participant], ep: Option<&str>) -> Option<bool> {
    ep.and_then(|ep| joined.iter().find(|p| p.endpoint_id == ep))
        .map(|p| p.server_muted)
}

/// Whom live updates named since list number `asked` was asked for, out of
/// `since` (roster_since). None when `since` isn't that list's.
pub(super) fn take_named_since(
    since: &mut Option<(u64, HashSet<String>)>,
    asked: u64,
) -> Option<HashSet<String>> {
    match since.take() {
        Some((n, named)) if n == asked => Some(named),
        // A later call's list is being asked for: this one's
        // answer is stale.
        other => {
            *since = other;
            None
        }
    }
}

/// Whether call `call_id` is still the placed one of `ids`.
pub(super) fn is_placed(ids: &CallIds, call_id: &str) -> bool {
    ids.placed.as_ref().is_some_and(|p| p.0 == call_id)
}

/// A list's answer counts while no later one is asked for (`named_since`:
/// [`take_named_since`]'s) and its call is still the placed one: whom it
/// mustn't undo then, None when it's dropped.
pub(super) fn still_counts(
    named_since: Option<HashSet<String>>,
    same_call: bool,
) -> Option<HashSet<String>> {
    named_since.filter(|_| same_call)
}

/// Whom the list `people` adds to `roster` for `me`: those it doesn't have
/// and no live update named since. The real names in it go first, unless
/// `me` presents now.
pub(super) fn missing(
    roster: &[Participant],
    me: &str,
    named_since: &HashSet<String>,
    people: Vec<Participant>,
) -> Vec<Participant> {
    // (Not a presenter now: the list's real names go; Codex.)
    let mut people = people;
    teams_cli::calling::roster::list_names_for_role(roster, me, &mut people);
    teams_cli::calling::roster::list_additions(roster, named_since, people)
}

#[cfg(test)]
#[path = "roster_seed_logic_tests.rs"]
mod tests;
