---
id: TASK-0739
title: >-
  Event page as Teams 26334: a 1122 x 764 window over the calendar, not the
  whole pane
status: Done
assignee: []
created_date: '2026-12-12T07:09:00Z'
updated_date: '2026-12-17T02:08:00Z'
labels:
  - calendar
  - event-page
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 opens an event (the card's expand button, a double click) as a window over the calendar: 1122 x 764 at (273, 68) of the 1600 x 852 window, centred on the calendar area (x 68-1600 under the 48 px title bar). It has a 48 px title strip ("OST audit meeting - Meeting", 14/400 at 16 in; Open in new window and Close, 48 x 48 each, at its right) and the page under it: the toolbar card at y 124 (Event, Series, Cancel, Share, Duplicate, Busy, Reminder, Categories, Private, Apps, Print, ...; Join 78 x 32 and Chat 81 x 32 on the right), the details card 289-1012 and the Tracking pane 1028-1379. Behind it only the calendar area is dimmed; Teams' title bar and app bar are not. OST draws the same page across the whole calendar pane (x 68-1600 from y 48): title strip full width, details card 84-1217, Tracking 1233-1584. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An opened event shows in a window of Teams' size and place over the calendar, with its title strip, Open in new window and Close
- [x] #2 Only the calendar area is dimmed behind it; Esc and Close shut it as in Teams
- [x] #3 The page's cards keep Teams' widths inside the window (details 723, Tracking 351)
- [x] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (c6423c8a5, 6471188d8, 592bd7592, bba2477ae): Outlook's event page in a window over the calendar, 90 % of the calendar's width up to 1122 and 95 % of its height, centred (calendar_layout.js pageWindow, tests from Teams on the web 1532 x 742 down to 882 x 529); a 48 px title strip with Open in new window and Close; the calendar under 40 % black and its side pane a further 28 % (40 % white in Dark and High contrast); the backdrop made only while the window shows. Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): this branch in testpc2's WSL as OST Test 1, 1600 x 852, QML disk cache off, the audit's test events (deleted after). The event page opens in a 1122 x 764 window at x 273, its title strip 48 high, the calendar under 40 % black, the pane a further 28 %. Dark and High contrast (2026-12-14 11:34-11:43 UTC / 03:34-03:43 PT): this branch's build (cal16) in testpc2's WSL as OST Test 2, 1600 x 852, captures o6d_window_* / o6d_page_* / o6c_window_* / o6c_page_*, side by side with Teams desktop 26334's t3d_page / t3h_page / t3d_form / t3h_form (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). The window's frame as Teams': title strip #000000, page #1F1F1F, the calendar behind dimmed to #7C7C7C (Dark) and #666666 (High contrast) as Teams'; the details column 723 wide (289-1012) and Tracking 351 (1028-1379). The page's cards' own colours in Dark and High contrast differ from Teams' (#292929 cards): filed apart (#616). Left: AC #2's Esc and Close, live. Screenshots are kept by the calendar agent. Esc and Close live (2026-12-15 14:50-14:52 UTC / 06:50-06:52 PT): this branch's build (cal32) in testpc2's WSL as OST Test 2, 1600 x 852, QML disk cache off (--cal-window-close): an untouched event's window shut on Esc and on Close; a changed one asked Discard first, and its OK shut it. AC #2 checked.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Outlook's event page opens as Teams 26334's: a window over the calendar (90 % of its width up to 1122, 95 % of its height, centred) with a 48 px title strip, Open in new window and Close; the calendar under 40 % black and the side pane a further 28 %; the page's cards at Teams' widths; Esc and Close shut it (a changed page asks Discard first). Checked live side by side with Teams in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
