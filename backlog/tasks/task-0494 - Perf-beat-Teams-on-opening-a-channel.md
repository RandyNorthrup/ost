---
id: TASK-0494
title: 'Perf: beat Teams on opening a channel'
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
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: open_channel 3.00 s (loaded). Teams web clean 0.34 s, Teams desktop 0.41 s.

Suspected cause: 10-16 requests per open summing 2.6-6.3 s, with graph …/teams/… (0.6-1.6 s), users/ME/drafts (0.4-1.1 s), the channel's messages (0.4-0.8 s) and threads/… on the path, then the posts layout builds every post with its replies. #182 TASK-0457 touches the request rounds.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 open_channel median below the faster Teams client's on the same day's scoreboard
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
- Re-measured on main 1beddc40: open_channel 1.07 s (load 1.1-2.2), against Teams desktop 368 ms and Teams web 395 ms.
- Causes (ost_perf and qmlprofiler):
  - the channel page request (450-780 ms) on every first open;
  - Conversation's hidden chat ListView ran annotate() and made 18 delegates for a posts channel (about 180 ms);
  - ThreadsPane worked out thread starters for every conversation (about 50 ms).
- Fix: the disk timeline cache (TASK-0493); listRows empty for a posts channel (ChannelPosts draws it); ThreadsPane.threads only for a Threads channel.
- After: 234 ms (A/B, load 1.1-2.6); 510 ms at load 2.3-8.6, against main's 1.05 s.
- The post view harness gave the same results before and after.

- Clean A/B (batch ab3, load 0.45-0.99, final build): 962 -> 206 ms.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
open_channel takes 206 ms. This is the median of 5 cold launches on linuxlt at load 0.45-0.99, A/B with main's 962 ms. Teams desktop took 368 ms and Teams web 395 ms the same day.

Changes:
- The channel's kept timeline shows at once.
- The hidden chat list no longer builds rows for a posts channel.
- The Threads pane works out thread starters only in a Threads channel.
<!-- SECTION:FINAL_SUMMARY:END -->
