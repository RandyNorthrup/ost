---
id: TASK-1136
title: >-
  Test tools run the shipped QML (no QML_DISABLE_DISK_CACHE), and a QML test
  whose component does not load fails at once
status: To Do
assignee:
  - '@test-infra'
created_date: '2026-12-25T04:52:00Z'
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
- [ ] #3 A harness run whose own mode file (HarnessMode_*.qml for its flag) does not load exits 1 at once, naming the file with Qt's error
- [ ] #4 Red drill: a deliberately broken import fails at once with its message in qml-tests.sh, --glue-test and a harness mode, and passes again when put back
<!-- AC:END -->
