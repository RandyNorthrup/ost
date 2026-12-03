---
id: TASK-0495
title: 'Perf: beat Teams on opening a post''s thread'
status: Done
assignee:
  - '@perfbeat'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-03T20:34:00Z'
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
- [x] #1 open_thread median below the faster Teams client's on the same day's scoreboard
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
- Re-measured on main 1beddc40: open_thread 1.44 s (load 1.1-2.2), against Teams desktop 394 ms and Teams web 449 ms.
- Cause: the post view waited for load_thread, which made three rounds: the replies, then rc metadata and pins, then pictures one at a time. The 13 replies had already come with the channel page.
- Fix:
  - open_thread_window seeds the thread from the channel's loaded post and replies (else from the thread kept on disk) and loads it again behind them;
  - load_thread makes one round and localizes 8 messages at a time;
  - threads are kept on disk too.
- After: 339 ms (A/B, load 1.1-2.6); 732 ms at load 2.3-8.6, against main's 1.28 s. Under load most of the open is PostThread's own QML creation (about 280 ms unloaded).
- --post-view-test gave the same results before and after.

- Clean A/B (batch ab3, load 0.45-0.99, final build): 1.25 s -> 333 ms.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
open_thread takes 333 ms. This is the median of 5 cold launches on linuxlt at load 0.45-0.99, A/B with main's 1.25 s. Teams desktop took 394 ms and Teams web 449 ms the same day.

Changes:
- A post's thread shows the replies already loaded with the channel (or kept on disk, its post always kept) at once.
- The thread loads in one request round.

Left: PostThread creates its compose box and menus eagerly (about 280 ms of QML). Under heavy load that is most of the open.
<!-- SECTION:FINAL_SUMMARY:END -->
