---
id: TASK-1136
title: >-
  Test tools run the shipped QML (no QML_DISABLE_DISK_CACHE), and a QML test
  whose component does not load fails at once
status: In Progress
assignee:
  - '@test-infra-agent'
created_date: '2026-12-25T04:52:00Z'
updated_date: '2026-12-25T22:32:00Z'
labels:
  - testing
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Our rule: tests run what ships. QML_DISABLE_DISK_CACHE=1 makes Qt compile every QML file at run time instead of using the disk cache the app uses, so the tests ran something other than the shipped app. It was still set in tools/ci/qml-tests.sh, tools/coverage/flows/run.py, tools/testinfra/overlap/overlap-sweep.sh and tools/testinfra/overlap/translucency-sweep.sh (desktop/src/main.rs sets it only when OST cannot make its own private cache folder; that stays). Separately, a harness or glue test whose QML component does not load ran on until its time limit (120 s in CI) instead of failing at once with Qt's own error text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 qml-tests.sh, flows/run.py, overlap-sweep.sh and translucency-sweep.sh no longer set QML_DISABLE_DISK_CACHE (or keep it with a one-line reason, or use a fresh cache folder of their own); one run of each before and after gives the same results, with both times noted
- [x] #2 A test-harness run whose top-level QML (--glue-test, --net-guard-test, --video-item-test, Main.qml) does not load exits non-zero at once with Qt's error text, not at its time limit
- [x] #3 A harness run whose own mode file (HarnessMode_*.qml for its flag) does not load exits non-zero (7, load failed) at once, naming the file with Qt's error
- [x] #4 Red drill: a deliberately broken import fails at once with its message in qml-tests.sh, --glue-test and a harness mode, and passes again when put back
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find each QML_DISABLE_DISK_CACHE in the test tools and why it was there; desktop/src/main.rs (no private cache folder) stays.
2. qml-tests.sh and the two sweeps: a new cache folder of the run's own (QML_DISK_CACHE_PATH, removed at the end); flows/run.py: OST's own folder under each flow's new XDG_CACHE_HOME.
3. Before/after: qml-tests.sh locally (nice 19, ABAB, timed); flows in the PR's CI against main's last run; the sweeps on a booked box.
4. Load failures: QQmlApplicationEngine::objectCreationFailed quits a test-harness run with 7 (native.cpp + main.rs); HarnessTimers.loadModes quits with 7 when the run's own mode file fails.
5. Red drills: broken imports in a QML test, glue_test.qml and a mode file; put back, green again.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#989): the test tools (qml-tests.sh, flows/run.py, overlap-sweep.sh, translucency-sweep.sh) run with the QML disk cache on, each in a cache folder of its own; a top-level QML or a harness mode file that doesn't load exits 7 at once; `--harness-modes-check` exits 1 on a broken mode file, and CI's step breaks one in a copy and wants that.

Proofs (2026-12-25, in #989's body):
- AC #2: Main.qml broken (OST_QML_DIR): exit 7 in 248 ms; glue_test.qml's import broken: exit 7 in 206 ms; both 0 again when put back (MacBook VM and winpc, offscreen).
- AC #3: the banner mode file broken, from OST_QML_DIR and built in: exit 7, the file named with Qt's error (built in: 1.5 s); `--harness-modes-check` with a broken mode file: exit 1, "HARNESS-MODES FAILED 445/446 HarnessMode_notif_banner_test.qml"; put back: 0, "HARNESS-MODES ok 446/446".
- AC #4: a broken import in qml-tests.sh: exit 1 in 230 ms (a missing type: 207 ms; Avatar.qml broken: 297 ms), green again when put back; glue_test.qml and a mode file as in #2 and #3. Each drill's files read back by sha256.
- AC #1, partly: qml-tests.sh before/after: 115 files all pass both, the 733 per-function lines the same (231 s -> 136 s). Overlap sweep (linuxlt, headless sway, ost-test3, 2026-12-25 18:03): main and branch 18 rows each, the summaries the same row for row. Translucency sweep (18:34): both cut at the time limit; 145 of ~171 light scans per tree compared by name, the verdict the same in 141; the 4 others and 3 extra branch scans come from main's lost reactions close (2.0 s uncached first open); every other difference is live account state (activity badge, presence, loaded history) or QML's generated type names.

AC #1 stays open until both translucency sweeps have run to the end (booked 2026-12-26 06:00 UTC: all of test3's chats marked read first, main light, branch light, main dark, branch dark, compared by verdict per scan with each remaining difference named).
<!-- SECTION:NOTES:END -->
