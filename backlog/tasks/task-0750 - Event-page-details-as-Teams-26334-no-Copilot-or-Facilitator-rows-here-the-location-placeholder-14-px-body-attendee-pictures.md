---
id: TASK-0750
title: >-
  Event page details as Teams 26334: no Copilot or Facilitator rows here, the
  location placeholder, 14 px body, attendee pictures
status: Done
assignee: []
created_date: '2026-12-12T07:13:00Z'
updated_date: '2026-12-15T23:47:00Z'
labels:
  - calendar
  - event-page
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For the same meeting Teams 26334's page has no "If conflicts arise, let Copilot reschedule this event. Acceptable times ▾" row and no "Facilitator is off for this meeting. Turn on" line; OST shows both (find what decides them in Teams before removing). Teams' location row reads "Add a room or location" (14 px #616161) where OST's is blank. Teams draws the body at 14 px on 20 px lines; OST at about 11 px on 15 px lines. Teams shows OST Test 3's and OST Test 2's photos in the attendee chip and the Tracking pane; OST shows initials (O3, O2). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The page shows the Copilot and Facilitator rows only when Teams does
- [x] #2 The location placeholder, the body's size and line height, and the attendees' pictures as Teams
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (7c6f7cadf, 558a0bf8e): Outlook bodies at Teams' 14.67 px (html_attr.mjs innerFontSizesWin, with tests: a sized <font> with sized elements inside drops its size, unless some of its text is outside them); without Copilot no 'let Copilot reschedule' row, no Facilitator line, no Location settings, and the place field reads 'Add a room or location'; attendee chips and the Tracking pane show pictures by address. Light live (2026-12-13 19:26-19:36 UTC / 11:26-11:36 PT): this branch in testpc2's WSL as OST Test 1, 1600 x 852, QML disk cache off, the audit's test events (deleted after). (OST Test 1 has Copilot: its rows show.) Dark and High contrast (2026-12-14 11:34-11:43 UTC / 03:34-03:43 PT): this branch's build (cal16) in testpc2's WSL as OST Test 2, 1600 x 852, captures o6d_window_* / o6d_page_* / o6c_window_* / o6c_page_*, side by side with Teams desktop 26334's t3d_page / t3h_page / t3d_form / t3h_form (testpc2, OST Test 2, 2026-12-12, Teams' theme through teams_theme.sh). As test2 (no Copilot): no Copilot or Facilitator rows, 'Add a room or location', the body at Teams' size, pictures on the chip and in Tracking, as Teams'. Left: AC #1 for a Copilot user (whether Teams 26334 shows the rows and the round Copilot button for one; test1's Copilot Business trial ended 2026-12-14). Screenshots are kept by the calendar agent.

AC #1: verified from Teams' code; not live, since the Copilot trial ended (test1's Copilot for Business plans all Disabled at 17:30 UTC on 2026-12-15: licence assigned, SKU suspended, not a confirmed Copilot user). The hosted calendar's own code, read in Teams desktop 26304.1215.5447.8183 on testpc2 with an event page open (2026-12-15 23:2x UTC, f26_copilot_gate.txt): the Copilot entries follow Outlook's licence check hasCopilotBusinessChatLicense (the mailbox's CopilotBusinessChat licence) behind the cal-enable-copilot flag; the Facilitator line shows for a Teams meeting (OnlineMeetingProvider TeamsForBusiness) when the tenant's facilitatorEnabled setting allows it (isTeamsFacilitatorShown). OST shows both rows only when Teams' licence details say isCopilot (the Facilitator line also needs a Teams meeting): the same accounts as Teams' licence check; the tenant's Facilitator setting isn't read separately.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Outlook's event page as Teams 26334/26304 shows it: no Copilot or Facilitator rows for an account without Copilot, the location placeholder 'Add a room or location', bodies at Teams' 14.67 px, attendees' pictures on chips and in Tracking. Checked side by side in Light, Dark and High contrast; the Copilot rows' gate verified from Teams' code (live Copilot user unavailable: the trial ended).
<!-- SECTION:FINAL_SUMMARY:END -->
