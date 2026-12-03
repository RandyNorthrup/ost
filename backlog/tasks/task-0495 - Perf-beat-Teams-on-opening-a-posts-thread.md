---
id: TASK-0495
title: 'Perf: beat Teams on opening a post''s thread'
status: To Do
assignee: []
created_date: '2026-12-03T12:07:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: open_thread 2.46 s (loaded). Teams web clean 0.39 s, Teams desktop 0.76 s.

Suspected cause: the thread view (PostThread -> backend open_thread_window) fetches the conversation's messages again (two …/messages and two drafts requests, 16 requests per open) although the post's 13 replies came with the channel page; show the loaded replies at once and refresh behind them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 open_thread median below the faster Teams client's on the same day's scoreboard
<!-- AC:END -->
