---
id: TASK-1201
title: >-
  Calendar: a series whose time alone changes asks Teams' Edit series question
  before its moved meetings are reset
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-26T07:58:00Z'
updated_date: '2026-12-31T04:03:00Z'
labels:
  - desktop
  - calendar
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tl2 (2026-12-26 07:23 UTC, a Windows test PC, Teams 26334.1708.5530.6563, Test 1's own calendar): series 'x weekly mon' (weekly Monday, 4 times from Mon 2027-02-01, its Feb 15 meeting moved through Graph). Edit series in Teams with only the Start time changed (11:00 AM to 12:00 PM) and then Save brings up Teams' question 'If you changed specific events in the series, your changes will be canceled and those events will match the series again.' (Save, Cancel). On Save, UpdateCalendarEvent sends the times and a Recurrence: WeeklyRecurrence Monday with NoEndRecurrence from 2027-02-01. Graph then reads the Feb 15 meeting as an ordinary occurrence (the moved one is gone) and the series with no end (its 4 meetings dropped). A title-only change of 'y weekly tue' (X1) asked nothing, sent no Recurrence, and y's moved Feb 16 meeting stayed. OST asks its Edit series question only when the repeat itself was edited (MeetingForm primaryAction: recurrenceEdited), so a time-only change of a series saves without a word, and what it does to the series' moved meetings isn't read.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Saving a whole series whose start or end time changed, its repeat untouched, asks Outlook's Edit series question first (Save, Cancel), as Teams 26334 does (tl2 X2); a change of title or other fields only asks nothing (X1); Cancel sends nothing
- [x] #2 What OST's save of a time-only change sends and does to the series' moved meetings and its count, read back through Graph (measured, test accounts); where it resets them, the question's words are true for OST too
- [x] #3 A QML test: the question for a time change of a series, none for a title change, nothing sent on Cancel; red with the fix taken out
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28 (calendar agent): built on Outlook's page (your own calendar's series), where tl2 measured Teams: MeetingForm.resetsSeries. #1's X1 names a title change; a new place asks nothing in OST either (not measured in Teams). A channel meeting's series and a personal account's keep asking for a new repeat only: Teams' own form for them isn't read. Tests: desktop/tests/tst_calendar_series_time_question.qml (8), green on Qt 6.10 and 6.11; two drills, each red at its predicted tests: the old rule (the two tests where a new time asks), and the question for every scope (one meeting, this and all following events). Open: #2, live: what OST's save (the times alone, no Recurrence) does to a moved meeting of the series and to its count, read back through Graph; if the moved meeting stays, the question isn't true for OST and the save has to follow Teams' (the times with a Recurrence), or the question goes.

2026-12-31 (slot s1201, 03:50 UTC, OST Test 3's own calendar, nobody invited; build d93dbe3aa6, TASK-1094's branch, which sends the same for a new time or title of a series in a zone OST knows): #2 measured, read back through Graph. Two weekly series of four Mondays from February 1, 2027, one meeting of each moved by hand first (February 15). Another time for all events (11:00 to 12:00): February 15 went back into the series at the new time, the moved meeting was gone. Another title for all events: February 15 stayed where it had been moved to. Both kept their rule and their number of four. A series that ends by a date wasn't measured. Both series deleted, read back as gone.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Giving a whole series on your own calendar another start or end time asks Outlook's "Edit series" question first, as Teams 26334 does; another title or place asks nothing, and Cancel sends nothing. Measured on a test account: OST's save with a new time does put a meeting moved by hand back into the series, so the question's words are true for OST too; a new title leaves such a meeting where it is. The series' number of meetings stays. A channel meeting's series and a personal account's still ask only for a new repeat, because Teams' own form for those hasn't been read.
<!-- SECTION:FINAL_SUMMARY:END -->
