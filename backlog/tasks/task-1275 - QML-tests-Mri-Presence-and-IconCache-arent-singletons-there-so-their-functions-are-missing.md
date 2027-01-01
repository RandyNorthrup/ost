---
id: TASK-1275
title: >-
  QML tests: Mri, Presence and IconCache aren't singletons there, so their
  functions are missing
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T04:28:00Z'
updated_date: '2026-12-27T17:58:00Z'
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
- [x] #1 In the QML tests Mri, Presence and IconCache are singletons as in the app, by the same qmldir as qmllint's (one place that makes it)
- [x] #2 No QML test logs that a property of Mri or Presence is not a function; a test that reads such a function's result fails without the change (red drill)
- [x] #3 All QML test files pass on CI's Qt; what the singletons bring to light is fixed or has a task
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
tools/ci/qml-tests.sh writes desktop/qml/qmldir through tools/lint/qmllint.py --write-qmldir (qmldir_for, the lint's own; git ignores the file, the lint makes its own anew). tst_singletons.qml asks all three from a test and through PresenceBadge.qml; both its tests are red without the file. The stand-in module's own Mri (from TASK-1272) is gone.

The whole suite on Qt 6.10.2 (2026-12-27, before the rebase): all 224 files pass, and no line says that a function of Mri, Presence or IconCache is missing; main's own CI run on the same base had 46. The other type errors in the log are the same as there, give or take four per text: they come from tests that leave out the theme or a backend, not from the singletons.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The QML tests find Mri, Presence and IconCache as the singletons they are in the app, through the qmldir the lint already makes. A test can check what their functions show, and the 46 log lines about missing functions are gone.
<!-- SECTION:FINAL_SUMMARY:END -->
