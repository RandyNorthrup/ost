---
id: TASK-0493
title: 'Perf: beat Teams on opening a chat (1:1 and group)'
status: Done
assignee:
  - '@perfbeat'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-03T20:34:00Z'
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
- [x] #1 open_chat_1to1 and open_chat_group medians below the faster Teams client's on the same day's scoreboard
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-measure on current main (linuxlt OST + Teams web, testpc1 Teams desktop), 5 runs each, load recorded
2. Profile the critical path (ost_net/ost_perf request waterfall, qmlprofiler)
3. Fix what still loses; A/B interleaved against main on linuxlt
4. Behaviour harnesses (open-perf, keyed, post view, search) before/after
5. docs/perf/benchmarks.md
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-measured on main 1beddc40 (after #171, #182, #187, #189): 1:1 690 ms, group 757 ms (linuxlt, load 1.1-2.2), against Teams web 462/444 ms (linuxlt, load 1-2.3) and Teams desktop 626/551 ms (testpc1).
- Cause left: every first open of a session waits for the newest page (380-780 ms, 429s on threads/ requests, about 100 ms of event names). #182 keeps timelines only within a session.
- Fix: timeline_cache.rs keeps each conversation's newest 100 messages on disk:
  - per profile, owner-only and atomic, 64 conversations at most;
  - read only by the same owner and the exact build that wrote them;
  - cleared on every sign-out path, and a write started before a clear is refused.
  select_chat shows them at once and loads the page again. The scheduled messages (drafts) are asked for once the messages are in.
- After (A/B interleaved with main, load 1.1-2.6): 1:1 203 ms, group 165 ms. Loaded (2.3-8.6): 266/318 ms, against main's 811/825 ms.
- Harness checks gave the same results before and after: --open-perf with keyed and own (delegates kept, view kept, send/edit/delete, Last read line).

- Clean A/B (batch ab3, load 0.45-0.99, final build): 1:1 531 -> 272 ms, group 609 -> 119 ms.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
open_chat_1to1 takes 272 ms and open_chat_group 119 ms. These are medians of 5 cold launches on linuxlt at load 0.45-0.99, A/B with main's 531/609 ms. Teams web took 462/444 ms and Teams desktop 626/551 ms the same day.

Changes:
- Conversation timelines are kept on disk and shown on the first open of a session while the page loads again (desktop/src/timeline_cache.rs, select_chat).
- The scheduled-messages fetch is off the open's critical path.

Numbers and method: docs/perf/benchmarks.md; raw runs: docs/perf/results/2026-12-03-opens/.
<!-- SECTION:FINAL_SUMMARY:END -->
