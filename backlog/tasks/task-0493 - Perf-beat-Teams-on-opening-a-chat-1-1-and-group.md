---
id: TASK-0493
title: 'Perf: beat Teams on opening a chat (1:1 and group)'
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
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: open_chat_1to1 1.39 s, open_chat_group 1.79 s (loaded runs). Teams web clean: 0.53 s and 0.64 s; Teams desktop 0.63 s and 1.02 s.

Suspected cause (ost_net log, tools/perf/explain.py): each open has users/ME/drafts (380-640 ms), the newest page of 200 messages (api::messages::PAGE_SIZE = 200; 210 ms-1 s), threads/…, consumptionhorizons and rcmetadata (404) on its path, then parses and builds 200 messages. Built so far: #182 TASK-0457 (open) makes one request round per open; rerun the rows after it merges and keep going if OST still loses.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 open_chat_1to1 and open_chat_group medians below the faster Teams client's on the same day's scoreboard
<!-- AC:END -->
