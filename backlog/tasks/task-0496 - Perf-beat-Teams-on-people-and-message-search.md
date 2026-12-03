---
id: TASK-0496
title: 'Perf: beat Teams on people and message search'
status: To Do
assignee: []
created_date: '2026-12-03T12:07:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: search_people 847 ms (p90 2.19 s), search_messages 765 ms (loaded). Teams web clean: 460 ms and 661 ms; Teams desktop 517 ms and 868 ms.

Suspected cause: the first search of a session opens two new TCP+TLS connections (about 1.2 s each) and mints the substrate.office.com and Yammer tokens on the keypress path; Teams has them warm. Pre-warm the search connection and tokens (as Teams does when the search box gets focus) and keep them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 search_people and search_messages medians below the faster Teams client's on the same day's scoreboard
- [ ] #2 The first search of a session opens no new connection and mints no token on the keypress path
<!-- AC:END -->
