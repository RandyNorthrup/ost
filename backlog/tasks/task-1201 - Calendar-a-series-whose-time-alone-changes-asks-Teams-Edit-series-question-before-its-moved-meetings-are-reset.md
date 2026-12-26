---
id: TASK-1201
title: >-
  Calendar: a series whose time alone changes asks Teams' Edit series question
  before its moved meetings are reset
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-26T07:58:00Z'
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
- [ ] #1 Saving a whole series whose start or end time changed, its repeat untouched, asks Outlook's Edit series question first (Save, Cancel), as Teams 26334 does (tl2 X2); a change of title or other fields only asks nothing (X1); Cancel sends nothing
- [ ] #2 What OST's save of a time-only change sends and does to the series' moved meetings and its count, read back through Graph (measured, test accounts); where it resets them, the question's words are true for OST too
- [ ] #3 A QML test: the question for a time change of a series, none for a title change, nothing sent on Cancel; red with the fix taken out
<!-- AC:END -->
