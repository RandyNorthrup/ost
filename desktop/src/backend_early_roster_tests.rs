// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;
use std::time::{Duration, Instant};

fn roster(tag: &str, n: u32) -> String {
    format!(
        r#"{{"callAgentPath":"conversation/rosterUpdate/","callTag":"{tag}","body":{{"n":{n}}}}}"#
    )
}

#[test]
fn a_placed_calls_early_rosters_are_kept_newest_last_up_to_the_limit() {
    let mut slot = CallSlot::default();
    let t0 = Instant::now();
    // Untagged, or not a rosterUpdate: nothing to replay them to.
    slot.keep_early_roster(
        t0,
        r#"{"callAgentPath":"conversation/rosterUpdate/","body":{}}"#,
    );
    slot.keep_early_roster(
        t0,
        r#"{"callAgentPath":"call/mediaAnswer/","callTag":"t","body":{}}"#,
    );
    assert!(slot.early_rosters.is_empty());
    for n in 0..(EARLY_ROSTERS_KEPT as u32 + 2) {
        slot.keep_early_roster(t0, &roster("t", n));
    }
    // The newest EARLY_ROSTERS_KEPT, in the order they came.
    assert_eq!(slot.early_rosters.len(), EARLY_ROSTERS_KEPT);
    assert_eq!(slot.early_rosters[0].2, roster("t", 2));
    assert_eq!(
        slot.early_rosters.last().unwrap().2,
        roster("t", EARLY_ROSTERS_KEPT as u32 + 1)
    );
    assert!(slot.early_rosters.iter().all(|(_, tag, _)| tag == "t"));
    // One that comes later drops those past the age limit.
    let later = t0 + EARLY_ROSTER_MAX_AGE + Duration::from_secs(1);
    slot.keep_early_roster(later, &roster("u", 99));
    assert_eq!(slot.early_rosters.len(), 1);
    assert_eq!(slot.early_rosters[0].1, "u");
}

#[test]
fn the_joined_call_replays_only_its_own_early_rosters_still_fresh() {
    let t0 = Instant::now();
    let early = vec![
        (t0, "t".to_string(), roster("t", 1)),
        (t0, "other".to_string(), roster("other", 2)),
        (t0 + Duration::from_secs(5), "t".to_string(), roster("t", 3)),
    ];
    assert_eq!(
        early_rosters_for(early.clone(), "t", t0 + Duration::from_secs(10)),
        vec![roster("t", 1), roster("t", 3)]
    );
    // Past the age limit for the first, not the second.
    let now = t0 + EARLY_ROSTER_MAX_AGE + Duration::from_secs(1);
    assert_eq!(
        early_rosters_for(early.clone(), "t", now),
        vec![roster("t", 3)]
    );
    assert!(early_rosters_for(early, "none", t0).is_empty());
}

/// TASK-0876: a meeting's roster push watch. Pushes in time end it at
/// once; missing ones have the call's links registered again once (Teams'
/// UpdateConversationLinks) and the participant list read at once and every
/// ROSTER_REREAD until they come, or until the call goes, and never after.
#[tokio::test(start_paused = true)]
async fn a_roster_push_watch_reads_the_list_only_while_pushes_are_missing() {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
    let reads = AtomicU32::new(0);
    let counted = &reads;
    let read = || async move {
        counted.fetch_add(1, SeqCst);
    };
    let registered = AtomicU32::new(0);
    let again = &registered;
    let register = || async move {
        again.fetch_add(1, SeqCst);
    };
    // In time: nothing is read.
    assert_eq!(
        roster_push_watch(|| true, || true, register, read).await,
        PushWatchEnd::Pushed
    );
    assert_eq!(reads.load(SeqCst), 0);
    assert_eq!(registered.load(SeqCst), 0);
    // Missing for 25 s: read at 3, 13 and 23 s, then the pushes come.
    let start = tokio::time::Instant::now();
    let end = roster_push_watch(
        || start.elapsed() >= Duration::from_secs(25),
        || true,
        register,
        read,
    )
    .await;
    assert_eq!(end, PushWatchEnd::PushedLate(3));
    assert_eq!(reads.load(SeqCst), 3);
    assert_eq!(registered.load(SeqCst), 1, "registered again once only");
    assert!(start.elapsed() < Duration::from_secs(34));
    // The call goes while they're missing: no more reads.
    let gone = AtomicBool::new(false);
    let leaving = &gone;
    let end = roster_push_watch(
        || false,
        || !gone.load(SeqCst),
        register,
        || async move {
            leaving.store(true, SeqCst);
        },
    )
    .await;
    assert_eq!(end, PushWatchEnd::CallGone(1));
    // Gone before the wait is up: nothing is read or said.
    assert_eq!(
        roster_push_watch(|| false, || false, register, read).await,
        PushWatchEnd::CallGone(0)
    );
    assert_eq!(reads.load(SeqCst), 3);
    assert_eq!(registered.load(SeqCst), 2);
}

/// TASK-0876: each call's roster pushes are counted by its tag before the
/// event is routed (the preheat's and a held call's too), and a joined
/// meeting's are watched.
#[test]
fn roster_pushes_are_counted_per_call_and_a_meetings_are_watched() {
    let tag = "task-0876-test-tag";
    assert_eq!(roster_pushes_of(tag), 0);
    note_roster_push(tag);
    note_roster_push(tag);
    assert_eq!(roster_pushes_of(tag), 2);
    assert_eq!(roster_pushes_of("another-tag-0876"), 0);
    let src = include_str!("backend.rs");
    let event = &src[src.find("async fn on_call_event(").unwrap()..];
    let counted = event.find("note_roster_push(tag);").unwrap();
    assert!(counted < event.find("call_waiting::held_event(").unwrap());
    let seed = &src[src.find("fn seed_roster(").unwrap()..];
    let seed = &seed[..seed.find("\n}\n").unwrap()];
    assert!(seed.contains("watch_call_roster_pushes(qt, call_id, tag)"));
}

/// TASK-0876, Codex: a participant list read while pushes are missing is
/// dropped if a push came while it was being read (the push is newer).
#[test]
fn a_list_read_overtaken_by_a_push_is_dropped() {
    let src = include_str!("backend.rs");
    let reread = &src[src.find("async fn reread_call_roster(").unwrap()..];
    let reread = &reread[..reread.find("\n}\n").unwrap()];
    let noted = reread
        .find("let pushed_before = roster_pushes_of(&tag);")
        .unwrap();
    let asked = reread.find("request.await").unwrap();
    let dropped = reread
        .find("if roster_pushes_of(&tag) != pushed_before {")
        .unwrap();
    let applied = reread.find("this.as_mut().apply_roster(changes);").unwrap();
    assert!(noted < asked && asked < dropped && dropped < applied);
    // Its changes are noted for the join-time list still being asked for
    // (seed_roster's list_additions), before they're applied (Codex).
    let seeded = reread.find("note_live_roster(&changes);").unwrap();
    assert!(dropped < seeded && seeded < applied);
}
