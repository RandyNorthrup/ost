---
id: TASK-0575
title: >-
  Perf: opening OST group test holds ~250 MB more than other chats, and it
  varies by launch
status: In Progress
assignee:
  - '@claude-task0575'
created_date: '2026-12-06T04:50:00Z'
updated_date: '2026-12-06T05:35:00Z'
labels:
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the 0.5.0 scoreboard follow-up (TASK-0560, 2026-12-06). RAM after 20 chats went from 584 MB PSS (morning of 2026-12-05, #253's build) to about 820 MB; #253's own build now measures the same as main (807 vs 814 MB median, alternating launches), so it isn't a code regression. Nearly all of it comes from opening the chat "OST group test" alone (801-826 MB PSS against 566-576 MB for the 18 perf chats or the 1:1): six glibc arena blocks of 39-64 MB, live memory (malloc_stats: a worker thread's arena 152 of 176 MB in use, the main arena 306 of 340 MB), not mapped pictures. The chat's cached content is unchanged since 2026-11-20 (100 messages: 18 cards, 4 Giphy GIFs and a sticker, 3 pictures, 2 link previews, 5 file cards). The morning's 584 MB can't be reproduced, and with the QML loaded from a folder the same chat measured 733-1001 MB across launches.

Repro: a release + test-harness build, `--perf-test --perf-stay --perf-suite=chats20 --perf-chats20=19:ef213c7c46cf4036b11608300e96fee4@thread.v2` as ost-test1, then mem_breakdown.py and `sudo gdb -p <pid> -batch -ex 'call (void)malloc_stats()'` 6 s after chats20_incomplete. A heaptrack recording of exactly this (killed with SIGKILL 6 s after the open) is the next step; heaptrack_print on it ran over 50 minutes on linuxlt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The allocation sites holding the extra ~250 MB after opening OST group test are identified (heaptrack or equivalent)
- [ ] #2 The cause of the launch-to-launch variation is known
- [ ] #3 The memory is reduced where it's waste, or the doc says why it's needed
<!-- AC:END -->
