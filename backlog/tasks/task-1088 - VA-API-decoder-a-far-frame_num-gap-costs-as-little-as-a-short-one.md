---
id: TASK-1088
title: 'VA-API decoder: a far frame_num gap costs as little as a short one'
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-24T09:41:00Z'
updated_date: '2026-12-26T23:37:00Z'
labels:
  - calls
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The GPU H.264 decoder (main only, not in a release) fills a gap in frame_num by stepping through every skipped frame_num, up to 65,535 per picture, though only the last num_ref_frames become pictures. A peer that jumps far on every picture makes each one cost that many steps.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A gap in frame_num costs at most num_ref_frames steps, however far it jumps
- [x] #2 The order counts after a gap are the same as when each skipped frame_num went by
- [x] #3 Tests count the steps and use no wall-clock time
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Skip the frame_nums that can't stay references in one step (the previous frame_num becomes the last of them, FrameNumOffset grows by MaxFrameNum at each wrap, as stepping did), then step only through the last num_ref_frames; tests count the steps.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence (62ae9c8f8: 5ed2208cc rebased onto 07b85002e, range-diff "="; nothing on main has touched vaapi_h264_dec.rs or its tests since the old base):
- #1: a_far_jump_in_frame_num_makes_only_the_references_kept (vaapi_h264_dec_tests.rs) counts the steps of a far jump: at most num_ref_frames. Drill g1 (the one-step skip taken out: `skip = ... * 0`) is RED only at it (run 52018559420: 56 passed, 1 failed).
- #2: skipped_frame_nums_count_as_if_each_went_by compares the one-step skip with stepping through for every edge (first and previous frame_num at 0, the middle and the end; runs that wrap and don't). Drill g2 (the wrap not counted: `if false && first != 0 ...`) is RED only at it (run 52021611719: 56 passed, 1 failed).
- #3: both tests count steps (a cfg(test) counter in the stepping loop); neither reads a clock.
- Base: CI's Build and test job step by step (ghbuild app-steps), 22 steps, 0 failed (run 52018527132), and clippy (run 52018539773), both on a tree of this commit plus an unrelated voice isolation cfg commit (its own PR; the two touch disjoint files).
- Not tried live: no Teams peer jumps frame_num that far; the tests build the gaps.
- No changelog fragment: the GPU decoder is on main only, not in a release yet.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A frame_num gap in the VA-API decoder now costs at most num_ref_frames steps, however far it jumps: the frame_nums that can't stay references are passed in one step, with the order counts as stepping through them gave. Counted-step tests and two red drills cover it.
<!-- SECTION:FINAL_SUMMARY:END -->
