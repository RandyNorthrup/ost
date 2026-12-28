---
id: TASK-1409
title: >-
  The call window logs a binding loop on barMoreItems (More's rows) in every
  call
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-28T13:14:00Z'
labels:
  - bug
  - desktop
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's log has this line in every start that drew a call: Main.qml:1982 QML CallWindow: Binding loop detected for property "barMoreItems". Seen in the first two-monitor run for TASK-1251 (2026-12-28, Qt 6.10.2, the real app against the mock services, a call only drawn, call state set to connected), in main at 203e57ddcd and in TASK-1251's build, under X11 and in a Wayland compositor alike, so it isn't TASK-1251's.

barMoreItems (CallWindow.qml) builds the rows of the call bar's More menu from what the bar had no room for (ubar.overflowed) and More's own sections (ubar.more). Which of the values it reads changes because of it isn't known yet. Qt stops such a loop after the first turn, so More's rows can be from before the last change; no wrong row has been seen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The log of a call, with the bar at full width and with buttons in More, has no binding loop on barMoreItems
- [ ] #2 More's rows are the same as before, with nothing overflowed and with several buttons overflowed
- [ ] #3 A QML test fails when the loop is there
<!-- AC:END -->
