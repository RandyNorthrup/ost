---
id: TASK-0744
title: Date picker shows the previous month in Month view when the grid starts in it
status: Done
assignee: []
created_date: '2026-12-12T07:11:00Z'
updated_date: '2026-12-13T18:04:00Z'
labels:
  - calendar
  - month-view
  - date-picker
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Switching to Month for December 2026 (grid from Sun Nov 29) leaves the left date picker on "November 2026" with no selection, while the grid is December's; Teams shows "December 2026" with today's circle and the selected day framed. In CalendarView's onViewChanged, startFor() sets focusMonth and start while monthView (a binding on view) still reads false, so viewMonth() takes start's month (Nov 29, November) and nothing recomputes it afterwards. Seen through the harness's view switches (--cal-week and --cal-test); the view menu sets view the same way. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Month view's date picker shows the viewed month when the grid starts in the previous month
- [x] #2 A harness or unit check covers December 2026 (grid from Nov 29)
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Cause: CalendarView's onViewChanged ran startFor() while monthView (a binding on view) still read false, so viewMonth() took start's month (Nov 29 for December 2026). Fix (b69228d57): viewMonth() uses calendar_layout.js pickerMonth(view, focusMonth, start), the 1st of focusMonth in Month, else of start. Tests (AC #2): calendar_layout.test.mjs, December 2026 with its grid from Nov 29 gives December in Month and November/December for weeks starting in each; --cal-week logs the picker's month per view (December 2026 in Month).
Compared (AC #3) with Teams desktop 26334 on testpc2 as ost-test2 at 1600 x 852 (Teams' theme only through teams_theme.sh): Light: Teams t_month 2026-12-12 06:53 UTC, OST cal2 (this fix) f_picker / f_week-month 08:11-08:12 UTC; Dark/HC Teams t3d_month / t3h_month 2026-12-12 10:14-10:20 UTC, OST cal13 (this branch at a9d66be57, profile dark/highContrast) f5d_week-month / f5h_week-month 2026-12-13 17:36-17:46 UTC (09:36-09:46 PT): the picker shows December 2026 with today's circle in each theme, as Teams. Screenshots are kept by the calendar agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Month view's date picker shows the viewed month even when the grid starts in the month before (December 2026 from Nov 29): the picker's month now comes from the view's name, not a binding that ran late. Covered by calendar_layout tests and --cal-week's picker log; compared with Teams 26334 in Light, Dark and HC.
<!-- SECTION:FINAL_SUMMARY:END -->
