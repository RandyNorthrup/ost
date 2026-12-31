---
id: TASK-1441
title: >-
  Calendar: your event with nobody invited says Delete, not Cancel meeting, on
  its page, as Teams 26334
status: To Do
assignee: []
created_date: '2026-12-31T17:39:00Z'
updated_date: '2026-12-31T17:56:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Your own event's page in Teams 26334 has Delete (a bin alone, no word) while nobody is invited; OST's has Cancel in words, and its dialog says "Cancel meeting" and that attendees are told, though there are none. Teams shows no Share on an event of yours that isn't a Teams meeting, OST always does. Read on testpc2 as OST Test 5: an event of its own (2026-12-30: Event, Series, Delete, Duplicate event, Free, Reminder, Categories, Not private, Print), a Teams meeting nobody is invited to (slot s1021, 2026-12-31: Event, Series, Delete, Share, Duplicate event, Busy, Reminder, Categories, Not private, Apps, Print; Delete 32 x 32, #424242). With attendees Teams says Cancel (TASK-0271).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The page of your event with nobody invited has Delete as Teams has it, a series' too; with attendees it stays Cancel
- [ ] #2 What Teams asks after Delete (one event, a series, one of a series) is read in Teams, and OST asks the same
- [ ] #3 Share is on the bar only where Teams has it
- [ ] #4 Compared side by side with Teams desktop in Light, Dark and High contrast, the captures named in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To read in the next slot of ours that has Teams' calendar open anyway, on an event of the test account's own with no guests: what Teams asks after Delete (then Escape). Neither s1422b nor s0857s fits: the first drives OST and Graph only, the second reads the search and makes no events. In the same look, in Month view beside another reading: the width of the coloured bar on the left of an event, which was measured in Week only (6 px, slot s1021) and which OST now uses in Month too (TASK-0800).
<!-- SECTION:NOTES:END -->
