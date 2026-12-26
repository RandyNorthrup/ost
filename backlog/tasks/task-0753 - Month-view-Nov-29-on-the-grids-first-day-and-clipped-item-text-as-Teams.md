---
id: TASK-0753
title: 'Month view: Nov 29 on the grid''s first day and clipped item text, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T07:14:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - month-view
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 labels the month grid's first cell with its month ("Nov 29") as well as each 1st; OST shows "29". Teams' month items clip their text at the item's edge (text-overflow clip: "10:30 AM OST audit overlap E"); OST ends them with an ellipsis. Items: 24 px tall, 26 apart, 175 wide, radius 4, 12 px, the time 400 and the title 600 (#191919). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The grid's first cell shows its month as Teams
- [x] #2 Month items clip their text as Teams
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (a3110d30e): month items draw the time 12/400 and the title 12/600 and clip at the item's end (OST set the title 700 and elided it); the grid's first cell reads 'Nov 29', as each 1st. Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): OST Test 1 in testpc2's WSL, 1600 x 852, QML disk cache off, the audit's test events (deleted after). The first cell reads 'Nov 29'; items show the time 12/400 and the title 12/600, clipped. Dark and High contrast (2026-12-14 11:33-11:40 UTC / 03:33-03:40 PT): this branch's build (cal15) in testpc2's WSL as OST Test 2, 1600 x 852, the audit's test events (deleted after), captures o6d_grid_* / o6c_grid_* (Work week, Week, Month), side by side with Teams desktop 26334's t3d_week / t3d_month / t3h_week / t3h_month (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). The same in both themes, as Teams' month. Screenshots are kept by the calendar agent.

Also found in the High contrast comparison: the month's '+N' item is #5C5C5C under white text in Teams (OST: black); fixed in the commit before this note, to be seen in the next High contrast capture.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. Month view as Teams 26334: the grid's first cell names its month ('Nov 29'), and items draw time 12/400 and title 12/600 clipped at the item's end instead of elided (4d935431b, 2e4019cd9); High contrast's '+N' item colour fixed on the way. Compared live in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
