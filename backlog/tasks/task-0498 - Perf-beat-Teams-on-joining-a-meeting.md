---
id: TASK-0498
title: 'Perf: beat Teams on joining a meeting'
status: In Progress
assignee:
  - '@perf-calls'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-04T23:10:00Z'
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
- [ ] #1 join_meeting median below Teams desktop's on the same day's scoreboard
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Join now on a preheated meeting: list what runs between Join now and connected.
2. Send the endpoint metadata after the join without waiting for it; fetch participants after the call is shown connected.
3. Same-day A/B on linuxlt against Teams desktop on testpc1.
<!-- SECTION:PLAN:END -->
