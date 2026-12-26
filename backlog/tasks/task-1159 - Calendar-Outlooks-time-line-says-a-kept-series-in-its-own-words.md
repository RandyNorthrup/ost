---
id: TASK-1159
title: 'Calendar: Outlook''s time line says a kept series in its own words'
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T14:59:00Z'
updated_date: '2026-12-26T03:05:00Z'
labels:
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In Outlook's form (an event on your own calendar) the time line under the date reads a series kept as read (TASK-1065) in the form's lossy words: a fourth-Thursday series says "Occurs day 28 of every month from 1:00 PM to 1:30 PM effective …", which is false; the repeat list's sentence already says it in Teams' words through the calendar backend (keptRepeatText). Found with TASK-1039's drill output (calendar agent, 2026-12-25).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Outlook's time line says a kept series as Teams 26334's Outlook form says it (measured: a relative monthly, a relative yearly and a numbered series), never the form's lossy reading
- [x] #2 A QML test reads the time line for a kept relative series, red with the lossy words back
- [x] #3 The form's own time line says a monthly series by date in Teams' words ("Occurs on day 28 of every month", tl1's r4), and a series every 2 or more months or years says Teams' sentence, never "every month" or "every year"
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Rust (src/api/calendar.rs): kept_series_rule, the rule a save sends for a kept repeat (kept_ews in Graph's words, else the rule as read) with `last`, the day of a numbered relative rule's last meeting (Outlook's "until").
2. The desktop: CalendarBackend.keptSeriesRule (the same arguments as keptRepeatText), CalendarView.keptSeriesRule.
3. MeetingForm.timeLine: a kept rule by the week of the month says Outlook's words (tl1's pictures: "Occurs every fourth Thursday", "Occurs every last Thursday", "Occurs every year on the fourth Thursday of January"), its effective day and until from that rule; a kept one Outlook's words aren't measured for (a count, two weekdays) says Teams' sentence (the repeat box's); any other rule keeps the form's words.
4. Tests: tst_calendar_kept_words.qml (the time line, red with the lossy words back), calendar_kept_rule_tests.rs and backend_calendar_logic.rs (the rule and its last day).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 (calendar agent): no code before Teams' words are measured. Known so far:
- OST's "Occurs day %1 of every month" (MeetingForm timeLine, TASK-0271) is OST's own guess: TASK-0271 measured Teams' Outlook form with a weekly series only (winpc 2026-11-24).
- Outlook's locale bundle (owa.consolidated.hostedcalendar.runtime, en) holds only: 'on day {0} of every month', 'on day {0} of every other month', 'on day {0} of every {1} months', 'Occurs {0}', 'Occurs {0}.', 'Occurs {0} until {1}', 'Occurs {0} until', 'Occurs {0} {1} {2}', 'Occurs {0}. Choose an end date.'; nothing for a relative day or a count.
- Teams' time line for relative series, read in cal62c (testpc1, Teams 26334, 2026-12-24): 'Occurs every first from 9:00 AM to 9:30 AM effective Mon 2/1/2027' (a set of weekdays) and 'Occurs every second Monday from 9:00 AM to 9:30 AM effective Mon 2/8/2027'.
- To read (slot tl1, a Teams slot of the calendar agent): the fourth Thursday, the last Thursday, the fourth Thursday of January yearly, day 28 monthly, the fourth Thursday 12 times; each the Edit series time line and the repeat panel's sentence.

2026-12-26 (calendar agent), Teams 26334.1708.5530.6563's own time line, read in tl1's pictures (testpc1, OST Test 1, Pacific; each series made through Graph from Thu 2027-01-28, opened with Edit series, "You're editing the series."), word for word; the repeat panel's sentence read the same through the page:
- relativeMonthly fourth Thursday: "Occurs every fourth Thursday from 9:00 AM to 9:30 AM effective Thu 1/28/2027"
- relativeMonthly last Thursday: "Occurs every last Thursday from 10:00 AM to 10:30 AM effective Thu 1/28/2027"
- relativeYearly fourth Thursday of January: "Occurs every year on the fourth Thursday of January from 11:00 AM to 11:30 AM effective Thu 1/28/2027"
- absoluteMonthly day 28: "Occurs on day 28 of every month from 12:00 PM to 12:30 PM effective Thu 1/28/2027"
- relativeMonthly fourth Thursday, numbered 12: "Occurs every fourth Thursday from 1:00 PM to 1:30 PM effective Thu 1/28/2027 until Thu 12/23/2027"

