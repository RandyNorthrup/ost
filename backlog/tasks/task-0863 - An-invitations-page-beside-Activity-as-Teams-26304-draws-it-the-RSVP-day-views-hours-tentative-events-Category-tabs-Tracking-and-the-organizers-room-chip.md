---
id: TASK-0863
title: >-
  An invitation's page beside Activity as Teams 26304 draws it: the RSVP day
  view's hours, tentative events, Category, tabs, Tracking, and the organizer's
  room chip
status: To Do
assignee: []
created_date: '2026-12-17T06:24:00Z'
updated_date: '2026-12-17T18:40:00Z'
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
- [ ] #1 The RSVP popover's day view opens at the hour before now, as Teams', and a meeting you haven't answered has Teams' hatched edge
- [ ] #2 An invitation's page beside Activity has Teams' command bar (Category after Show as), tabs (Chat, Shared, Details, Recap, the rest under +n) and Tracking pane, checked side by side
- [ ] #3 The organizer's page shows the room chip with its availability and removes it as Teams does (the update sent), checked live
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (cal-room-chip, 2026-12-17; measured in cal30/cal30b on testpc2, Teams 26304):
- AC #3: Outlook's page lists all its places as chips (OutlookPlaceChip): a room's with its 28 px #5B5FC7 circle (14 px door), name 12/16 and free/busy 10/14 ('Available' #0E700E Light, #54B054 Dark and High contrast), any other place's with its name at 15; the pill #FFFFFF / #292929 with a #E0E0E0 / #525252 edge; a 20 px remove x 8 after the text, 11 from the end; chips 4 apart. High contrast checked against Teams' own shell (black app bar, yellow Tracking avatar): the hosted form keeps the dark chip there. A removed room goes into Outlook's update (RemovedResources and the remaining Resources); Teams' own request is still to be captured (its x answers only a trusted click; a synthetic one opens the room's card: 'Available all day • Meeting room for 6 people', Overview / Details).
- AC #1: the RSVP day view of a meeting today starts an hour before the popover opened; Light: the view #FAFAFA, the invitation #E8EBFA with a 4 px brand edge hatched while unanswered or tentative, the day's other events #F0F0F0 with a #616161 edge (Dark and High contrast to measure).
- AC #2 (part): on the page beside Activity an invitation's Show as works (saved at once) and Category ▾ follows it. Still to build: the tabs (Chat, Shared, Details, Recap, +n) and the Tracking pane, from the cal31 measurement.
<!-- SECTION:NOTES:END -->
