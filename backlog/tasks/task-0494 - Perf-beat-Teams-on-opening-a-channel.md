---
id: TASK-0494
title: 'Perf: beat Teams on opening a channel'
status: To Do
assignee: []
created_date: '2026-12-03T12:07:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: open_channel 3.00 s (loaded). Teams web clean 0.34 s, Teams desktop 0.41 s.

Suspected cause: 10-16 requests per open summing 2.6-6.3 s, with graph …/teams/… (0.6-1.6 s), users/ME/drafts (0.4-1.1 s), the channel's messages (0.4-0.8 s) and threads/… on the path, then the posts layout builds every post with its replies. #182 TASK-0457 touches the request rounds.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 open_channel median below the faster Teams client's on the same day's scoreboard
<!-- AC:END -->
