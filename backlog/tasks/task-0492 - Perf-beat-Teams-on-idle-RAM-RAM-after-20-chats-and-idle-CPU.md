---
id: TASK-0492
title: 'Perf: beat Teams on idle RAM, RAM after 20 chats and idle CPU'
status: In Progress
assignee:
  - '@perf-agent'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-03T19:21:00Z'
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
