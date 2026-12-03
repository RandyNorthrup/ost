---
id: TASK-0510
title: Quitting OST never crashes (QtWebEngine shutdown race)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T15:28:00Z'
updated_date: '2026-12-03T15:28:00Z'
labels:
  - bug
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST sometimes crashes as it quits: 2 of 3 screenshot-and-quit harness runs on main crashed, and the search harness segfaulted when it quit early (#187's notes). Find the QtWebEngine shutdown race and quit in an orderly way (close the web views, delete the web profiles, stop the Rust runtime, then quit the application). Built so far: 5d580813 (_exit after teardown, against Qt Multimedia's PipeWire teardown) and 7dee60b5 (sign-out restarts by exec without tearing down QML).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The crash is reproduced on linuxlt with symbolized backtraces and its root cause is recorded
- [ ] #2 The screenshot-and-quit harness flow quits without a crash 20 times in a row
- [ ] #3 A normal quit (tray Quit, closing the window when not kept running) quits without a crash 20 times in a row
- [ ] #4 Sign-out restart and an early quit during start-up do not crash
<!-- AC:END -->
