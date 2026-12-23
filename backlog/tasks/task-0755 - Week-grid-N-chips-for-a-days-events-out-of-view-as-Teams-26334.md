---
id: TASK-0755
title: 'Week grid: +N chips for a day''s events out of view, as Teams 26334'
status: In Progress
assignee: []
created_date: '2026-12-12T08:17:00Z'
updated_date: '2026-12-23T05:56:00Z'
labels:
  - calendar
  - week-view
  - day-view
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 marks a day's events above or below the visible hours with a chip at the top or the foot of that day's column: "+1" / "+2" (aria "+1 more event", "+2 more events"), 55 x 24, radius 4, #F0F0F0, 12/400 #424242, flush with the column's right edge and the grid's edge (Dec 6-12 scrolled to 12-8 AM: chips at y 780 in Tue, Wed, Thu and Sat, the grid ending at 804; scrolled to the afternoon of Dec 13-19: one at the top, y 116-139). OST has none. Measured 2026-12-12 07:59-08:13 UTC (2026-12-12 23:59-00:13 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852 (the calendar frame 1532 x 804 at 68, 48; x and y below in the frame unless marked), with OST Test 3's invitations "OST audit invite ..." on Dec 15-18; OST fix build 8bf3472d in testpc2 WSL as ost-test2. Screenshots t2_* (Teams) kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A day with events above or below the visible hours shows Teams' +N chip at the top or the foot of its column
- [ ] #2 Clicking it does what Teams' does (check: scrolls to them or opens the day)
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (f320add0d, 7f8aa5d0a): a day's timed events wholly above or below the hours in view show '+N' at the top or the foot of its column (55 x 24, radius 4, #F0F0F0, 12/400 #424242, flush with the column's right edge); a chip scrolls to the nearest of them; the chips are made only when there are any. Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): OST Test 1 in testpc2's WSL, 1600 x 852, QML disk cache off, the audit's test events (deleted after). Week scrolled to 11:30 AM shows +1/+2 chips over the days with events above. Dark and High contrast (2026-12-14 11:33-11:40 UTC / 03:33-03:40 PT): this branch's build (cal15) in testpc2's WSL as OST Test 2, 1600 x 852, the audit's test events (deleted after), captures o6d_grid_* / o6c_grid_* (Week scrolled to the early morning: the chips at the foot), side by side with Teams desktop 26334's t3d_week / t3d_month / t3h_week / t3h_month (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). Left: AC #2, what Teams' chip does on a click (OST scrolls to the nearest event); the chips' colours in Teams' Dark and High contrast (its captures have every event in view, so no chip to compare). Screenshots are kept by the calendar agent. Live (2026-12-15 14:36-14:52 UTC / 06:36-06:52 PT): this branch (cal29) beside Teams desktop 26304.1215.5447.8183 (the reference since its 2026-12-15 04:39 UTC rollback) on testpc2, OST Test 2, the week from 7 AM. The chips' place, size and colours match in Light (#F0F0F0 fill, #FAFAFA, #D1D1D1 edge) and Dark (#141414, #242424, #5C5C5C). High contrast: Teams' capture filled the chip #5C5C5C where OST draws black with a white edge, but Teams' window was half-drawn in that capture (a grey side pane, no rail icons), so it is to be retaken. Clicking Teams' chip scrolled its grid, but the harness read the wrong scroller (0 -> 0), so where it scrolls to (the nearest hidden event, as OST, or the day's top) is still to be measured: AC #2 and #3 left.

Audit (calendar agent, 2026-12-23, against main 2b0b7cbe9): the chips are on main (CalendarView's moreChip, "+N more events"). Light and Dark matched Teams in place, size and colours (2026-12-15). AC #1 stays ticked.
Left (live, Teams and OST, OST Test 2, the week scrolled so a day has events out of view):
- In Teams, click a chip and read the real scroller's scrollTop before and after, to see where it goes: the nearest hidden event, as OST does, or the day's top.
- In Teams' High contrast, a chip pictured again in a fully drawn window, beside OST's (OST draws black with a white edge; Teams' half-drawn capture showed #5C5C5C).
- Code: only if Teams scrolls elsewhere or fills the chip differently.
<!-- SECTION:NOTES:END -->
