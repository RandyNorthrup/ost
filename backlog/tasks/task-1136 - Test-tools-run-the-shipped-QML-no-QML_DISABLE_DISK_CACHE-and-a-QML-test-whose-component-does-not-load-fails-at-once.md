---
id: TASK-1136
title: >-
  Test tools run the shipped QML (no QML_DISABLE_DISK_CACHE), and a QML test
  whose component does not load fails at once
status: In Progress
assignee:
  - '@test-infra'
created_date: '2026-12-25T04:52:00Z'
updated_date: '2026-12-25T08:51:00Z'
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
- [ ] #2 A test-harness run whose top-level QML (--glue-test, --net-guard-test, --video-item-test, Main.qml) does not load exits non-zero at once with Qt's error text, not at its time limit
- [ ] #3 A harness run whose own mode file (HarnessMode_*.qml for its flag) does not load exits non-zero (7, load failed) at once, naming the file with Qt's error
- [ ] #4 Red drill: a deliberately broken import fails at once with its message in qml-tests.sh, --glue-test and a harness mode, and passes again when put back
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find each QML_DISABLE_DISK_CACHE in the test tools and why it was there; desktop/src/main.rs (no private cache folder) stays.
2. qml-tests.sh and the two sweeps: a new cache folder of the run's own (QML_DISK_CACHE_PATH, removed at the end); flows/run.py: OST's own folder under each flow's new XDG_CACHE_HOME.
3. Before/after: qml-tests.sh locally (nice 19, ABAB, timed); flows in the PR's CI against main's last run; the sweeps on a booked box.
4. Load failures: QQmlApplicationEngine::objectCreationFailed quits a test-harness run with 7 (native.cpp + main.rs); HarnessTimers.loadModes quits with 7 when the run's own mode file fails.
5. Red drills: broken imports in a QML test, glue_test.qml and a mode file; put back, green again.
<!-- SECTION:PLAN:END -->
