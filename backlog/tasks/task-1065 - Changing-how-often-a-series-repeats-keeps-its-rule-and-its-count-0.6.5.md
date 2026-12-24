---
id: TASK-1065
title: Changing how often a series repeats keeps its rule and its count (0.6.5)
status: To Do
assignee: []
created_date: '2026-12-24T05:30:00Z'
labels:
  - calendar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Changing only how often a series repeats (its interval) or its start, in OST from 0.5.0 to 0.6.4, rewrites the series rule: fromGraph reads a relativeMonthly or relativeYearly pattern ("fourth Thursday") as a day of the month, and drops a numbered end ("12 times"), so the save sends "every 2 months on day 24, no end" (TASK-1015 slot cov1015, 2026-12-24 04:50 UTC, testpc2, OST Test 2: leg O1 on main f1f242f55, Graph after the edit absoluteMonthly interval 2 dayOfMonth 24, range noEnd). A weekly x10 series becomes endless the same way. An ordinary save (recurrenceEdited false) is safe: no Recurrence is sent.

Teams 26334 for the same edits keeps the rule and the count (UpdateCalendarEvent, legs R and N): RelativeMonthlyRecurrence DayOfWeekIndex Fourth, DaysOfWeek Thursday, Interval 2 with NumberedRecurrence NumberOfOccurrences 12 StartDate 2026-12-24; WeeklyRecurrence Thursday FirstDayOfWeek Sunday Interval 2 with NumberedRecurrence NumberOfOccurrences 10 StartDate 2026-12-24.

For 0.6.5, from 0.6.4 (14861816f): only the kept rule, its Rust part and the three flags (read, intervalSet, rangeSet), set from the existing Set recurrence dialog; no new panel and no new texts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Only the interval or the start changed: the series keeps its own pattern (relativeMonthly, relativeYearly, weekly days) and its own range kind (numbered count, end date, no end) with the new interval or start
- [ ] #2 An end set or removed in the dialog sends the form's range; a changed unit or changed weekdays send the form's rule, as before
- [ ] #3 All three ways out do it: Outlook's UpdateCalendarEvent, the personal account's update, and a channel meeting's changes
- [ ] #4 Where the dialog or summary would still describe the rule wrongly, the save does not silently do what it says; an existing sentence (meeting_info.rs's relative ones) is used where there is one
- [ ] #5 Tests against the bodies Teams sent in legs R (fourth Thursday x12, interval 2) and N (weekly x10, interval 2), with red drills: without read, and without the range kind
- [ ] #6 CHANGELOG line for users
<!-- AC:END -->
