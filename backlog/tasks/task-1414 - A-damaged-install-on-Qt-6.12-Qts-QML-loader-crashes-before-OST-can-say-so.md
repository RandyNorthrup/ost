---
id: TASK-1414
title: 'A damaged install on Qt 6.12: Qt''s QML loader crashes before OST can say so'
status: In Progress
assignee: []
created_date: '2026-12-28T13:57:00Z'
updated_date: '2026-12-28T13:58:00Z'
labels:
  - ci
  - packaging
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Release dry run 52281582790 (2026-12-28): on Fedora 45 and openSUSE Tumbleweed (Qt 6.12.1) the packages' damaged start (test-load-failure.sh, TASK-1137) ended with exit 139 instead of 7, so a release from main would have stopped at both .rpm jobs. It's a fault of Qt 6.12 with a damaged installation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The release packages' damaged-start test passes on Fedora and openSUSE Tumbleweed with Qt 6.12, and still fails where OST doesn't quit with 7 and say why
- [x] #2 A crash on a cut-off QML file is accepted only while Qt alone crashes on the same system
- [ ] #3 The fault is reported to Qt, or a report that's already there is linked here
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: the test's damage is a QtQuick.Dialogs that needs a module that isn't there, strict on every Qt; the cut-off FileDialog.qml is one start of its own, and a crash there passes only when Qt's qml tool crashes on the same system (each half alone has to end as it should). docs/desktop.md says so. Tried with a stand-in for OST: no crash; a crash with a sound Qt; a crash with a Qt that crashes too; a qml tool that always crashes: passes, fails, passes with a warning, fails. On Tumbleweed with Qt 6.12.1 (trial run 52307144817) the third way, with Qt's real tool. Left: #1 needs a release dry run (no pull request check builds the .rpms); #3, the report to Qt.
<!-- SECTION:NOTES:END -->
