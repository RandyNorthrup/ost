---
id: TASK-0476
title: 'Perf: benchmark suite and scoreboard against Teams desktop and Teams web'
status: Done
assignee:
  - '@claude-perf-bench'
created_date: '2026-12-03T08:00:00Z'
updated_date: '2026-12-03T12:56:00Z'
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
- [x] #1 Metrics defined precisely (start/stop points, cold vs warm, runs, median/p90) in docs/perf/benchmarks.md
- [x] #2 tools/perf/ scripts rerun the OST, Teams desktop and Teams web measurements
- [x] #3 Harness-only instrumentation added for the metrics --perf-test lacked, without changing behaviour
- [x] #4 Scoreboard with OST, Teams desktop, Teams web, winner and gap, plus environment and machine load
- [x] #5 Where-OST-loses analysis with log or profile evidence per loss
- [x] #6 CI regression guard with generous thresholds runs in CI
- [x] #7 A Perf: beat Teams on <metric> task for every loss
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PerfTest.qml: --perf-suite steps (scroll, chats, older, send, receive, teams, channel, thread, search, calendar, onedrive, seed300/unseed300, join, call, chats20, idle, unmeeting), --perf-startup for CI; frame-presented waits with a 250 ms fallback for unexposed windows. Main.qml: kOneDrive, kPreJoin aliases (harness access only).
- tools/perf: ost_bench.py (runs + /proc RAM/CPU), teams_cdp.mjs + teams_web.sh + teams_desktop.sh/.ps1 (Teams via DevTools), summarize.py (scoreboard, clean runs first), explain.py (requests per measurement), ping.sh (receive sender), ci_guard.sh, targets.json.
- Baseline 2026-12-03 in docs/perf/benchmarks.md + docs/perf/results/2026-12-03. Neither machine met the load rule all day (linuxlt 4-19, testpc1 23-100% CPU); loaded cells are marked.
- OST wins: chat-list scroll, send to delivered, calendar week, download/install size. Loses: startup (QML creation 19.7 s; perf: 53% libQt6Qml), RAM (2.4 GB main process), chat/channel/thread open, search, call connect (waits 8 s on the invite POST), join, OneDrive. Tasks TASK-0491..0499.
- Not done: OST under WSL on testpc1 (testpc1 building all day); Teams receive latency; scrollback_200 (no 200-message chat).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Benchmark suite and the first scoreboard comparing OST with Teams desktop (Windows 11, testpc1) and Teams web (Chrome on linuxlt, OST's hardware), plus a CI startup guard (PR #186).

- docs/perf/benchmarks.md: metric definitions (start and stop, cold and warm, 5+ runs, median and p90), the scoreboard (raw runs in docs/perf/results/2026-12-03), the environment and per-run load, where OST wins, and where it loses and why, with evidence.
- PerfTest.qml (harness only): --perf-suite steps for every metric, setup and cleanup steps, and --perf-startup.
- tools/perf: ost_bench.py, teams_cdp.mjs + teams_web.sh + teams_desktop.sh/.ps1, summarize.py, explain.py, ping.sh, ci_guard.sh.
- CI: "Startup performance guard" in Build and test. CI measured 23.3 s to Main.qml; the limits are 60 s and 65 s.
- OST wins: chat-list scroll (17 ms frames, 1.7% jank, against 26 ms and 56%), send to delivered (0.62 s against 1.07 s), calendar week (0.17 s against 0.26 s), size (45 MB .deb against a 274 MB MSIX).
- OST loses: startup (30 s against 5-10 s; QML creation alone is 19.7 s), RAM (2.5 GB against 0.73 GB), chat open (1.4/1.8 s against 0.53/0.64 s), channel (3.0 s against 0.34 s), thread (2.5 s against 0.39 s), search, echo-bot call (15 s against 6 s; it waits 8 s on the invite POST), join (4.1 s against 1.6 s), OneDrive (1.7/2.6 s against 0.52/0.63 s). Tasks: TASK-0491..0499.
- Caveats: both machines were loaded all day (marked per cell). OST under WSL on testpc1 and Teams' receive latency were not measured. The startup, open and OneDrive rows need a rerun after #171, #182, TASK-0470 and #173.
<!-- SECTION:FINAL_SUMMARY:END -->
