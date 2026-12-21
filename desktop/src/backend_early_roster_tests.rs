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
