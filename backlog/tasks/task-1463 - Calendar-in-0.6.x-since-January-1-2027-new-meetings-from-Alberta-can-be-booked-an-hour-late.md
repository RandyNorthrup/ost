---
id: TASK-1463
title: >-
  Calendar in 0.6.x: since January 1, 2027, new meetings from Alberta can be
  booked an hour late
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2027-01-01T02:40:00Z'
updated_date: '2027-01-01T02:40:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In OST 0.6.x a computer set to Alberta's time (America/Edmonton) or the Northwest Territories' gives its new meetings a wrong time zone since January 1, 2027: Teams' key MountainStMexico.

These places keep UTC-6 all year since November 2026 and have no key of their own in Teams' list, so OST looks for one that keeps the same time. It compares the zones over the current year. In 2026 none matched there, and the calendar took Saskatchewan's (UTC-6). In 2027 the first match in the list is MountainStMexico. Teams' list maps it to Chihuahua (UTC-6), but Windows means Mazatlan (UTC-7) by it. Which of the two Teams reads is untried; if it's Windows', the meeting is booked an hour late.

Only 0.6.x has this. Main isn't affected: it compares the zones from now on and prefers the plain UTC offsets (TASK-1011). From 2028 on 0.6.x would find the right key again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On the 0.6 line a computer set to America/Edmonton gets CentralAmericaSt (UTC-6 all year in both lists) in 2027, never MountainStMexico; the keys of all other zones stay as they are
- [ ] #2 The tests of the time zone keys pass with the computer's clock in 2026, 2027, 2028 and 2029
- [ ] #3 The fix is out in a 0.6 release, and its changelog says who was affected
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. In keeps_same_time's second step (this year's winter and summer offsets) put the Etc/ zones first, as in the first step. 2. The two tests that named Alberta's key for 2026 take it from the year. 3. A run of the library's calendar and time zone tests, those of the keys also with the clock in four years.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: the change and both tests, one commit for the 0.6 line. Zones with a key that fits never get as far as this comparison (Yukon, Mexico, Morocco and Kazakhstan among them).
Seen on the way in 0.6.x, by reading, and not part of this task. A webinar or town hall from British Columbia names Pacific Time as its zone, an hour off in winter since November 2026, while the moment itself is right: solved on main with TASK-1011. Meeting search and the attendance report name Pacific and Mountain Time for British Columbia and Alberta from a fixed list: solved on main with TASK-1121.
A computer set to America/Chihuahua always sends MountainStMexico, which is its own key in Teams' list. Whether Teams reads that key as Chihuahua (UTC-6) or as Windows' Mazatlan (UTC-7) still has to be seen in Teams.
<!-- SECTION:NOTES:END -->
