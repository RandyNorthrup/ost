---
id: TASK-1096
title: New event's repeat offers a number with year; Teams' form has none
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T12:01:00Z'
updated_date: '2026-12-25T15:47:00Z'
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
- [ ] #2 A series read with a yearly interval above 1 says so (every 2 years) and keeps it when edited, on your calendar (refused with the kept-repeat message where Outlook can't send it), a team's and a personal account's
- [ ] #3 Teams' panel with year is confirmed with its unit menu closed (cal62b's check, 2026-12-24) and its version recorded
- [ ] #4 QML or node tests pin the hidden number for year and the kept words, with a red drill
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. With the day-of-month choices task (branch task-1098-relative-repeat): the time panel and Set recurrence hide the number while a year repeats every year; picking year sets interval 1.
2. A series read every 2 years keeps its number shown and kept (Outlook refuses a yearly count; the kept-repeat message).
3. Tests for the hidden number and the kept words, with a red drill; #3 from rel1's step T or a later read.
<!-- SECTION:PLAN:END -->
