---
id: TASK-1364
title: >-
  Calendar: an event's start and end times read right on the day the clocks go
  forward
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-28T01:45:00Z'
updated_date: '2026-12-28T01:50:00Z'
labels:
  - bug
  - calendar
  - desktop
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the page of a personal event the Start time and End time boxes, and their lists, make each time of day on today's date. On the day the clocks go forward that date has no 2:00 AM and no 2:30 AM, so the boxes and the lists say 3:00 AM and 3:30 AM instead, for an event on any date: 3:00 AM and 3:30 AM are there twice, and picking the first of them sets 2:00 AM. Found by running all tests at other dates: test_a_times_list of tst_personal_event_page_keys.qml is red all day on 14 March 2027 in Los Angeles.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Boxes and lists show all 48 half hours, each once, whatever today is
- [x] #2 The page's tests pass on 14 March 2027 in Los Angeles at several hours, and one fails there without the change
- [x] #3 The app's other time lists are checked for the same
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Labels from a fixed day; run the page's tests on the day of the change in Los Angeles, with and without it; read the other lists.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Page (qml) and one other test, 28 December 2026. Runs on Qt 6.11.2, offscreen, the clock set with libfaketime.
- Cause: PersonalEventPage.qml made its labels with withMinutes(new Date(), m), setHours on today's date. They come from clockTime(m) now, on 1 January 2000, as OofPage and CalendarView do it. What a pick sets is still made on the event's own date.
- #1 #2, Los Angeles on 14 March 2027: at 00:30, 01:59 and 13:00 of that day test_a_times_list is red on main ('on the time it has: on "2:00 AM"') and green with the change. Green both ways at 23:30 the evening before, on 15 March and on 7 November 2027. On an ordinary day no test can tell the two apart.
- How it was found: every test run at eight moments between 28 December 2026 and 29 February 2028, on main at 364f89fac. Rust: 6,877 tests, none depends on the date. node: 876 tests, none (ci_guard's --perf-t0 test is red under libfaketime only, as its script starts without LD_PRELOAD and sees the real time). QML: 2,034 tests in 277 files, this one and the two files of TASK-1363.
- #3: read all of the app's half-hour lists. None other makes labels on today's date. Those that list a day you pick (pausing notifications, a custom status, a scheduled message, a reminder) show 3:00 and 3:30 twice when it's the day of the change; both entries are the same moment, so left as they are.
- Also here: test_discard_by_mouse of tst_create_team_dialog_keys.qml was red once in CI (Qt 6.10.2): no question after a click on Cancel. Cause not found. It isn't the question before it still closing: Qt gives the focus back only after the question and its scrim are gone, and the test waits for that focus. The test now says whether the click or the question went missing.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The event page's start and end times and their lists are labelled from a fixed day, so they are right on the day the clocks go forward too. The one fault left after running all tests at eight dates.
<!-- SECTION:FINAL_SUMMARY:END -->
