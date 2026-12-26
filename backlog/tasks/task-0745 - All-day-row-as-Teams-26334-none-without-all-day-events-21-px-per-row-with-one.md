---
id: TASK-0745
title: >-
  All-day row as Teams 26334: none without all-day events, 21 px per row with
  one
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T07:11:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - week-view
  - day-view
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334: under the day headers (their line at y 162) the all-day row is 21 px (163-183, line at 184) when the range has an all-day event: the tile 18 px tall (165-182), 2 px in from the column's left and 12 from its right. With no all-day events there is no row. Then a 13 px band (#FAFAFA) ends in a #949494 line over the grid. OST's all-day row is always 40 px (164-203, line at 204), then a 14 px band ending in #D1D1D1 (219), so OST's grid starts 20 px lower in Week and 42 px lower in a Day without all-day events (Teams' grid from 178, OST's from 220). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The all-day row is 21 px per row when there are all-day events and absent when there are none, as Teams
- [x] #2 The band under it and its line as Teams (#949494 in Light)
- [x] #3 The grid starts where Teams' does in Day, Work week and Week
- [x] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (c9a327b56): no all-day strip without all-day events (the grid starts under the day headers' line); with them the headers' line moves up one, 21 px rows, a 2 px line ends the strip; the grid starts where Teams' does (20 px higher in Week, 42 in a Day without all-day events). Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): OST Test 1 in testpc2's WSL, 1600 x 852, QML disk cache off, the audit's test events (deleted after). Week starts under the headers' line without all-day events; the strip is one 21 px row with 'OST audit all day'. Dark and High contrast (2026-12-14 11:33-11:40 UTC / 03:33-03:40 PT): this branch's build (cal15) in testpc2's WSL as OST Test 2, 1600 x 852, the audit's test events (deleted after), captures o6d_grid_* / o6c_grid_* (Work week, Week, Month), side by side with Teams desktop 26334's t3d_week / t3d_month / t3h_week / t3h_month (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). The strip, its line and the grid's start match Teams' in both themes. Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. The calendar's all-day row as Teams 26334: no strip without all-day events, 21 px rows and a 2 px closing line with them, and the grid starting where Teams' does in Day, Work week and Week (aecfa412a). Compared live in Light, Dark and High contrast on testpc2 (2026-12-13 and 12-14).
<!-- SECTION:FINAL_SUMMARY:END -->
