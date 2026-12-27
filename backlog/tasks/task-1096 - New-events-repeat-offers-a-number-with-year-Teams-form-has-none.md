---
id: TASK-1096
title: New event's repeat offers a number with year; Teams' form has none
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T12:01:00Z'
updated_date: '2026-12-26T23:41:00Z'
labels:
  - desktop
  - calendar
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's New event form (calrel1, 2026-12-24, testpc1/test1: y_form.png, y_form.ui) shows no Interval when the unit is year: 'Repeat every [year]' and the choices On December 24 / On the fourth Thursday of December / On the last Thursday of December. OST's time panel (MeetingForm everyBox, 1-10) and its Set recurrence dialog (Repeat every, 1-99) keep the number for year, so a new yearly series can be sent every N years, which Teams' form can't make and Outlook's UpdateCalendarEvent can't send. A series that already repeats every two years (made in Outlook or through Graph) must keep that, and its words must say so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With year, New event's time panel and Set recurrence show no number, as Teams' form; a new yearly series is every year
- [x] #2 A series read with a yearly interval above 1 says so (every 2 years) and keeps it when edited, on your calendar (refused with the kept-repeat message where Outlook can't send it), a team's and a personal account's
- [x] #3 Teams' panel with year is confirmed with its unit menu closed (cal62b's check, 2026-12-24) and its version recorded
- [ ] #4 QML or node tests pin the hidden number for year and the kept words, with a red drill
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. With the day-of-month choices task (branch task-1098-relative-repeat): the time panel and Set recurrence hide the number while a year repeats every year; picking year sets interval 1.
2. A series read every 2 years keeps its number shown and kept (Outlook refuses a yearly count; the kept-repeat message).
3. Tests for the hidden number and the kept words, with a red drill; #3 from rel1's step T or a later read.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
State check 2026-12-26 (main 169e81628): the code is 62ff4be9d.
- #2: the words in tst_calendar_repeat_row.qml test_the_row_and_the_time_line_name_a_count_other_than_one ("every 2 years"); kept when edited: your calendar in tst_calendar_repeat_choices.qml ("absY every 2: untouched") and calendar_kept_rule_tests.rs a_series_as_the_form_sends_it_goes_or_is_refused (the kept-repeat message where Outlook can't send it); a team's and a personal account's in src/api/calendar.rs a_yearly_repeat_is_converted_only_where_the_rule_is_new.
- #3: read again from the 2026-12-24 18:12 UTC capture (testpc1, Test 1, Teams 26334.1708.5530.6563), the unit menu closed: "Repeat every [year]", no number box, then On December 24, On the fourth Thursday of December, On the last Thursday of December.
Open: #1 and #4, one QML test: with year and a count of 1 neither the time panel nor Set recurrence shows its number, a series read every 2 years shows it, and picking year sets 1; with a red drill. No slot.
<!-- SECTION:NOTES:END -->
