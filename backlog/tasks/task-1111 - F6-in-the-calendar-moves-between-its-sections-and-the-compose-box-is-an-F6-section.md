---
id: TASK-1111
title: >-
  F6 in the calendar moves between its sections, and the compose box is an F6
  section
status: In Progress
assignee:
  - '@claude-callbar'
created_date: '2026-12-24T16:11:00Z'
updated_date: '2026-12-25T19:38:00Z'
labels:
  - a11y
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the TASK-1097 keyboard walk (2026-12-24). In the calendar, F6 and Shift+F6 land on an unnamed Flickable and stay there all 8 times: no other section is reached. In a chat, F6 cycles Search, the app bar's first app, More list options and the conversation header's Avatar; whether the compose box is a section is not yet shown (the first walk's chat had no compose box; to be repeated with the 1:1 and a visible compose box). Expected order: Teams' walk of 2026-12-24 (TASK-1097).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the calendar, F6 and Shift+F6 cycle its sections (app bar, toolbar, grid and any others) in Teams' order of 2026-12-24 (TASK-1097) and never stay on one item
- [ ] #2 In a chat you can write in, the compose box is an F6 section in Teams' order
- [ ] #3 A test presses F6 and Shift+F6 in the calendar and in a chat with a compose box and fails if a section repeats before the cycle ends or one is missing
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Task check 2026-12-25 (origin/main, read only): status was To Do, but two commits for this task are on main (PR #988): 1dad136e4 (F6 and Shift+F6 are the window's alone; the calendar offers its side pane, toolbar and grid as sections) and 3e65df624 (the calendar's own window, CoreAppWindow, cycles them too). So In Progress. Nothing ticked yet:
- #1: met in part. tst_calendar_sections.qml and tst_core_window_sections.qml press F6 and Shift+F6 round the calendar's sections, never staying on one (the F6 case red with the calendar's own F6 shortcuts back, per 1dad136e4). Still to show: that the order is Teams' (test-infra's calendar keyboard readings for TASK-1110 #3, 2026-12-25).
- #2: the compose box has been an F6 section in Main.qml's sections() since c6028bf4e (2026-12-08), after Search, the app bar, the chat list and the conversation header. Teams' place for it is not measured yet (TASK-1097's first walk had no compose box; test-infra's compose2 reading of 2026-12-25 20:36 UTC may give it).
- #3: the calendar half exists (the two tests above). No test presses F6 in a chat with a compose box: section_cycle.test.mjs uses stand-in sections, and nothing walks Main.qml's chat sections.
<!-- SECTION:NOTES:END -->
