---
id: TASK-0771
title: 'CI: run the QML unit tests (qmltestrunner, offscreen) on every pull request'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-13T16:34:00Z'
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
- [ ] #1 A step in an existing ci.yml job runs every tst_*.qml in the repository with qmltestrunner, offscreen (QT_QPA_PLATFORM=offscreen), with the Qt the job already installs; no new job
- [ ] #2 The step fails CI when a QML test fails, and when no tst_*.qml is found or a file runs no test function
- [ ] #3 The step runs whenever QML or the QML tests change (the Changed files filter counts them as code)
- [ ] #4 desktop/tests/tst_list_keys.qml tests ListKeys.qml through real key events on a ListView (Up/Down, Home/End, Enter/Space, Enter to open, the focus ring only while keyboard-navigating with focus, modifier keys left alone, a click) and fails when that behaviour breaks
- [ ] #5 CONTRIBUTING.md (test commands and CI table) and docs/testing say how the QML tests run in CI and how to run them locally
- [ ] #6 The CI time the step adds is measured and stated in the pull request
<!-- AC:END -->
