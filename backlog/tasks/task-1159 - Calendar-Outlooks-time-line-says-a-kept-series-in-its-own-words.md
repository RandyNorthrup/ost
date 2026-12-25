---
id: TASK-1159
title: 'Calendar: Outlook''s time line says a kept series in its own words'
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T14:59:00Z'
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
