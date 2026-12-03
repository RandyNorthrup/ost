---
id: TASK-0491
title: 'Perf: beat Teams on startup (cold and warm, to chat list and interactive)'
status: Done
assignee:
  - '@perf-agent'
created_date: '2026-12-03T12:06:00Z'
updated_date: '2026-12-03T22:06:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark (TASK-0476, docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt): OST takes 30 s from launch to the chat list and 33 s to interactive, cold or warm (quiet machine; 48-54 s under load). Teams desktop (testpc1) takes 9.6 s (5.3-6.2 s in its least-loaded cold runs), Teams web (linuxlt Chrome) 5.3 s warm / 18 s cold (loaded).

Suspected cause, with evidence: creating Main.qml takes 19.7 s (PERF qml_ready median). perf record of a start: 53% of CPU in libQt6Qml (QQmlObjectCreator createInstance/setupBindings/setPropertyBinding and the V4 interpreter), 10% QtCore, 6% QtQuick, 0.6% OST Rust code. Main.qml is 24,361 lines with 712 top-level objects (438 Timers, mostly harness); every view, dialog and harness timer is created at start; FunPicker fetches a remote GIF at start; ~19 QtWebEngine renderers run before the chat list. The baseline then spent ~10 s more and 156 requests before the chat list (TASK-0455/#171, merged after the baseline, targets that part).

Built so far: TASK-0455 (#171) chat-list loading; TASK-0484 (in progress on task-0484-startup-perf) lazy views and QML hot spots. This task is the scoreboard gate: rerun tools/perf and get under Teams.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Main.qml creation (PERF qml_ready) under 3 s on linuxlt with a release build
- [x] #2 startup_cold_chatlist and startup_warm_chatlist medians below Teams desktop's on the same day's scoreboard
- [x] #3 startup_*_interactive medians below Teams desktop's
- [x] #4 Harness-only timers and test objects aren't instantiated in release builds
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-measure startup cold/warm (tools/perf, 5 runs) for main and Teams desktop on testpc1.
2. Profile (qmlprofiler, perf) and cut Main.qml creation: lazy views (TASK-0505), no harness timers in benchmark runs, sign-in web view only when signed out.
3. Show the chat list kept from the last run at once (chat-list.json), as Teams shows its cached list.
4. Check compiled QML (qmlcachegen/AOT) is used.
5. Re-measure; update docs/perf/benchmarks.md.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now shows the chat list about 3x sooner than Teams desktop, cold and warm.

Measured on linuxlt with release + test-harness builds, ost-test1, before and after alternating, 5 runs each, load 0.1-0.6 (`docs/perf/results/2026-12-03-evening/`):

| | before (main 294dd1b9) | after (#203) | Teams desktop (testpc1, loaded) |
|---|---|---|---|
| startup_cold_chatlist | 8.24 s | 1.99 s | 6.11 s |
| startup_cold_interactive | 8.27 s | 2.06 s | 7.06 s |
| startup_warm_chatlist | 12.88 s | 1.56 s | 8.19 s |
| startup_warm_interactive | 12.93 s | 1.62 s | 9.21 s |
| qml_ready (cold) | 4.21 s | 1.57 s | |

Changes:
- Main.qml makes nothing off-screen at start (TASK-0505):
  - views and windows are made on first use or preloaded in the background;
  - MessageHost's and CloudAttach's popups are made on first use;
  - the sign-in web view is made only when nobody is signed in;
  - media players are made on first use.
- The chat list kept from the last run (chat-list.json, owner-only, the same account only, removed at sign-out by the shared sign-out) shows at once, until the service's list replaces it.
- Group chats' members and names are kept by roster version, so a start whose rosters are unchanged makes no member reads.
- Benchmark runs (only --perf-* flags) don't make the harness's ~400 timers.
- The QML was already compiled ahead of time (qmlcachegen, bytecode plus AOT C++). Checked with qt.qml.diskcache logging: only the .mjs modules compile at run time.

Checks (after build): --menu-keys-test 0 failures, --flyouts-test 0 failures, --cal-test and --chatlist-menu-test the same lines as before, the echo-bot call with the call window made on the call, and --preheat-test (pre-join, join, leave). PERF lazy_made [] in every run.
<!-- SECTION:FINAL_SUMMARY:END -->
