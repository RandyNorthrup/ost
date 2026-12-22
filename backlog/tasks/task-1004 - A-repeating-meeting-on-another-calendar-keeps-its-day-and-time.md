---
id: TASK-1004
title: A repeating meeting on another calendar keeps its day and time
status: In Progress
assignee:
  - '@claude-coverage'
created_date: '2026-12-22T16:48:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A new event saved to another of your calendars (the event form's calendar picker, through Graph) was sent with its times in UTC. For a repeating event Graph then reads the repeat in UTC too: a weekly meeting whose UTC date differs from its local date (an evening meeting west of UTC, an early morning east of it) repeats on the wrong weekday, the repeat's start date doesn't match the first meeting's, and every occurrence moves by an hour when daylight saving time starts or ends. An all-day event went as midnight to midnight UTC.

Affects 0.6.0 to 0.6.2. Fixed for 0.6.3: such events go in the form's own time zone, as local times, so the weekdays, the start and end dates and the time of day are the ones the form shows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new event on another calendar is sent with local times in the form's time zone (Windows zone name), timed or all day, repeating or not
- [ ] #2 A weekly repeat keeps its weekday in that zone and its range's start and end dates are local dates that match the first meeting
- [ ] #3 When the form has no zone, the calendar's own zone is used; a zone OST can't name fails with a message, never UTC
- [ ] #4 Tests cover a Wednesday 17:00 Pacific weekly, an early morning in Asia/Tokyo, a daily repeat across the March and November changes, an all-day event and a half-hour zone (Asia/Kolkata), red-drilled against the old code
- [ ] #5 Other requests that send a repeat or an all-day event are checked for the same mistake
<!-- AC:END -->
