---
id: TASK-0920
title: >-
  Settings divider harness names the theme from Theme's own flags, and reads the
  theme typed
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-20T16:51:00Z'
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
- [ ] #1 The harness names the theme from Theme's highContrast and dark flags, so its log and picture names stay right when the theme is typed
- [ ] #2 The file reads the theme through the root's typed alias (tools/qml/type_theme.py's output), and leaves tools/qml/theme-untyped.txt once TASK-0666 step 1 is on main
<!-- AC:END -->
