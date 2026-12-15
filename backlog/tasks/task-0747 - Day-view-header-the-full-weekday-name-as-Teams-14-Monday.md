---
id: TASK-0747
title: 'Day view header: the full weekday name as Teams (14 / Monday)'
status: In Progress
assignee: []
created_date: '2026-12-12T07:12:00Z'
updated_date: '2026-12-15T04:17:00Z'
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
- [ ] #1 The Day view header shows the full weekday name as Teams
- [ ] #2 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (fdb397554): the Day view's header names the whole weekday ('14' over 'Monday'); the week keeps the short name below its wide layout. Left: a Day view capture of this build in Light, Dark and High contrast beside Teams' (the checks so far showed Work week, Week and Month). Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->
