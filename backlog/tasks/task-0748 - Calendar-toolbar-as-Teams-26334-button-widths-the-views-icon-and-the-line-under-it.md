---
id: TASK-0748
title: >-
  Calendar toolbar as Teams 26334: button widths, the view's icon and the line
  under it
status: In Progress
assignee: []
created_date: '2026-12-12T07:12:00Z'
updated_date: '2026-12-15T04:20:00Z'
labels:
  - calendar
  - toolbar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 (x in the 1600 px window): the view button 103 x 32 from 1024 with the view's own glyph (week columns for Week, the day and month glyphs for Day and Month; its text 1064-1095), Filter applied 151 x 32 at 1127-1277 (1 px #BDBDBD border), ... 32 at 1278, a divider, Meet now 116 x 32 from 1326 (glyph 1341-1356, text 1366-1427) and its ▾ 24, New 1470-1564 (95, #5B5FC7) and its ▾ 1566-1589. OST: the view button with a plain calendar square (glyph 1077-1088, text 1099-1128), Filter applied 1165-1302 (138), ... at 1318-1329, Meet now text 1389-1448, New 1492-1561 (70) and ▾ 1565-1586 (22). The line under the toolbar is #D1D1D1 in Teams, #EBEBEB in OST. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The toolbar's buttons have Teams' widths and places at 1600 px and at narrower windows
- [x] #2 The view button shows the current view's glyph as Teams
- [x] #3 The line under the toolbar is Teams' colour
- [x] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: Today, the view, Filter, Meet now and New as Fluent v9 buttons (20 px icons, 14/600 labels, 12 px padding inside a 1 px border, 6 between icon and label, 4 before the chevron, New at least 96 wide), edge to edge as the overflow counted them; the view button's glyphs Teams' (Week: Calendar 3 Day; Month: Calendar LTR); the line under the toolbar #D1D1D1; New #4F52B2 in Dark and High contrast, the divider #525252 in Dark. Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): this branch in testpc2's WSL as OST Test 1, 1600 x 852, QML disk cache off. The buttons at 14/600 with 20 px icons, the view glyphs, the line. Dark and High contrast (2026-12-14 11:38-11:45 UTC / 03:38-03:45 PT): this branch's build (cal17) in testpc2's WSL as OST Test 2, 1600 x 852, captures o6d_toolbar_* / o6c_toolbar_* (the views, Meet now, Join with an ID, the card, the page), side by side with Teams desktop 26334's t3d_* / t3h_* (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). The view button's Week (columns) and Month glyphs and New's purple as Teams'; New's ▾ was white in High contrast where Teams' is purple, fixed in 029cdb2e6 (v9Fill), to be seen in the next High contrast capture. Left: AC #1 at windows narrower than 1600 (widths and places beside Teams'). Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->
