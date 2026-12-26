---
id: TASK-0752
title: 'Date picker: the selected week framed as Teams, and My calendars ticked'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T07:13:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - date-picker
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 draws the selected week (or day) in the left date picker as #DCE0FA with a 1 px #5B5FC7 frame (x 92-287, y 231-258); OST fills it #DCE0FA without the frame. My calendars: Teams shows a ticked box (all shown; the button reads Deselect all calendars); OST shows a filled square (mixed) for the same account. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The selected week and day have Teams' frame
- [x] #2 My calendars' box is ticked when Teams' is
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (9a31ccc82, d70592322, db52d8962): the date picker frames the picked week or day (1 px #5B5FC7 over #DCE0FA; #7F85F5 in Dark and High contrast, measured); in Month it frames today in its own month, else the month's 1st; a group's checkbox counts the calendars it lists, so My calendars is ticked while Show all hides its unticked ones (mixed when they show), as Teams'. Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): OST Test 1 in testpc2's WSL, 1600 x 852, QML disk cache off, the audit's test events (deleted after). The picker frames the week; My calendars is ticked. Dark and High contrast (2026-12-14 11:33-11:40 UTC / 03:33-03:40 PT): this branch's build (cal15) in testpc2's WSL as OST Test 2, 1600 x 852, the audit's test events (deleted after), captures o6d_grid_* / o6c_grid_* (Work week, Week, Month), side by side with Teams desktop 26334's t3d_week / t3d_month / t3h_week / t3h_month (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). The week's frame #7F85F5 over its fill, My calendars ticked, as Teams'. (The Month capture's picker shows November: main's TASK-0744, fixed by #475.) Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. The date picker frames the picked week or day as Teams 26334 (and the month's day in Month), and a calendar group's box counts what it lists, so My calendars is ticked when Teams' is (280b41a98, a2fb2c746, 3c7ba4f54; every row a range covers framed after Codex, 26129da3d). Compared live in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
