---
id: TASK-0463
title: >-
  Calendar and time zones: series edits keep their hour across DST, DST-safe
  calendar grid, local all-day dates, Events zone keys
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T02:15:00Z'
updated_date: '2026-12-03T02:15:00Z'
labels:
  - calendar
  - review
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review batch Q1 (overall-verified batch 3): H5.1 series master projected with the occurrence's fixed offset (subject-only summer edit moves the series 1 h; EWS, personal, channel); H5.2a-e CalendarView day index/minutes across DST, mini-calendar week count, personal all-day floating, Theme.qml date-only parsed as UTC; H5.3 Events zone keys (8 of 25 mapped miss, unmapped send UTC); M5b cached UTC zone on failure; M9e non-Exchange iCalUId chars; M9f mt_event utcOffset on UTC fallback and isAppointment for MRI-only personal meetings; M9j mini-calendar binding broken by its arrows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A subject-only edit to a recurring series in summer keeps the series' start hour (EWS, personal and channel paths)
- [ ] #2 Calendar week/month grids place events on the right day and hour in DST transition weeks
- [ ] #3 Date-only strings and personal all-day events show on their own local date in every time zone
- [ ] #4 Every IANA zone maps to a valid events_tz key, with a coverage test
- [ ] #5 A failed time zone lookup is not cached as UTC
- [ ] #6 Non-Exchange iCalUIds are accepted; mt_event's utcOffset matches the zone it sends
- [ ] #7 The mini calendar keeps following the toolbar after its own arrows are used
- [ ] #8 DST unit tests for Los Angeles, Berlin and Sydney, plus JS tests run in several time zones
<!-- AC:END -->
