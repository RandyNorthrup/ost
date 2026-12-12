---
id: TASK-0742
title: >-
  Calendar card: Join, Chat and More for every Teams meeting, including ones
  made in Outlook or through Graph
status: To Do
assignee: []
created_date: '2026-12-12T07:10:00Z'
labels:
  - calendar
  - card
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The card of "OST audit meeting" (a Teams meeting created through Graph: isOnlineMeeting, onlineMeetingProvider teamsForBusiness) in Teams 26334: 389 x 148 with its button row 12 under the organizer line: Join (80 x 32, left corners round) and its ▾ (24), Chat 81 x 32 and More options 32 x 32 (outlined #D1D1D1, 14/600, 8 apart). OST's card for it is about 389 x 105 with no buttons: details.teamsMeeting is !!ev.join_url, and the calendar list (parse_mt_events) fills join_url only from skypeTeamsMeetingUrl, which this meeting doesn't carry (OST's event page, fed by the detail, does show Join and Chat). Take the join link from where Teams' card takes it (check which field the list has: the online meeting's join URL, or fall back to the detail) so the card, the tile and the reminders get it. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Teams meeting made in Outlook or through Graph shows Join ▾, Chat and More on its card as in Teams
- [ ] #2 Join on that card joins the meeting
- [ ] #3 A unit test covers a list entry that is an online meeting without skypeTeamsMeetingUrl
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
