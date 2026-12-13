---
id: TASK-0771
title: 'CI: run the QML unit tests (qmltestrunner, offscreen) on every pull request'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-13T16:34:00Z'
updated_date: '2026-12-13T16:42:00Z'
labels:
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
QML has no unit tests in CI: nothing runs qmltestrunner, and main has no tst_*.qml yet (outside PR #498 adds desktop/tests/tst_avatar.qml). The *Test.qml files that import QtTest (KeysTest, ChatKeysTest, FlyoutsTest...) are test-harness drivers inside the app, not qmltestrunner tests. Add a qmltestrunner step to an existing CI job (no new job: the Actions queue is backlogged), offscreen, with the Qt the job already installs, running every tst_*.qml in the repository; it fails when a test fails and when no test is found, so it cannot silently test nothing. Add a first test for a QML component whose logic matters: ListKeys.qml, the Teams list keyboard shared by Activity, @mentions, Drafts and the quick views.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A step in an existing ci.yml job runs every tst_*.qml in the repository with qmltestrunner, offscreen (QT_QPA_PLATFORM=offscreen), with the Qt the job already installs; no new job
- [x] #2 The step fails CI when a QML test fails, and when no tst_*.qml is found or a file runs no test function
- [x] #3 The step runs whenever QML or the QML tests change (the Changed files filter counts them as code)
- [x] #4 desktop/tests/tst_list_keys.qml tests ListKeys.qml through real key events on a ListView (Up/Down, Home/End, Enter/Space, Enter to open, the focus ring only while keyboard-navigating with focus, modifier keys left alone, a click) and fails when that behaviour breaks
- [x] #5 CONTRIBUTING.md (test commands and CI table) and docs/testing say how the QML tests run in CI and how to run them locally
- [ ] #6 The CI time the step adds is measured and stated in the pull request
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find every tst_*.qml and run it (none on main; only outside PR #498 adds one).
2. tools/ci/qml-tests.sh: find every tst_*.qml, run each under qmltestrunner offscreen (software renderer, no disk cache, 120 s limit); fail on a failure, a load error, a skip, a file that runs no test function, and no tests at all.
3. A step in the Lint job (Ubuntu 26.04 Qt already installed; the job ends ~20 min before the critical path) plus qml6-module-qttest on its apt line.
4. desktop/tests/tst_list_keys.qml for ListKeys.qml, wired as the views wire it; red drills on ListKeys.
5. Docs: docs/testing/qml-tests.md, CONTRIBUTING.md (commands, CI table, review list), Justfile test/test-qml, CHANGELOG.
6. Measure the step in CI and put it in the PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Main had no tst_*.qml: the QtTest-importing *Test.qml files are the harness's in-app drivers, not qmltestrunner tests. Nothing to fix; the first test is tst_list_keys.qml.
- Job choice: Lint already installs Ubuntu 26.04's Qt and QML modules (build-deb.sh --deps-only) and took 285 s on main run 49132019225 against 1510 s for the slowest job (Ubuntu 26.10 package), so a step there adds nothing to the workflow's wall time. JavaScript tests runs on the host runner with no Qt (installing one there would be Ubuntu 24.04's Qt 6.4, not the app's), and Build and test is on the critical path.
- testpc2 (Ubuntu 26.04, Qt 6.10.2, as CI): 13/13 pass, 0.48 s wall and 50 MB for the whole script; Arch Qt 6.11.2 passes too. qmllint 6.10 and 6.11 report nothing on the test file.
- Red drills (each one-line break of ListKeys.qml fails the test): modifier check, auto-open, no auto-open, ring without focus, ring after click, click focus, scroll into view, clamping, starting from the open row, Enter with no focused row, keyOf, Home. Runner guards checked: a file with no test function, a skipping test, a file that does not load, a when: that never comes true (120 s limit), no tst_*.qml at all: each fails with an ::error.
- Outside PR #498's tst_avatar.qml (head 54ff6afb) passes under this runner on testpc2 (read-only check, nothing posted).
<!-- SECTION:NOTES:END -->
