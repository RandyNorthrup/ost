---
id: TASK-0920
title: >-
  Settings divider harness names the theme from Theme's own flags, and reads the
  theme typed
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-20T16:51:00Z'
updated_date: '2026-12-20T16:51:00Z'
labels:
  - tests
  - desktop
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0865's --settings-divider-test labels its log lines and pictures with theme.mode, which only Main.qml's Theme instance declares: typed (TASK-0666's generator), it reads undefined. Its check itself compares the divider with theme.pick, so the 2026-12-19 results stand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The harness names the theme from Theme's highContrast and dark flags, so its log and picture names stay right when the theme is typed
- [x] #2 The file reads the theme through the root's typed alias (tools/qml/type_theme.py's output)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The 2026-12-19 divider results didn't depend on theme.mode: the check compared with theme.pick, and that run's pictures show #E0E0E0, #0A0A0A and #FFFFFF at y 108 (header #FFFFFF, #1F1F1F, #000000).
- Once TASK-0666 step 1 (#795) is on main, this file's line in tools/qml/theme-untyped.txt goes (a listed file that is typed fails the check): whichever merges second takes that one line.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
--settings-divider-test named its log lines and pictures with theme.mode, which only Main.qml's Theme instance declares (undefined through a typed Theme). It now names the theme from Theme's highContrast and dark flags and reads the theme through the root's typed alias (type_theme.py's output). The check itself was and is theme.pick-based, so TASK-0865's live results stand (re-checked from that run's pictures).
<!-- SECTION:FINAL_SUMMARY:END -->
