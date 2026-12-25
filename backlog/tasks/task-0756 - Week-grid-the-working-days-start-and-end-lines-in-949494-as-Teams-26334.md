---
id: TASK-0756
title: 'Week grid: the working day''s start and end lines in #949494, as Teams 26334'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T08:17:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - week-view
  - day-view
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 draws the hour lines where your working hours start and end (8 AM and 5 PM for ost-test2) in #949494 on work days that haven't passed; every other hour line is #D1D1D1 and a past day's are all #D1D1D1. OST draws them all #D1D1D1. Measured 2026-12-12 07:59-08:13 UTC (2026-12-12 23:59-00:13 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852 (the calendar frame 1532 x 804 at 68, 48; x and y below in the frame unless marked), with OST Test 3's invitations "OST audit invite ..." on Dec 15-18; OST fix build 8bf3472d in testpc2 WSL as ost-test2. Screenshots t2_* (Teams) kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The working hours' start and end lines are #949494 on work days from today on, as Teams
- [x] #2 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (3fbc8f166, 137ed1469, db52d8962): on work days from today on, the working day's start and end lines are #949494 (8 AM and 5 PM for ost-test2), only in the columns that have them; #6B6B6B in Dark and High contrast (measured). Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): OST Test 1 in testpc2's WSL, 1600 x 852, QML disk cache off, the audit's test events (deleted after). Dark and High contrast (2026-12-14 11:33-11:40 UTC / 03:33-03:40 PT): this branch's build (cal15) in testpc2's WSL as OST Test 2, 1600 x 852, the audit's test events (deleted after), captures o6d_grid_* / o6c_grid_* (Work week, Week, Month), side by side with Teams desktop 26334's t3d_week / t3d_month / t3h_week / t3h_month (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). The 8 AM and 5 PM lines darker on the work days from today on, in both themes, as Teams'. Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. The working day's start and end lines are #949494 (#6B6B6B in Dark and High contrast) on work days from today on, only in the columns that have them, as Teams 26334 (b3aa545e1, 1baecbe8d, 3c7ba4f54). Compared live in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
