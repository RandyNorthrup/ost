---
id: TASK-0863
title: >-
  An invitation's page beside Activity as Teams 26304 draws it: the RSVP day
  view's hours, tentative events, Category, tabs, Tracking, and the organizer's
  room chip
status: To Do
assignee: []
created_date: '2026-12-17T06:24:00Z'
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
