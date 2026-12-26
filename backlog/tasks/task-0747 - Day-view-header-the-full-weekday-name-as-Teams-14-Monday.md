---
id: TASK-0747
title: 'Day view header: the full weekday name as Teams (14 / Monday)'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T07:12:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - day-view
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's Day view header shows the date (20 px) over the full weekday name ("Monday", 12 px), with the work location icon at the far right. OST's Day view shows the short name ("Sun") as in the week. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Day view header shows the full weekday name as Teams
- [x] #2 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (fdb397554): the Day view's header names the whole weekday ('14' over 'Monday'); the week keeps the short name below its wide layout. Left: a Day view capture of this build in Light, Dark and High contrast beside Teams' (the checks so far showed Work week, Week and Month). Screenshots are kept by the calendar agent. Live side by side (2026-12-15 14:36-14:42 UTC / 06:36-06:42 PT): this branch's build (cal29) in testpc2's WSL as OST Test 2, 1600 x 852, QML disk cache off, Light / Dark / High contrast (f23_gl / f23_gd / f23_gh_day-view), and Teams desktop 26304.1215.5447.8183 (the reference since its 2026-12-15 04:39 UTC rollback) on testpc2 as OST Test 2 in the same themes (f23_teams_l_day / f23_teams_dark_day / f23_teams_hc_day; Teams' theme through teams_theme.sh, Light restored). The Day view's header shows the date over the full weekday ("15" / "Tuesday"; Teams' "17" / "Thursday"), the same size and place in all three themes, today's in the brand colour as the week's. OST's weather glyph beside the location one is another task's. AC #1 and #2 checked.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. The Day view header names the whole weekday ('14' over 'Monday') as Teams 26334; the week keeps the short name (32226936d). Compared side by side in Light, Dark and High contrast on testpc2 on 2026-12-15.
<!-- SECTION:FINAL_SUMMARY:END -->
