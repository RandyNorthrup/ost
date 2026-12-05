---
id: TASK-0498
title: 'Perf: beat Teams on joining a meeting'
status: Done
assignee:
  - '@perf-calls'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-05T00:02:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: join_meeting 4.07 s from Join now to connected (loaded). Teams desktop 1.56 s, Teams web clean 3.22 s.

Evidence so far: 27 requests between Join now and connected, including several flightproxy userstore lookups (~220 ms each) and an Outlook token mint (211 ms), on top of the media setup. Not profiled beyond the request log: start with RUST_LOG=…,teams_cli::calling=debug and tools/perf/explain.py on a --perf-suite=join run. #178 TASK-0473 touches this path.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 join_meeting median below Teams desktop's on the same day's scoreboard
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Join now on a preheated meeting: list what runs between Join now and connected.
2. Send the endpoint metadata after the join without waiting for it; fetch participants after the call is shown connected.
3. Same-day A/B on linuxlt against Teams desktop on testpc1.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Join now on a preheated meeting: pick_prejoin_preheat, the endpoint state POST (0.22 s), then the endpoint metadata PUT and getAllParticipants were awaited before the meeting showed. Both now go on after it.
- Same day, linuxlt, 5 alternating cold launches each (pre-join open 8 s first): join_meeting 835 ms -> 608 ms (p90 1.04 s), against Teams desktop 1.80 s (p90 4.63 s). The 2026-12-03 baseline's 4.07 s was taken at load 7-19.
- The harness's join after a test call was refused on main (callState stayed "ended" while the test report was up): fixed in PerfTest.endCall. The join rows were measured in launches without a call.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Join now on a meeting connects in 608 ms (835 ms on the same day's main), against Teams desktop 26334's 1.80 s.

Changes: after the preheated call's endpoint-state POST, the endpoint metadata PUT is sent without waiting for it, and getAllParticipants is asked for once the meeting shows (OutgoingCall::participants_request, applied only while it's the same call). The perf harness closes a test call's report before the next step, and a meeting step schedules the benchmark meeting.

Tests: the preheated-join test checks the metadata still follows the join; participants_request is tested.

Measured: docs/perf/benchmarks.md, rerun of 2026-12-04.
<!-- SECTION:FINAL_SUMMARY:END -->
