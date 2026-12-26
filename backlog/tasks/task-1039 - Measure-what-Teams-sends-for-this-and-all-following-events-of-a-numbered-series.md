---
id: TASK-1039
title: >-
  Measure what Teams sends for this and all following events of a numbered
  series
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-23T18:58:00Z'
updated_date: '2026-12-25T15:47:00Z'
labels:
  - calendar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's this-and-following edit of a series (EventScope 2 on the occurrence) keeps the series' own rule when only the Start date moves, with the range starting on the occurrence's day. For a numbered range ("the first Monday, 12 times") it sends the series' count as read, 12. Nobody has seen what Teams 26334 sends there: the count left after the occurrences before it, or the series' own count again. Until it is measured the pattern is right and the count is open (2026-12-23).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In Teams 26334 on your own calendar, a numbered relative monthly series made through Graph (12 times) is edited this and all following from a later occurrence, once with only its title changed and once with its Start date moved; the UpdateCalendarEvent body Teams sends and Graph's masters afterwards (both series' ranges and counts) are recorded
- [ ] #2 OST sends the same count Teams does, pinned by a request test with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 cal61 (testpc2, Teams desktop 26334.1708.5530.6563, test2's own calendar, read back through Graph, then deleted: left=0). A numbered weekly series made through Graph (Tuesdays 10:00 Pacific, 12 times from Dec 1) was edited 'this and all following' from the Dec 22 occurrence, with only its title changed and saved. Teams sent one UpdateCalendarEvent, after 6 ExpandCalendarEvent and 6 GetCalendarEvent requests; the runner kept only the ids of its body, not the range fields. Graph's masters afterwards: the original now runs Dec 1 to Dec 15 with an end date (3 occurrences), and a new series, renamed, runs from Dec 22 with an end date of Feb 16, 2027 (9 occurrences). So the 12 are kept, but both halves become end-date ranges, not numbered ones. Still open for #1: a relative monthly series, the Start date moved, and the body's range fields.

T1 D1/D2 (calendar agent, 2026-12-25 12:08-12:14 UTC, testpc2, Teams desktop 26334, OST Test 2's own calendar, Pacific): two numbered relative monthly series made through Graph (fourth Thursday, 12 times, from Thu Dec 24 2026), each edited 'Edit this and all following events' from the Jan 28 occurrence and saved; Teams' UpdateCalendarEvent captured whole, Graph's masters read back, then deleted (left=0). Files: ~/.cache/ost-agents/calendar/t1/audit/t1/d1_*, d2_*.
- D1, title only: Teams sent EventScope 2 with Subject only, no Recurrence. Exchange split the series itself: the old one now ends 2026-12-24 (endDate), the new one runs from 2027-01-28, still relative monthly fourth Thursday, its count turned into endDate 2027-11-25 (the original 12th date). So the 12 in all are kept, and the new half is an end-date range, as cal61 found for a weekly series.
- D2, Start date moved to Feb 4 2027: Teams sent EventScope 2 with Start/End 2027-02-04 13:00-13:30 and Recurrence RelativeMonthlyRecurrence {DayOfWeekIndex First, DaysOfWeek Thursday, Interval 1} with NoEndRecurrence {StartDate 2027-02-04}. Graph: old series ends 2026-12-24; the new one from 2027-02-04, first Thursday, noEnd. Teams takes the place from the new Start ("Occurs every first Thursday. Choose an end date." in its form) and drops the count: the end somebody set is gone, and its form only says "Choose an end date".
- What OST sends, read from the code (update_event_request / ews_kept_recurrence; main 83c5ac166 and the day-of-month choices task's head f250b9a63):
  - D1: the same as Teams. A title-only edit leaves recurrence_changed false, so no Recurrence goes; EventScope 2 and the subject only. Exchange makes the same split (same on main and with 1098).
  - D2 on main: the rule kept as read, RelativeMonthly Fourth Thursday, NumberedRecurrence 12 from 2027-02-04 (the first meeting then falls on Feb 25, not Feb 4, and 12 more meetings: 13 in all).
  - D2 with the day-of-month choices task's change (startMoved, relative_place from the new Start): RelativeMonthly First Thursday from 2027-02-04 as Teams, but NumberedRecurrence 12, the series' whole count: 13 in all, where Exchange's own split (D1) keeps 12.
- Suggestion for #2: keep the user's end, not Teams' noEnd: the count LEFT (12 minus the occurrences before the split, here 11), so the two halves still make 12 as D1's split does; and the form shows it before saving ("Occurs every first Thursday, 11 times"). Where OST does that instead of Teams' noEnd, the PR says so. If the coordinator prefers Teams' way, the form must at least show "No end date" before saving, since that drops an end somebody set.

Decision (coordinator, 2026-12-25 12:2x UTC): for a this-and-following edit with the Start moved, OST sends the count LEFT (the series' count minus the occurrences before the split; 11 in D2), and the form shows it before saving ("…, 11 times"). Teams' silent noEnd loses an end somebody set, so here OST is better on purpose; the PR body says where and why it differs from Teams. When the moved Start lies past the last remaining date (0 or fewer left), the form says so and nothing is sent. Its own small PR under this task, after the day-of-month choices task's PR (which already makes the place follow the new Start: on main the D2 case starts on Feb 25 instead of Feb 4).

#2 under way (calendar agent, 2026-12-25 14:5x UTC; branch task-1039-count-left on the day-of-month choices task's head, 2e886ba49, not pushed). Rust: update_event_request, this and all following of a kept numbered series: NumberOfOccurrences = count minus the occurrences before the occurrence's own day (Graph originalStart, else start, in the series' zone; series_days counts the pattern's days as Exchange does); new Start after the last meeting -> KEPT_COUNT_GONE, nothing sent. Form: keptRepeatText {count, split} -> "11"/"0"/""; the sentence and Outlook's time line add ", 11 times" / ", once" / none left. Tests: calendar_count_left_tests.rs (days per pattern kind, the left table, D2 request test 11, moved-past-end sends nothing), net/moved_start tests 12 -> 11, backend_calendar_logic, tst_calendar_kept_words.qml (6 QML drills red). Rust tests, clippy and two Rust drills wait for a box.
<!-- SECTION:NOTES:END -->
