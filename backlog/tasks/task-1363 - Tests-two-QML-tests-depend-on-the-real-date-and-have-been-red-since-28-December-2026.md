---
id: TASK-1363
title: >-
  Tests: two QML tests depend on the real date and have been red since 28
  December 2026
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-28T00:11:00Z'
updated_date: '2026-12-28T00:13:00Z'
labels:
  - bug
  - testing
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since 00:00 UTC on 28 December 2026 two QML test files fail whatever a change touches, so CI is red on main and on every PR. tst_nested_taps_joins shows the week of Monday 28 December 2026 with a now of its own, but the calendar scrolls to the real time once today is in the week shown, and the tile is out of view at most hours. tst_nested_taps_touch_and_list has a call from 20 December 2026: from the eighth day on the call's row says the date in the account's format, which the test doesn't give, and the row isn't found.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both files pass whatever the real date and hour are, shown with today's date in UTC and with later dates at several hours
- [x] #2 Both causes are named in the notes, each with the run that shows it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Give the calendar test a week that can't hold today, the call a time counted back from now; run both on other dates with faketime.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests only, 28 December 2026. All runs on Qt 6.11.2, offscreen.
- Seen on main with TZ=UTC on 28 December: tst_nested_taps_joins 1 to 3 tests red, tst_nested_taps_touch_and_list 1 red. With a time zone where it was still the 27th, both passed.
- #2, joins: CalendarView's scrollMinutes takes the real time once the real today is in the week shown, whatever `now` it's given. Red at 00, 01 and 13 o'clock on that day, green at 09, near the test's 10:00. The test shows Monday 14 December 2026 now. Control: with the clock set to 14 December, 20:00, the changed test is red the same way.
- #2, call row: from the eighth day on CallsView's `when` says the date in the account's format, and the test's account has none. Control: main's test with a format given passes on 28 December with the call of 20 December. The call is two days old now, counted from the real time.
- #1: both files pass with TZ=UTC on 28 December at 00:09, and with faketime on 4 January 2027 at 00:20, 09:00 and 18:30 and on 15 July 2027 at 13:00.
- A small wish for the app, not done here: that the calendar scrolls by the `now` it's given, so a test can pin it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Two QML test files no longer depend on the real date: the calendar one shows a past week, and the call is dated two days back from the real time. Tests only. CI had been red everywhere since 00:00 UTC on 28 December 2026.
<!-- SECTION:FINAL_SUMMARY:END -->
