---
id: TASK-0913
title: >-
  The details on an invitation's page beside Activity as Teams 26334 draws them:
  the time row or its banner, the place, Hide meeting info, the description
status: Done
assignee: []
created_date: '2026-12-19T12:02:00Z'
updated_date: '2026-12-21T08:08:00Z'
labels:
  - desktop
  - parity
  - calendar
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On an invitation's page beside Activity (TASK-0863), Teams 26334 shows its details area differently from OST (cal34 Teams on testpc2, cal36 OST, 2026-12-19, side by side in Light, Dark and High contrast). Teams, from the top under the command bar: the time row (a 16 px calendar icon, "Friday, December 18, 2026 9:30 PM - 10:00 PM" 14/500), which on an updated invitation is the yellow time-change banner with the old time struck through; the place row ("Microsoft Teams Meeting", its 16 px location icon, #616161); a "Hide meeting info" button (outlined, brand text, ^); then the meeting's description. OST shows its own filled read-only fields (grey boxes) there.

cal34's dumps (the calendar agent's audit folder, cal34_<theme>_page.json) hold every element's box, font and colour for the three themes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An invitation's page beside Activity shows its time row (or the time-change banner), its place row and Hide meeting info with Teams 26334's icons, fonts, colours and spacing, then the description
- [x] #2 Hide meeting info folds the place row away as Teams 26334 does (the time row's icon turns to info, Show meeting info moves to the row's start), and Show meeting info brings it back
- [x] #3 Compared side by side with Teams 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The time-change banner itself is built (TASK-0863's pull request #772: MeetingForm's timeBanner, its old time from the Activity link's context, notification.data.oldTime) and its colours, edge and struck-through old time match Teams 26334 in all three themes (cal39, 2026-12-20). What stays for this task is where it sits and how wide it is, with the rest of the details area. Teams (cal34, a 1112 px page from x 488): the banner is the first row under the command bar, a box at the page's x+32, 57 under the bar's top (y 166 with the bar at 109), 647.5 wide, 52 tall when its text wraps to two lines (6 above, 7 below the text), radius 3, a 1 px edge; the 16 px calendar 11 in, vertically centred; the new time 14/500 at x+35, the old one struck through after it, wrapping onto the next line at x+45. OST (cal39, a 1153 px page from x 447): the banner comes after two of OST's own filled read-only fields (the subject and the people), about 110 px lower than Teams', and its box ends just after the old time (the details column's width), so the old time doesn't wrap. cal34_<theme>_page.json and cal39_ost_ban<l|d|h>_actcal-rsvp.png (the calendar agent's audit folder) hold the measurements and pictures.

cal40 (Teams 26334.1703.5459.7547 on testpc2, Light, 2026-12-20): Hide meeting info folds only the place row; the description, its join details too, stays. Folded, the time row's calendar icon turns to an info glyph and Show meeting info (170 wide) moves to 32 in, 22 under the time row. From 17 under the command bar: the plain time row 24 tall (its text 3 down, the icon 42 in, the time 73 in), rows 17 apart, the button 22 under the row above, the description 15 under the button. The time-change banner's texts start 45 in (the spans at 35 have 10 px of padding), the old time struck through 20 after the new one on the same line, wrapping inside it. A changed place is a banner too (the new place, the old one struck through after it); OST doesn't know an invitation's old place yet, so its place row stays plain.

cal41 (Teams 26334.1703.5459.7547 and OST's harness build of this branch, side by side on testpc2 in Light, Dark and High contrast, 2026-12-21 05:02-05:22 UTC): the time row, the time banner, the place row, Hide meeting info (folding the place row away, the time row's icon turning to info) and the description line up with Teams' within a pixel. OST's --activity-calendar-test logged rows 24, 41 and 54 tall and the button 64 in and 165 wide (Show meeting info 32 in, 170 wide), as Teams. Measured and fixed after it: the column 16 under the command bar's line in Light and Dark (OST was 1 px low), and 1 px right and down in High contrast, as Teams' page is; the command bar's line rgba(37, 36, 35, 0.14) in every theme; the folded time row's info glyph and the place's pin drawn at 20 px (Teams' 16 x 16 and 14 x 16 glyphs); High contrast's button 22 in to its label and 18 after the chevron (179 wide); the description's links #0000EE / #E49FFF / #FFFF01. Still different: the description's icon. Teams draws a bullet list with its second and third rows indented, which matches none of Fluent 1.1.347's 20 px icons (337 compared); reading its SVG path from Teams' page will name it. Teams also shows an Add an agenda row under the description, which isn't part of this task.

cal42 (2026-12-21 07:36-07:46 UTC, Teams 26334.1703.5459.7547 in Light and OST's build of 456714c00 in three themes, testpc2): after cal41's fixes OST's rows sit where Teams' do (the banner 166-217, the pin 240-255, Hide meeting info 281, the description 15 under it; High contrast 1 px further right and down, as Teams), the buttons 165 / 170 wide (High contrast 179 / 184), the links Teams' colours. The description's icon, read from Teams' page as SVG: a 20 px bullet list whose second and third rows are indented (dots of radius 1 at (3, 5.5), (7, 9.5) and (7, 13.5); 1 px bars from 6 and from 10 to 18). No file in microsoft/fluentui-system-icons draws it (GitHub's code search for its paths finds none), so OST draws its own from that geometry (icons/text-bullet-list-indent-20.svg, desktop/assets/NOTICE.md), checked at 20 px against Teams' picture. The button's chevron is 9 x 5, 11 after the label and centred on it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An invitation's page beside Activity shows its details as Teams 26334 does: the time row or the time-change banner, the place row (its booked rooms too), Hide meeting info folding the place row away (the time row's icon turning to info), and the description with Teams' glyph and link colours. Compared side by side with Teams in Light, Dark and High contrast (cal40, cal41, cal42).
<!-- SECTION:FINAL_SUMMARY:END -->
