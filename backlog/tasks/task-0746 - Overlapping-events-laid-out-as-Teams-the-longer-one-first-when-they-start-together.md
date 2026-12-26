---
id: TASK-0746
title: >-
  Overlapping events laid out as Teams: the longer one first when they start
  together
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T07:11:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - week-view
  - month-view
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Wed Dec 16 had overlap A 10:00-11:00, recurring 10:00-10:30 and overlap B 10:30-11:30. Teams 26334's week: A in the first column (78 x 75 at x 813), recurring in the second (78 x 35) with B under it in the second column (78 x 75 from y 354); its month lists all day, 10 AM overlap A, 10 AM recurring, 10:30 AM overlap B. OST puts recurring in the first column with B under it and A in the second, and lists recurring before A in the month. Teams orders events that start together longer first. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Events starting together are ordered longer first in Day, Work week, Week and Month as Teams
- [x] #2 A layout unit test covers the Dec 16 case
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (95fa8e31d): events that start together go longer first (10:00-11:00 left of 10:00-10:30) in the day's lanes and the month's lists; the lane layout moves to calendar_layout.js layLanes, with tests (the Dec 16 case). Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): OST Test 1 in testpc2's WSL, 1600 x 852, QML disk cache off, the audit's test events (deleted after). 10:00-11:00 sits left of 10:00-10:30 on Dec 16. Dark and High contrast (2026-12-14 11:33-11:40 UTC / 03:33-03:40 PT): this branch's build (cal15) in testpc2's WSL as OST Test 2, 1600 x 852, the audit's test events (deleted after), captures o6d_grid_* / o6c_grid_* (Work week, Week, Month), side by side with Teams desktop 26334's t3d_week / t3d_month / t3h_week / t3h_month (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). 'OST audit overlap A' (10:00-11:00) left of B in Week, and listed first in Month, as Teams'. Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. Events that start together are laid out longer first, as Teams 26334 does, in the day lanes and the month lists; the lane layout moved to calendar_layout.js layLanes with a test for the Dec 16 case (ef8979dd1). Compared live in Light, Dark and High contrast (2026-12-13 and 12-14).
<!-- SECTION:FINAL_SUMMARY:END -->
