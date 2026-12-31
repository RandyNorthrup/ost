---
id: TASK-1441
title: >-
  Calendar: your event with nobody invited says Delete, not Cancel meeting, on
  its page, as Teams 26334
status: To Do
assignee: []
created_date: '2026-12-31T17:39:00Z'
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
