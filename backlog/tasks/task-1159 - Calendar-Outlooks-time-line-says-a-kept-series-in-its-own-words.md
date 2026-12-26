---
id: TASK-1159
title: 'Calendar: Outlook''s time line says a kept series in its own words'
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T14:59:00Z'
updated_date: '2026-12-26T00:44:00Z'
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
- [ ] #1 Outlook's time line says a kept series as Teams 26334's Outlook form says it (measured: a relative monthly, a relative yearly and a numbered series), never the form's lossy reading
- [ ] #2 A QML test reads the time line for a kept relative series, red with the lossy words back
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
<!-- SECTION:NOTES:END -->
