---
id: TASK-0492
title: 'Perf: beat Teams on idle RAM, RAM after 20 chats and idle CPU'
status: In Progress
assignee:
  - '@perf-agent'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-03T20:06:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: idle_ram_mb 2542 MB, ram_20chats_mb 2558 MB, idle_cpu_pct 2.3%. Teams desktop: 734 MB, 1139 MB, 1.4%. Teams web: 1590 MB, 2131 MB, 2.8%.

Suspected cause: the ost-desktop process alone holds 2.41 GB PSS, 2.22 GB anonymous (smaps_rollup), right after start and still after 10 min idle; its ~19 QtWebEngine renderers add 9-14 MB each. Same root as the startup loss (TASK-0491): the whole Main.qml tree (712 top-level objects) and its JS heap exist whether used or not. Related: TASK-0486 (desktop leaks, polling, GUI-thread I/O) and TASK-0484 (lazy views).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 idle_ram_mb median below Teams desktop's on the same day's scoreboard
- [ ] #2 ram_20chats_mb median below Teams desktop's
- [ ] #3 idle_cpu_pct median at or below Teams desktop's
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-measure idle RAM, RAM after 20 chats and idle CPU (5 runs) for main and Teams desktop.
2. Break RAM down per process and by heap (smaps, heaptrack); idle CPU with perf and qmlprofiler.
3. Fix: lazy views (fewer QML objects), idle polling (account hub, harness pauses).
4. Re-measure; update docs/perf/benchmarks.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## Findings (2026-12-03 evening, linuxlt)
- Current main's idle RAM is far below the baseline's 2.5 GB already (#189, #190): a release harness build of 294dd1b9 holds ~790 MB PSS in ost-desktop and ~850 MB for the tree 75 s after start.
- smaps of ost-desktop: [heap] ~335 MB, anonymous mappings ~205 MB, the binary's pages ~110 MB, the V4 JS heap 45 MB. heaptrack (live at 150 s): QML object creation 278 MB, decoded pictures 114 MB, scene graph 26 MB, V4 9 MB.
- Idle CPU (qmlprofiler over 60 s of an idle window): PerfTest's 10 ms wait poll ran for the whole idle measurement (110 ms of JS a minute plus 100 wake-ups a second and the GC they cause), the account hub re-read every account's files every 5 s (77 ms a minute), Calendar's 30 s clock 19 ms. perf of the same window: V4 GC marking and JS lookups on top.
- Teams desktop's private working set on testpc1 swings 130-760 MB while idle (Windows trims it; private bytes stay 1.2-1.3 GB): the sample now records private bytes too.
<!-- SECTION:NOTES:END -->