2026-12-26 (calendar agent), built (a5f068271):
- kept_series_rule (src/api/calendar.rs) gives the rule a save sends for a kept repeat (kept_ews in Graph's words, else the rule as read) and `last`, the day of a numbered relative rule's last meeting; the desktop reaches it as CalendarBackend.keptSeriesRule / CalendarView.keptSeriesRule, so the time line and the save read one rule.
- MeetingForm.timeLine: a kept rule by the week of the month says the words above (relativeMonthly every month with one weekday: "Occurs every fourth Thursday"; relativeYearly: "Occurs every year on the fourth Thursday of January"), effective its start, until its endDate or, numbered, its last meeting ("until Thu 12/23/2027" for the 12 above). Other kept relative shapes say Teams' repeat-box sentence (keptRepeatText), not the form's lossy words; any other rule keeps the form's own words.
- Kept shapes whose Outlook words are not measured, so they say the repeat-box sentence: a relative monthly every 2 or more months (no slot reads one; Outlook's bundle has nothing for it), and a set of weekdays by the week of the month (cal62c's read above, "Occurs every first …", names no weekday).
- Tests: tst_calendar_kept_words.qml test_the_time_line_says_a_kept_series_in_outlooks_words (7 rows: the fourth, the last, the fourth of January and the 12 above, an end day, every 2 months, two weekdays) and test_a_weekly_series_keeps_the_forms_words; Rust a_kept_rule_for_the_time_line_names_its_last_meeting (2027-12-23 for the 12 above) and a_kept_repeat_gives_the_rule_its_save_sends.
- GitHub at a5f068271: harness-tests (run of 9a4fb2d687) "BASE OK: 5730 ran, 0 failed"; qml-tests "all 134 QML test files passed"; clippy (run 51879045236) workspace and desktop "Finished", 0 warnings, exit 0.
- Drills: lossy-back (no kept rule; local qml-tests, LA) red in all 7 rows, e.g. Actual "Occurs day 28 of every month from 9:00 AM …"; no-last (GitHub) "RED: api::calendar::kept_rule_tests::a_kept_rule_for_the_time_line_names_its_last_meeting" at calendar_kept_rule_tests.rs:912 (tl1's 12); before-start-counted (GitHub) RED at :919, "2027-02-25" for a start after its month's meeting.

2026-12-26 (calendar agent), AC #3 (908680b31), the form's own heads in MeetingForm.timeLine against Teams 26334's measured time lines:
- "Occurs on day %1 of every month": measured (tl1's r4 above); it said "Occurs day %1 of every month", OST's guess.
- "Occurs every <weekday>" (weekly, one day, every week): measured ("Occurs every Thursday from 10:30 AM to 11:00 AM effective Thu 12/24/…", cal62b, 2026-12-24; the spec's "Occurs every Tuesday from 3:00 PM to 3:30 PM effective Tue 11/24/2026 until Tue 12/15/2026").
- "Occurs every <month> <day>" (yearly): measured ("Occurs every December 24 from 10:30 AM to 11:00 AM effective Thu 12/24", cal62b; Teams' form has no interval with year).
- Not measured: "Occurs every day", "Occurs every N days", "Occurs every N weeks on …", weekly on more than one day, and every 2 or more months or years. The last two now say Teams' sentence (summary, the repeat box's) instead of the false "every month"/"every year" head, until a slot reads Outlook's words; tl2's rows have no such series.
- Tests: tst_calendar_kept_words.qml test_a_monthly_series_by_date_says_its_interval (on day 28; every 2 months on day 28; every 2 years on January 28), 19/19 local in LA and UTC; qmllint clean on both files.
- Drills (local qml-tests): interval-out (the interval condition removed) red in both interval rows, Actual "Occurs on day 28 of every month from 9:00 AM …" and "Occurs every January 28 from 9:00 AM …"; the old words back red at "on day 28", Actual "Occurs day 28 of every month …".
<!-- SECTION:NOTES:END -->

Built so far (#1012): kept_series_rule gives the time line the rule a save sends, and MeetingForm.timeLine says a kept series by the week of the month, the form's own monthly series by date and a numbered one's last meeting in the words tl1 read for Teams 26334's form; a series every 2 or more months or years says Teams' repeat-box sentence.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Outlook's time line (an event on your own calendar) says a series in Teams 26334's own words, as tl1 read them, instead of the form's lossy reading ("Occurs day 28 of every month" for a fourth-Thursday series).

Changes:
- calendar::kept_series_rule: the rule a save sends for a kept repeat (kept_ews in Graph's words, else the rule as read) with `last`, a numbered relative rule's last meeting; CalendarBackend.keptSeriesRule / CalendarView.keptSeriesRule.
- MeetingForm.timeLine: "Occurs every fourth Thursday", "Occurs every last Thursday", "Occurs every year on the fourth Thursday of January", with the effective day and until from the kept rule ("until Thu 12/23/2027" for 12 meetings).
- The form's own monthly words "Occurs on day N of every month"; every 2 or more months or years says Teams' repeat-box sentence instead of a false "every month" / "every year"; kept shapes Outlook's words aren't read for (a count, a set of weekdays) say the same.

Tests: tst_calendar_kept_words.qml (7 kept rows, a weekly one, 3 by-date rows); Rust a_kept_rule_for_the_time_line_names_its_last_meeting and a_kept_repeat_gives_the_rule_its_save_sends. Red drills: no kept rule, no `last`, a start after its month's meeting counted, the interval condition out, the old "Occurs day" words. GitHub: harness-tests 5730 ran 0 failed, all 134 QML files, clippy clean.
<!-- SECTION:FINAL_SUMMARY:END -->
