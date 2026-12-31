---
id: TASK-1039
title: >-
  Measure what Teams sends for this and all following events of a numbered
  series
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-23T18:58:00Z'
updated_date: '2026-12-31T01:20:00Z'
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
- [x] #2 Only the title changed: OST sends what Teams does (no Recurrence). Start date moved: OST sends the number of meetings left and shows it in the form before saving, where Teams silently sends no end (decision of 2026-12-25); pinned by request tests with red drills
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

2026-12-26 (finisher), #2 on main's shape: task-1039-count-left-r1, ported from task-1039-count-left (2e886ba49, 091e20cd2, 717dadec5).
- What it sends: this and all following events of a kept numbered series, its repeat or Start date changed, gets the number LEFT from the occurrence's own day (T1 D2: 11), not the whole 12 again. Only its title changed: no Recurrence, as Teams (T1 D1), and Exchange keeps 12 in all. Where Teams sends no end (T1 D2), OST keeps the end on purpose (decision above): so #2's "the same count Teams does" is met for the title edit, and differs by decision for the moved Start. Not ticked: its words need the coordinator's.
- New since the first version: Outlook's time line says "until" the new series' own last meeting (kept_series_rule with the meetings left; it said the whole series' 12th). Refusals go through for_the_person.
- A channel meeting's series has no "this and all following" (not offered, and the backend refuses it), so its words can't promise a count its save doesn't send.
- QML drills (2026-12-26, each red at its predicted assert, nothing else red): the time line without the count, the rule asked for without the split, the count said for the whole series.
- Rust, cloud run on Ubuntu 26.04, 2026-12-27, on the tree with this and the form's words together: 1199 desktop and 4741 engine tests passed, clippy both ways, qmllint nothing above the baseline, all 168 QML test files on Qt 6.10.2. Six drills, each red at the values predicted before the run: the whole count sent, a Start past the last meeting still sent, the series' zone name not read, the split taken from the occurrence's current start, an all-day day read in the local zone, and the time line's rule with the whole count.
- Not checked: no live save with this build. T1's capture of Teams and Exchange stands for what the service does with the count.

2026-12-27 (finisher), #2 with the coordinator's new words (the note above, "Not ticked: its words need the coordinator's", is settled by them). Evidence:
- Title only: this_and_following_keeps_the_series_own_rule_when_its_start_date_moves (calendar_moved_start_tests.rs), first half. Its first drill stayed green: the test's form carried no repeat, while MeetingForm always sends one, marked as not changed. The test now sends what the form sends; the same drill (an unchanged repeat sent for this and all following events) is then red at the title's assert alone, a monthly repeat where none may go (cloud run, 2026-12-27, all else green).
- Start date moved: this_and_following_from_january_28_moved_to_february_4_sends_11_meetings (calendar_count_left_tests.rs) for the request, tst_calendar_kept_words.qml for the words before saving; their drills are listed above.
- This branch alone, cloud run on Ubuntu 26.04, 2026-12-27: 1198 desktop and 4740 engine tests passed, clippy both ways, qmllint nothing above the baseline, all 173 QML test files (one commit before the changed title test; the test itself ran in the drill's run).
- Open, not part of #2: a live save, read back through Graph. Its steps are written, not run.

2026-12-27 (finisher), put on top of #1117, which changed which fields of an event are asked for:
- One more check in this_and_following_from_january_28_moved_to_february_4_sends_11_meetings: the fields the count is told from (originalStart, originalStartTimeZone) and the people kept (organizer, attendees) are asked for. Red when originalStart isn't, at that check and nowhere else. The title-only drill was run again, red as before.
- Cloud run on Ubuntu 26.04, 2026-12-27, on #1117's branch: 1288 desktop and 4775 engine tests passed, clippy both ways.
- Built so far: #1 and #2 whole; open is one live save read back through Graph.

Live save with OST, 2026-12-28 15:31-15:35 UTC (finisher; test-harness build of main 761bd0da87, before a later change to how a series' zone is found; OST Test 2's own calendar, nobody invited). A monthly series on the fourth Thursday, 12 times from 2026-12-24. The meeting of January 28 opened for this and all following events, its Start moved to February 4: the form said "Occurs every month on First Thursday @ 1:00 PM, 11 times" before saving. Read back through Graph: the new series is on the first Thursday from 2027-02-04, numbered, 11 times; the old one ends with 2026-12-24; 12 meetings in all (December 24, then February 4 to December 2). Both series were deleted afterwards and read back as gone. Not tried live: only the title changed, and a move that leaves no meeting.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
What Teams sends for "this and all following events" of a numbered series is measured and written down (#1), and OST follows the decision taken from it (#2, #1162). With only the title changed it sends no repeat, as Teams does. With the Start date moved it sends the number of meetings left and shows it in the form before saving, where Teams drops the end without a word. When none is left the form says so, and nothing is sent.

Tests: calendar_moved_start_tests.rs, calendar_count_left_tests.rs and tst_calendar_kept_words.qml, each seen red with its fault put back.

Live, on a test account's calendar (2026-12-28): with the Start of the second of 12 monthly meetings moved, Exchange has one old and 11 new meetings, 12 in all, as the form said. Not tried live: only the title changed, and a move that leaves no meeting.
<!-- SECTION:FINAL_SUMMARY:END -->
