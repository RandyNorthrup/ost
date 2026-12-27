---
id: TASK-1066
title: >-
  Calls: each transport-wide feedback report counts a packet once; the send
  estimator keeps a bounded window
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-24T05:44:00Z'
updated_date: '2026-12-26T22:54:00Z'
labels:
  - calls
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On main since 725485bb3 (2026-12-15, transport-wide congestion control in 1:1 calls), the send-side estimator takes transport-wide feedback from the other person in a 1:1 call. Every packet a report says arrived went into the estimator window, and that window was pruned only by the arrival times the report gives. A peer repeating its reports on recent packets, with no time passing between the arrivals, made the window grow for as long as the call lasted. Repeats also counted those packets twice in the throughput and the loss.

No released version is affected: up to 0.6.4, and on 0.6.5 base 14861816f, the estimator takes feedback only in meetings, from the meeting media server.

Blocks the feature release.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each transport-wide sequence counts once: for its arrival, and for its loss at its first report
- [x] #2 The estimator window also drops what was sent longer ago than the send history is kept (our own clock), so it stays bounded by what we send in that time
- [x] #3 Tests: 10,000 repeats of one report leave the window, the loss count and the estimate as after the first; a packet reported lost, then arrived, counts its arrival once; arrivals running backwards for 60 s of sending keep the window bounded. Each red-drilled
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A sequence counts for its arrival once, and for its loss at the first report that covers it.
2. The acknowledged window is pruned by our own clock too, by the send history's length.
3. A test for each, and each fix taken out once to see its test fail at its own assertion.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The code came to main with PR #923 (merged 2026-12-24): d156bba1f, 44a6d6084 and 555b7dcea. Lines below are main 07b85002e.

- #1: src/calling/send_bwe.rs counts an arrival only for a packet not acknowledged yet, and takes a packet off the not yet reported ones at its first report, which is where its loss counts.
- #2: the acknowledged window also drops what was sent more than HISTORY (5 s) ago by our own clock.
- #3: src/calling/send_bwe_more_tests.rs: a_report_repeated_counts_each_packet_once (one report, then 10,000 repeats: window 4, loss 4 of 4 and the estimate stay), a_packet_reported_lost_then_arrived_counts_once, arrivals_running_backwards_keep_the_window_bounded (60 s of sending: 501 entries).

Red drills on main 07b85002e, 2026-12-26, with the failing lines written down before the runs. Unchanged (run 52018021688): 55 passed, 0 failed.
- The arrival guard out (run 52018028832): a_report_repeated… fails at :224 (left Some(600000.0), right None), a_packet_reported_lost… at :255 (left 6, right 4).
- The own-clock pruning out (the same run): arrivals_running_backwards… fails at :278 (left 6000, right 501).
- The first-report removal out (run 52018035682): a_report_repeated… fails at :227 (left (39984, 39984), right (4, 4)), a_packet_reported_lost… at :256 (left (6, 8), right (2, 4)), reports_claiming_more_than_was_sent_cost_no_work at :314 (left 6000, right 100).
Nothing else in calling::send_bwe failed in either run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The send-side estimator counts each transport-wide sequence once, and its window stays bounded by what we send in 5 s.

- A packet's arrival counts once however often it is reported; its loss counts at the first report that covers it.
- The acknowledged window is pruned by our own clock as well as by the arrival times the report gives.
- A report is read only up to what was sent.

Merged with PR #923. Tests: three in src/calling/send_bwe_more_tests.rs, each red with its fix taken out (runs 52018028832 and 52018035682).
<!-- SECTION:FINAL_SUMMARY:END -->
