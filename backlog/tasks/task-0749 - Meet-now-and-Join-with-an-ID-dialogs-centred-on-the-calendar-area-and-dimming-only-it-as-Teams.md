---
id: TASK-0749
title: >-
  Meet now and Join with an ID dialogs centred on the calendar area and dimming
  only it, as Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T07:12:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - meet-now
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's "Start a meeting now" is 600 x 218 (radius 8, padding 24) centred on the calendar area, at (534, 293) of the window: title 20/600, Meeting name label at +73, the field 548 x 30 at +100, Start meeting 139 x 32 and Get a link to share 167 x 32 at +151. Only the calendar area is dimmed; Teams' title bar and app bar stay as they are. OST's is 600 x 207, centred on the whole window (500, 286), and dims the whole window. OST's Join with an ID dialog does the same; Teams' is still to be measured (next live session). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Meet now's dialog has Teams' size and place and dims only the calendar area
- [x] #2 Join with an ID's dialog matches Teams' (measure it first)
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: Start a meeting now, Join with an ID and Propose new time centred on the calendar area with a dialog's shadow, only the calendar dimmed (40 %, the side pane a further 28 %; 50 % black in Dark and High contrast), not Teams' title bar and app bar; Start a meeting now 218 tall; Join with an ID 600 x 298 with 25 in on every side (ef8da79a4); the dim made only while a dialog shows. Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): this branch in testpc2's WSL as OST Test 1, 1600 x 852, QML disk cache off. Meet now's dialog centred on the calendar with only the calendar and its pane dimmed. Dark and High contrast (2026-12-14 11:38-11:45 UTC / 03:38-03:45 PT): this branch's build (cal17) in testpc2's WSL as OST Test 2, 1600 x 852, captures o6d_toolbar_* / o6c_toolbar_* (the views, Meet now, Join with an ID, the card, the page), side by side with Teams desktop 26334's t3d_* / t3h_* (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). Join with an ID 600 x 298 at x 534, y 301 (Teams': 600 x 298 at x 534); Meet now's and Join's dialogs over the dimmed calendar only, the title bar and app bar undimmed, as Teams'. Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. Start a meeting now, Join with an ID and Propose new time open centred on the calendar area with a dialog's shadow, dimming only the calendar as Teams 26334 (cfe8c4a4c, with the Dark dim in 81d241ff6); Join with an ID is Teams' 600 x 298 (a418028c5). Compared live in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
