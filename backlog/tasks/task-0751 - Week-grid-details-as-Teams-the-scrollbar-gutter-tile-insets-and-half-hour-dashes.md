---
id: TASK-0751
title: >-
  Week grid details as Teams: the scrollbar gutter, tile insets and half-hour
  dashes
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T07:13:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - week-view
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's grid stops at x 1581, leaving the scrollbar's 19 px gutter, so its columns are 175.7 wide (Mon 528-702); OST's run to the window's edge (178.1; Mon 530-708). Teams' timed tile starts 2 px under its hour line (282 under 279) and ends 2 above the next (357, line 359); OST's starts 1 under (337 under 335) and ends 3 above. Teams' half-hour line is dashed 3 on 2 off (#EBEBEB); OST's 3 on 3 off. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The grid keeps Teams' scrollbar gutter and column widths
- [x] #2 Tiles sit 2 px under the hour line and the half-hour dashes are Teams'
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (2095c403f, db52d8962): right of the days the grid keeps its scrollbar's room (a line, then 18 px clear, so the days are 18 px narrower); timed tiles start 2 px clear of their hour's line; the half-hour lines are dashed 3 on, 2 off (High contrast's #5C5C5C, measured). Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): OST Test 1 in testpc2's WSL, 1600 x 852, QML disk cache off, the audit's test events (deleted after). Dark and High contrast (2026-12-14 11:33-11:40 UTC / 03:33-03:40 PT): this branch's build (cal15) in testpc2's WSL as OST Test 2, 1600 x 852, the audit's test events (deleted after), captures o6d_grid_* / o6c_grid_* (Work week, Week, Month), side by side with Teams desktop 26334's t3d_week / t3d_month / t3h_week / t3h_month (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). The gutter, the tiles' inset and the dashes match Teams' in both themes. Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. The week grid keeps Teams 26334's scrollbar room right of the days, timed tiles start 2 px clear of their hour line, and half-hour lines are dashed 3 on 2 off (409c2909c, 2e4019cd9, with Dark and High contrast values in 3c7ba4f54). Compared live in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
