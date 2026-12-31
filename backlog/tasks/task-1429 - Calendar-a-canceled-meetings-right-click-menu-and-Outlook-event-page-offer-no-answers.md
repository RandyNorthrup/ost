---
id: TASK-1429
title: >-
  Calendar: a canceled meeting's right-click menu and Outlook event page offer
  no answers
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-31T10:51:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the organizer has canceled a meeting you were invited to, OST's card and Teams' event page offer only Remove. The tile's right-click menu and Outlook's event page still offer Accept, Decline, Tentative (Follow, RSVP with note) and Propose new time, and Teams refuses each of them. Teams' own code (Outlook's calendar, which draws both) leaves them out and puts Remove event in Delete's place.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The right-click menu on a canceled invitation has no Accept, Decline, Tentative and Propose new time; Forward and the rest stay
- [ ] #2 In Delete's place that menu has Remove event, which takes the event out of the calendar without a question
- [ ] #3 Outlook's event page of a canceled invitation has no answer buttons, no answer menu, no RSVP with note and no Propose new time, and Remove event in Delete's place
- [ ] #4 An occurrence of a series canceled as a whole says Remove series in both places and removes the series
- [ ] #5 Teams' real menu on a canceled invitation was seen and OST's has the same entries
<!-- AC:END -->
