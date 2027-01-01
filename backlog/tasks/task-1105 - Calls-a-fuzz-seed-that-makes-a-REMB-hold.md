---
id: TASK-1105
title: 'Calls: a fuzz seed that makes a REMB hold'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T15:15:00Z'
updated_date: '2026-12-27T02:05:00Z'
labels:
  - calls
  - fuzzing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After #860 and the REMB rule on top of it are on main. The remb fuzz target asserts that a REMB that holds (SendSide::remb_holds: it bounds the estimate, hasn't risen for 3 s, and we send at least 0.8 of it) leaves the estimate within 80 kbit/s to 4 Mbit/s. Its seeds advance the clock 300 ms a packet with few packets, so the replay very likely never reaches a REMB that holds; that branch is covered by the unit tests only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A seed (written by fuzz/tests/write_seeds.rs) that sends media and REMBs long enough for a REMB to hold, and a check that the replay reaches remb_holds() true at least once
- [x] #2 A drill that breaks the bound shows the replay red on that seed
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Let the remb target send media all along, by its first byte. 2. A seed for each bound of the estimate. 3. The replay checks that both reach a REMB that holds. 4. Each bound taken out.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1: fuzz/tests/write_seeds.rs writes two seeds, builder-remb-holds-low (50 kbit/s) and builder-remb-holds-high (6 Mbit/s): 16 equal REMBs 300 ms apart with media going out all along, which the target takes from the upper six bits of its first byte. The other remb seeds have 0 there and run as before. the_remb_seeds_that_hold_reach_a_remb_that_holds (fuzz/tests/replay.rs) wants SendSide::remb_holds true for each of the two; without the media it names both ("no REMB holds in").

#2: in src/calling/send_bwe.rs, the lower bound out of the estimate's clamp: the replay fails on builder-remb-holds-low only ("50000"); the upper bound out: on builder-remb-holds-high only ("6000000").

Run in a container set up as CI's (2026-12-27): the replay 3 of 3 with the video feature, the remb seeds written again are byte for byte the same, and the largest input the target takes (256 packets with 126 media packets after each) adds about 20 ms to the replay.

Not run: libFuzzer itself. cargo clippy isn't clean for fuzz/, which CI doesn't check; whether main has the same findings isn't compared yet.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The fuzz replay reaches the send-side estimator's held REMBs: two seeds, one under and one over its range, and a check that they get there.
<!-- SECTION:FINAL_SUMMARY:END -->
