// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Team moves (TASK-0883): saved one after another, the order shown at the
//! end the one the service has.

#![cfg_attr(ost_coverage, coverage(off))]

use super::*;

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn mv(session: u64, shown: &[&str], moved: &str) -> TeamMove {
    TeamMove {
        session,
        shown: ids(shown),
        moved: moved.into(),
    }
}

#[test]
fn two_quick_moves_are_saved_one_after_the_other() {
    let mut moves = TeamMoves::default();
    let first = mv(1, &["a", "x", "b"], "x");
    let second = mv(1, &["a", "b", "x"], "x");
    assert_eq!(
        moves.add(ids(&["x", "a", "b"]), first.clone()),
        Some(first),
        "the first goes at once"
    );
    assert_eq!(moves.add(ids(&["a", "x", "b"]), second.clone()), None);
    // The first saved: the second goes, and the list isn't put back to the
    // first's order meanwhile.
    assert_eq!(
        moves.ended(1, Some(ids(&["n", "a", "x", "b"]))),
        (None, Some(second))
    );
    // The last saved: its order shows, what another device changed too.
    assert_eq!(
        moves.ended(1, Some(ids(&["n", "a", "b", "x"]))),
        (Some(ids(&["n", "a", "b", "x"])), None)
    );
    let third = mv(1, &["a", "n", "b", "x"], "a");
    assert!(moves.add(ids(&["n", "a", "b", "x"]), third).is_some());
}

#[test]
fn a_move_not_saved_goes_back_to_the_last_order_saved() {
    let mut moves = TeamMoves::default();
    assert!(
        moves
            .add(ids(&["a", "b"]), mv(1, &["b", "a"], "b"))
            .is_some()
    );
    assert_eq!(moves.ended(1, None), (Some(ids(&["a", "b"])), None));
    // The first of two saved, the second not.
    assert!(
        moves
            .add(ids(&["a", "b", "c"]), mv(1, &["b", "a", "c"], "b"))
            .is_some()
    );
    assert!(
        moves
            .add(ids(&["b", "a", "c"]), mv(1, &["c", "b", "a"], "c"))
            .is_none()
    );
    assert!(moves.ended(1, Some(ids(&["b", "a", "c"]))).1.is_some());
    assert_eq!(moves.ended(1, None), (Some(ids(&["b", "a", "c"])), None));
}

#[test]
fn another_sign_in_drops_the_moves_of_the_one_before() {
    let mut moves = TeamMoves::default();
    assert!(
        moves
            .add(ids(&["a", "b"]), mv(1, &["b", "a"], "b"))
            .is_some()
    );
    assert!(
        moves
            .add(ids(&["b", "a"]), mv(1, &["a", "b"], "a"))
            .is_none()
    );
    // Another account's first move goes at once; the old one's end neither
    // shows its order nor sends the move that waited.
    let theirs = mv(2, &["d", "c"], "d");
    assert_eq!(moves.add(ids(&["c", "d"]), theirs.clone()), Some(theirs));
    assert_eq!(moves.ended(1, Some(ids(&["b", "a"]))), (None, None));
    assert_eq!(moves.ended(2, None), (Some(ids(&["c", "d"])), None));
}

#[test]
fn teams_sort_by_the_order_and_the_rest_stay_after() {
    let mut teams = json!([
        {"thread_id": "a"}, {"thread_id": "new"}, {"thread_id": "b"}, {"thread_id": "c"}]);
    sort_teams(&mut teams, &ids(&["c", "gone", "a"]));
    assert_eq!(team_ids(&teams), ids(&["c", "a", "new", "b"]));
}
