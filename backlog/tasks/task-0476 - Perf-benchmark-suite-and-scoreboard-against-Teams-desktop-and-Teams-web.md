---
id: TASK-0476
title: 'Perf: benchmark suite and scoreboard against Teams desktop and Teams web'
status: In Progress
assignee:
  - '@claude-perf-bench'
created_date: '2026-12-03T08:00:00Z'
updated_date: '2026-12-03T08:01:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy wants OST's performance to exceed the original Teams client wherever possible (Q28). Build the measuring stick: a repeatable benchmark suite (tools/perf/), a scoreboard (docs/perf/benchmarks.md) comparing OST with Teams desktop (Windows 11, testpc1) and Teams web (Chrome on linuxlt, same hardware as OST), an analysis of where OST loses and why, a CI regression guard with generous thresholds, and a backlog task for every metric OST loses. Built so far: --perf-test (TASK-0458, PerfTest.qml) times the chat list's first showing, three chat opens and a channel open; ost_net debug timing logs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Metrics defined precisely (start/stop points, cold vs warm, runs, median/p90) in docs/perf/benchmarks.md
- [ ] #2 tools/perf/ scripts rerun the OST, Teams desktop and Teams web measurements
- [ ] #3 Harness-only instrumentation added for the metrics --perf-test lacked, without changing behaviour
- [ ] #4 Scoreboard with OST, Teams desktop, Teams web, winner and gap, plus environment and machine load
- [ ] #5 Where-OST-loses analysis with log or profile evidence per loss
- [ ] #6 CI regression guard with generous thresholds runs in CI
- [ ] #7 A Perf: beat Teams on <metric> task for every loss
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define metrics (docs/perf/benchmarks.md Method)
2. Extend PerfTest.qml with --perf-suite steps (harness only) + --perf-startup for CI
3. tools/perf: ost_bench.sh (linuxlt/WSL), teams CDP bench (desktop via WebView2 CDP on testpc1, web via Chrome on linuxlt), resource sampling, summarize.py
4. Baseline runs (5x each), scoreboard, loss analysis
5. CI guard job
6. Loss tasks, PR
<!-- SECTION:PLAN:END -->
