---
id: TASK-1275
title: >-
  QML tests: Mri, Presence and IconCache aren't singletons there, so their
  functions are missing
status: To Do
assignee: []
created_date: '2026-12-27T04:28:00Z'
labels:
  - qml
  - tests
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/build.rs registers IconCache, Mri and Presence as QML singletons. The QML tests import desktop/qml as a plain directory without a qmldir, so there the three are ordinary types: Presence.label(...) and Mri.isConsumer(...) log "is not a function", and the bindings that use them stay undefined (seen in the profile card's tests, TASK-0782). Nothing is wrong in the app, but a test can't check what those bindings show, and a real TypeError drowns among these. TASK-0816 solved the same for qmllint: tools/lint/qmllint.py writes the directory's qmldir from the files themselves.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the QML tests Mri, Presence and IconCache are singletons as in the app, by the same qmldir as qmllint's (one place that makes it)
- [ ] #2 No QML test logs that a property of Mri or Presence is not a function; a test that reads such a function's result fails without the change (red drill)
- [ ] #3 All QML test files pass on CI's Qt; what the singletons bring to light is fixed or has a task
<!-- AC:END -->
