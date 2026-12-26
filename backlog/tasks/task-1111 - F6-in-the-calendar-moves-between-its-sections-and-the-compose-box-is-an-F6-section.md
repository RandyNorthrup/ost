---
id: TASK-1111
title: >-
  F6 in the calendar moves between its sections, and the compose box is an F6
  section
status: To Do
assignee: []
created_date: '2026-12-24T16:11:00Z'
updated_date: '2026-12-26T05:49:00Z'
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
- [ ] #1 In the calendar, Ctrl+F6 and Ctrl+Shift+F6 cycle its sections in Teams' order (grid, date selector, toolbar; measured 2026-12-26) and never stay on one item or stop on one without a name; F6 and Shift+F6 keep reaching the calendar and leaving it, as in the rest of OST's window
- [ ] #2 In a chat you can write in, the compose box is an F6 section in Teams' order
- [ ] #3 A test covers F6 and Shift+F6 into and out of the calendar, and Ctrl+F6 and Ctrl+Shift+F6 through its sections, in both directions, with the name of every stop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26 (calendar agent), calorder6 (2026-12-26 05:16 UTC, a Windows test PC, Teams 26334 as OST Test 5, Work week, one event; read by test-infra): from the calendar toolbar ('Go to today') Ctrl+F6 cycles grid → date selector → toolbar, Ctrl+Shift+F6 the reverse, 3 rounds each, no stop repeated. From the app bar's Calendar button Ctrl+F6 first lands on the calendar frame's body (no element), then date selector → toolbar → grid, repeating. Plain F6 and Shift+F6 from the toolbar stay on 'Go to today' for all 8 presses.
What follows for #1: it is written for F6, but in Teams' calendar Ctrl+F6 does the cycle. Proposed reading: OST cycles on Ctrl+F6 as Teams does (grid → date selector → toolbar, Ctrl+Shift+F6 the reverse). F6 keeps the cycle OST has today, since a key more doesn't harm parity and OST keeps everything reachable by keyboard. The empty stop on the frame's body is Teams' flaw and is not copied.
Open for a later calendar run: ArrowLeft once, then ArrowRight once in the grid (does either move between days). In calorder6 ArrowRight stayed put on Friday, the Work week's last column.

2026-12-26 (coordinator's wording, calendar agent recording): #1 was reworded because the measurement corrects the task. calorder6 showed that in Teams' calendar Ctrl+F6 does the cycle, while plain F6 stays on 'Go to today'. The old wording was: "In the calendar, F6 and Shift+F6 cycle its sections (app bar, toolbar, grid and any others) in Teams' order of 2026-12-24 (TASK-1097) and never stay on one item". #3's test covers Ctrl+F6 and Ctrl+Shift+F6 in the calendar as well.

2026-12-26 (coordinator's wording, calendar agent recording): #3 was reworded to go with the new #1. The old wording was: "A test presses F6 and Shift+F6 in the calendar and in a chat with a compose box and fails if a section repeats before the cycle ends or one is missing".
<!-- SECTION:NOTES:END -->
