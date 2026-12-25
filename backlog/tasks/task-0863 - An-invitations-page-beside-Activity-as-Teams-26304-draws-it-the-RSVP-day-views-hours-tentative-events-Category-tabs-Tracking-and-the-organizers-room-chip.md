---
id: TASK-0863
title: >-
  An invitation's page beside Activity as Teams 26304 draws it: the RSVP day
  view's hours, tentative events, Category, tabs, Tracking, and the organizer's
  room chip
status: Done
assignee:
  - '@claude'
created_date: '2026-12-17T06:24:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - parity
  - desktop
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured 2026-12-17 06:15-06:23 UTC on testpc2 (Teams 26304.1215.5447.8183, OST Test 2) beside OST (#433's build, testpc1), the same invitation from OST Test 3 and the same organizer meeting with OST Test Room. The RSVP popover matches (its header, the day view with both meetings, Notify organizer on, the email, Accept / Tentative / Decline, 355 wide). What differs: Teams' day view scrolls to an hour before now (10 PM with the now line, the meetings at 11 PM), OST's starts at the meetings' hour with the now line at its top edge; Teams draws a meeting you haven't answered with a hatched edge, OST a solid one; the page's command bar has Category (None) after Show as; its tabs are Chat, Shared, Details, Recap and +2 (OST: Chat, Details, Scheduling Assistant); a Tracking pane at the right lists the organizer and attendees with their responses. On the organizer's own page (Calendar, the meeting opened) the room is a chip with its availability under its name ("Available") and a remove x.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The RSVP popover's day view opens half an hour before the meeting (today's too), as Teams', and a meeting you haven't answered has Teams' hatched edge
- [x] #2 An invitation's page beside Activity has Teams' command bar (Category after Show as), tabs (Chat, Shared, Details, Recap, the rest under +n) and Tracking pane, checked side by side
- [x] #3 The organizer's page shows the room chip with its availability and removes it as Teams does (the update sent), checked live
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (cal-room-chip, 2026-12-17; measured in cal30/cal30b on testpc2, Teams 26304):
- AC #3: Outlook's page lists all its places as chips (OutlookPlaceChip): a room's with its 28 px #5B5FC7 circle (14 px door), name 12/16 and free/busy 10/14 ('Available' #0E700E Light, #54B054 Dark and High contrast), any other place's with its name at 15; the pill #FFFFFF / #292929 with a #E0E0E0 / #525252 edge; a 20 px remove x 8 after the text, 11 from the end; chips 4 apart. High contrast checked against Teams' own shell (black app bar, yellow Tracking avatar): the hosted form keeps the dark chip there. A removed room goes into Outlook's update (RemovedResources and the remaining Resources); Teams' own request is still to be captured (its x answers only a trusted click; a synthetic one opens the room's card: 'Available all day • Meeting room for 6 people', Overview / Details).
- AC #1: the RSVP day view of a meeting today starts an hour before the popover opened; Light: the view #FAFAFA, the invitation #E8EBFA with a 4 px brand edge hatched while unanswered or tentative, the day's other events #F0F0F0 with a #616161 edge (Dark and High contrast to measure).
- AC #2 (part): on the page beside Activity an invitation's Show as works (saved at once) and Category ▾ follows it. Still to build: the tabs (Chat, Shared, Details, Recap, +n) and the Tracking pane, from the cal31 measurement.

cal32 (testpc2, Teams 26304, 2026-12-18 18:30-18:45 UTC; test3 invites test2; Light, Dark, High contrast):
- AC #1: Teams starts the day view half an hour before the meeting, today's too: opened at 10:33 AM Pacific, a 12:30 PM invitation's view starts at 12 PM with now out of sight above (the earlier 'an hour before now' had the meeting half an hour before now). The events' grid is 253.47 of the 320.47 view (52 for the hours, a 15 px scroll gutter); events share all of it but its last 16 px (two side by side 118.73 apart, one 237.47); a tile's text 8 in and 12 narrower, its lines 18 apart: the title wrapped over what the place and someone else's organizer leave, all in the title's colour; another event's title #616161. Teams shows the day's other events only once the calendar has loaded (its first open showed the invitation alone). Built in rsvp_day.mjs (cal-room-chip).
- AC #2, measured, still to build: the tabs Chat, Shared, Details (selected), Recap, Meeting Whiteboard, +1 (its menu: Q&A), Add a tab; +1 14 px #616161 / #ADADAD / white, Add a tab 14/600 #424242 / #D6D6D6 / white (OST: Chat, Details, Scheduling Assistant). The title 18/700 #242424 / white, whole at 445 px (OST elides it). Join without an icon, 96 wide. Tracking: 32 px photos, an attendee who hasn't answered 'No response' (OST: 'Unknown'). An updated invitation's new time in a yellow banner, the old one struck through.
- AC #3: OST's side wasn't captured in cal32 (the runner put the chip meetings on Saturday 12-19, outside the Work week the harness loaded); Teams' side and its removal request as in cal30/cal31.

cal33 (testpc2, OST only, 2026-12-18 21:10-21:24 UTC; #728's build of a8751942c; test accounts, all deleted after):
- AC #3 checked live: the room chip's page opened in Light, Dark and High contrast (OST Test Room, Available, 162 wide; Teams' 164), side by side with cal30's Teams captures; OST's removal sent the update (Graph after: the room gone from the attendees and the place, Microsoft Teams Meeting left). Still different, for the next pull request: Teams' room glyph is a filled door (OST: door-20's outline), and Teams' Tracking lists the room under Accepted (OST lists the people only).
- AC #1 checked live: Activity's RSVP popover for a 3:30 PM invitation starts at 3 PM, the invitation (unanswered, hatched) and the busy block side by side. From the side by side with cal32, built after it: the hour labels centred over the hours' column just under their line (Teams' glyphs 5 px below it), dashed half-hour lines (3 on, 2 off), a tile's lines cut at a word without an ellipsis, a 1 px white outline in High contrast.

cal34 (testpc2, Teams 26334.1703.5459.7547, 2026-12-19 03:30-03:43 UTC; test accounts, deleted after; Light, Dark, High contrast):
- AC #2, the invitation's page beside Activity: tabs Chat, Shared, Details, Recap, Meeting Whiteboard, +1 (Q&A), Add a tab, as on 26304; labels 14/20 #424242, the picked one 600 #242424 with a 3 px #5B5FC7 line 8 in; +1 #616161; the tabs 2 after the whole title (448 of a 1112 px page). Join 96x32 #5B5FC7, 14/600, no icon. Tracking 234 wide, its rows where OST's are; an unanswered attendee 'No response'. An updated invitation's time row is a banner: #FFFEF5 / #4C4400 / black, a 1 px #FDE300 / #FDEA3D / white edge, radius 3, a 16 px calendar, the new time 14/500 then the old one struck through, #817400 / #FEEE66 / white. Teams' event (mt v2.0) has no old time: it comes with the Activity item (read in cal35).
- The organizer's page: the command bar as on 26304 (from Series on, Teams' items 3 to 5 px further right: text widths). Tracking lists the room under its answer: a 20 px door on #5B5FC7 / #7F85F5 / #FFF200 (white / #242424 / black), its name alone #616161 / #ADADAD / white; group headings 12/600 #707070 / #999999 / #999999. The room chip's glyph is Fluent's filled conference room at 14.
- Built on cal-invite-page: the tabs (from the meeting's chat: SkypeTeamsProperties cid, else the join link), Shared, Add a tab on the meeting chat, 'No response', the room in Tracking, Join without its icon, the title and Tracking widths, the chip glyph, the banner (its old time to come).

cal36 (OST on testpc2, 2026-12-19 11:40-11:54 UTC, a harness build of cal-invite-page with #770; test accounts, deleted after; Light, Dark, High contrast):
- AC #2 side by side with cal34: the invitation's page beside Activity opened cal36's update each time; its tabs (Chat, Shared, Details, Recap, Meeting Whiteboard; Q&A fits in OST's page, 41 px wider than Teams' 1112, where Teams shows +1), Join without its icon, the whole title, Tracking 234 wide with 'No response' match. Still different: the page's details (Teams: the time row or its banner, the place with its icon, Hide meeting info; OST: its filled read-only fields), and the banner's old time: the update's Activity item has none in its templateParameters ({}) or location (the new DateTimeRange only); Activity now keeps the whole activityContext and the harness logs it, to read next.
- The organizer's page (checked opened): the chip 'OST Test Room, Available' 162 wide; Tracking's room under 'Accepted: 1' with Teams' door and colours in all three themes; the headings' colours set to Teams 26334's (#707070 / #999999 / #999999).

cal38 (testpc2, WSL only, 2026-12-20 18:14-18:23 UTC; test5 invited by test6, moved 19:00-19:30 to 19:30-20:00 UTC, deleted after): the old time Teams' banner strikes through comes with the Activity item's link: its context query value is JSON, {providerType, calendarType, conversationId, notification: {type: 1, data: {oldTime: {startTime, endTime}}}}. The update mail says the same (Graph eventMessageRequest, fullUpdate: previousStartDateTime 19:00, previousEndDateTime 19:30). Built: activity_meeting.mjs reads it from the link (with tests); the page's banner shows it.

cal39 (testpc2, WSL only, 2026-12-20 19:33-19:40 UTC; test5 invited by test6, moved 21:00-21:30 to 21:30-22:00 UTC, deleted after): Activity's page for the update showed the banner in Light, Dark and High contrast (ACTCAL open … "banner": true), its colours, edge and the struck-through old time as Teams 26334's in cal34. Where it sits (under OST's own read-only fields) and how wide it is follow the page's details area, which a follow-up task covers. AC #2 checked: the command bar (cal32, cal34), the tabs and Tracking (cal36) and the banner (cal39) side by side with Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. An invitation's page beside Activity as Teams 26304: the RSVP popover's day view opening half an hour before the meeting with Teams' hatched edge for unanswered ones (73c968743, b66ae7bbf), the command bar with Category after Show as, Teams' tabs and the Tracking pane, and the organizer's room chip with its availability, removable with the update sent (a74f7eb09). Checked live (cal32-cal39). The page's details area still differs from Teams' and is left to a follow-up task, as the notes say.
<!-- SECTION:FINAL_SUMMARY:END -->
