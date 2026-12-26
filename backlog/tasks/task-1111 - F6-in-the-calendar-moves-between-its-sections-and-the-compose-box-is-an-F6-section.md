---
id: TASK-1111
title: >-
  F6 in the calendar moves between its sections, and the compose box is an F6
  section
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T16:11:00Z'
updated_date: '2026-12-26T10:58:00Z'
labels:
  - calendar
  - accessibility
  - keyboard
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the TASK-1097 keyboard walk (2026-12-24). In the calendar, F6 and Shift+F6 land on an unnamed Flickable and stay there all 8 times: no other section is reached. In a chat, F6 cycles Search, the app bar's first app, More list options and the conversation header's Avatar; whether the compose box is a section is not yet shown (the first walk's chat had no compose box; to be repeated with the 1:1 and a visible compose box). Expected order: Teams' walk of 2026-12-24 (TASK-1097).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the calendar, Ctrl+F6 and Ctrl+Shift+F6 cycle its sections in Teams' order (grid, date selector, toolbar; measured 2026-12-26) and never stay on one item or stop on one without a name; F6 and Shift+F6 keep reaching the calendar and leaving it, as in the rest of OST's window
- [x] #2 In a chat you can write in, the compose box is an F6 section in Teams' order
- [x] #3 A test covers F6 and Shift+F6 into and out of the calendar, and Ctrl+F6 and Ctrl+Shift+F6 through its sections, in both directions, with the name of every stop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find the calendar's own sections (CalendarView.sections(): side pane, toolbar, grid) and Teams' order for them (calorder6: grid → date selector → toolbar).
2. Have the calendar take Ctrl+F6 and Ctrl+Shift+F6 with Keys.onShortcutOverride while the focus is in one of them, and cycle them with section_cycle.mjs; leave F6 and Shift+F6, and Ctrl+F6 outside the calendar, to the window.
3. Extend tst_calendar_sections.qml (both ways with names, F6 out, from the app bar, without the pane, with a form open, in a menu) and drill it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Task check 2026-12-25 (calendar): the code is on main through #988 (1dad136e4 F6 through the calendar's sections and out again; e89e053e7 changelog; 3e65df624 F6 through an app's own window's sections too, its list the chat's header and compose box), with tst_calendar_sections.qml, tst_core_window_sections.qml and section_cycle's node tests; its red drills no-f6-shortcuts and no-section-step. In Progress, not To Do. The criteria are ticked once a walk of Teams 26334's Work week on testpc2 (test-infra) has confirmed Teams' section order: calorder2 (2026-12-25 19:55 UTC) and its rerun at 20:42 UTC were INVALID (a first-run "Welcome to the new Calendar" dialog held the walks); calorder3 is planned for 21:01-21:17 UTC.

Task check 2026-12-25 (origin/main, read only): status was To Do, but two commits for this task are on main (PR #988): 1dad136e4 (F6 and Shift+F6 are the window's alone; the calendar offers its side pane, toolbar and grid as sections) and 3e65df624 (the calendar's own window, CoreAppWindow, cycles them too). So In Progress. Nothing ticked yet:
- #1: met in part. tst_calendar_sections.qml and tst_core_window_sections.qml press F6 and Shift+F6 round the calendar's sections, never staying on one (the F6 case red with the calendar's own F6 shortcuts back, per 1dad136e4). Still to show: that the order is Teams' (test-infra's calendar keyboard readings for TASK-1110 #3, 2026-12-25).
- #2: the compose box has been an F6 section in Main.qml's sections() since c6028bf4e (2026-12-08), after Search, the app bar, the chat list and the conversation header. Teams' place for it is not measured yet (TASK-1097's first walk had no compose box; test-infra's compose2 reading of 2026-12-25 20:36 UTC may give it).
- #3: the calendar half exists (the two tests above). No test presses F6 in a chat with a compose box: section_cycle.test.mjs uses stand-in sections, and nothing walks Main.qml's chat sections.

2026-12-26 (calendar agent), calorder6 (2026-12-26 05:16 UTC, a Windows test PC, Teams 26334 as OST Test 5, Work week, one event; read by test-infra): from the calendar toolbar ('Go to today') Ctrl+F6 cycles grid → date selector → toolbar, Ctrl+Shift+F6 the reverse, 3 rounds each, no stop repeated. From the app bar's Calendar button Ctrl+F6 first lands on the calendar frame's body (no element), then date selector → toolbar → grid, repeating. Plain F6 and Shift+F6 from the toolbar stay on 'Go to today' for all 8 presses.
What follows for #1: it is written for F6, but in Teams' calendar Ctrl+F6 does the cycle. Proposed reading: OST cycles on Ctrl+F6 as Teams does (grid → date selector → toolbar, Ctrl+Shift+F6 the reverse). F6 keeps the cycle OST has today, since a key more doesn't harm parity and OST keeps everything reachable by keyboard. The empty stop on the frame's body is Teams' flaw and is not copied.
Open for a later calendar run: ArrowLeft once, then ArrowRight once in the grid (does either move between days). In calorder6 ArrowRight stayed put on Friday, the Work week's last column.

2026-12-26 (coordinator's wording, calendar agent recording): #1 was reworded because the measurement corrects the task. calorder6 showed that in Teams' calendar Ctrl+F6 does the cycle, while plain F6 stays on 'Go to today'. The old wording was: "In the calendar, F6 and Shift+F6 cycle its sections (app bar, toolbar, grid and any others) in Teams' order of 2026-12-24 (TASK-1097) and never stay on one item". #3's test covers Ctrl+F6 and Ctrl+Shift+F6 in the calendar as well.

2026-12-26 (coordinator's wording, calendar agent recording): #3 was reworded to go with the new #1. The old wording was: "A test presses F6 and Shift+F6 in the calendar and in a chat with a compose box and fails if a section repeats before the cycle ends or one is missing".

2026-12-26 (calendar agent), #2 met on TASK-0633's reading (coordinator's decision): Teams 26304 on a Windows test PC, 2026-12-09, Ctrl+F6/F6 go Search -> Activity -> More list options -> the header picture -> the compose box (TASK-0633's notes), and OST's Main.qml sections() has had the same order since c6028bf4e (2026-12-08), the compose box after the conversation header. No reading on 26334 has had a compose box yet; one that does is added here.

2026-12-26 (calendar agent), PR #1042 (open) for #1 and #3: inside the calendar Ctrl+F6 and Ctrl+Shift+F6 go round grid, date selector and toolbar only (calorder6's order); F6 and Shift+F6 stay the window's way in and out (the coordinator's decision: one keyboard way out in every case, said in the changelog). Ticks once it merges.

Built so far (#1042, approved at a854d48e1): inside the calendar (grid, side pane, toolbar) Ctrl+F6 and Ctrl+Shift+F6 go round grid → date selector → toolbar and back, every stop named; the calendar takes the key with Keys.onShortcutOverride, so the window's single Ctrl+F6 shortcut stays; F6 and Shift+F6 stay the window's way in and out; with a form open, in a menu, or outside the calendar Ctrl+F6 stays the window's. Tests: tst_calendar_sections.qml (11 passed: both ways with names, F6 out after Ctrl+F6, from the app bar in, without the side pane, with a form open, in a menu), tst_core_window_sections.qml (4 passed). Red drills (drill-verdict): no-override 4 of 9, wrong-order 3 of 9, pane-unnamed 1 of 9, no-escape-f6 2 of 9. Nothing left open: #1 and #3 tick on this once it merges (#2 is ticked), and the task can be finished at the collection.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Ctrl+F6 and Ctrl+Shift+F6 inside the calendar go round its own sections in Teams' order (grid → date selector → toolbar, calorder6, Teams 26334, 2026-12-26), every stop named; F6 and Shift+F6 stay the window's way into and out of the calendar (the coordinator's decision, said in the changelog). #2 was met on TASK-0633's reading.

- #1: PR #1042 (a854d48e1): CalendarView claims Ctrl+F6 with Keys.onShortcutOverride when the focus is in its grid, side pane or toolbar (not with a form open or in a menu) and cycles ownSections(); the window keeps its single Ctrl+F6/F6 shortcut.
- #3: tst_calendar_sections.qml, 11 passed (Ctrl+F6 and Ctrl+Shift+F6 both ways with each stop's name, F6 out after Ctrl+F6, from the app bar in, without the side pane, with a form open, in a menu), tst_core_window_sections.qml 4 passed. Red drills (drill-verdict): no-override 4 of 9, wrong-order 3 of 9, pane-unnamed 1 of 9, no-escape-f6 2 of 9.
<!-- SECTION:FINAL_SUMMARY:END -->
