---
id: TASK-0515
title: 'Message rows cheaper to make: 10-25 ms per message delegate'
status: In Progress
assignee:
  - '@rowmem-agent'
created_date: '2026-12-03T20:41:00Z'
updated_date: '2026-12-04T00:53:00Z'
labels:
  - perf
  - desktop
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Left from TASK-0505 (whose acceptance criteria covered the lazy views, popups and kept chat names). A conversation's message delegate costs about 10-25 ms to make on linuxlt (TASK-0484's ost_perf numbers, debug build at load ~14), and a chat switch makes 5-15 of them. Built so far: TASK-0484 kept delegates across updates and made avatar parts lazy; TASK-0505 made MessageHost's popups lazy (one per conversation, not per row).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Making a message row costs under 5 ms on linuxlt (release build), measured with RUST_LOG=ost_perf=debug over 50 switches
- [ ] #2 A chat switch's first frame with its rows comes at least 30% sooner than before, same machine and load
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure first: PerfTest steps `switches` (50 chat switches; ost_perf "delegates made for the rows" per row) and `convscroll` (frame times scrolling a long chat); qmlprofiler of 20 switches (tools/perf/qtd_summary.py).
2. Make each row cost what it shows: every part that few rows show (Last read line, control-row text, avatar, status and translation bits, quote, agent actions and statements, see-more, cards, pictures, files, reactions, selection layer, thread line, badges, failed-send buttons) made by a Loader only when shown; MessageStatusIcons' tooltips on hover; one shared Undo metrics.
3. Check behaviour: pixel compare of chats (light/dark), conversation, keyed-update, scrolling and calendar harnesses.
4. Re-measure with release builds on linuxlt and record the numbers.
<!-- SECTION:PLAN:END -->
