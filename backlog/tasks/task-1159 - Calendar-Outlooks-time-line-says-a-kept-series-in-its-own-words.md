---
id: TASK-1159
title: 'Calendar: Outlook''s time line says a kept series in its own words'
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T14:59:00Z'
updated_date: '2026-12-26T00:27:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26 (calendar agent), Teams 26334.1708.5530.6563's own time line, read in tl1's pictures (testpc1, OST Test 1, Pacific; each series made through Graph from Thu 2027-01-28, opened with Edit series, "You're editing the series."), word for word; the repeat panel's sentence read the same through the page:
- relativeMonthly fourth Thursday: "Occurs every fourth Thursday from 9:00 AM to 9:30 AM effective Thu 1/28/2027"
- relativeMonthly last Thursday: "Occurs every last Thursday from 10:00 AM to 10:30 AM effective Thu 1/28/2027"
- relativeYearly fourth Thursday of January: "Occurs every year on the fourth Thursday of January from 11:00 AM to 11:30 AM effective Thu 1/28/2027"
- absoluteMonthly day 28: "Occurs on day 28 of every month from 12:00 PM to 12:30 PM effective Thu 1/28/2027"
- relativeMonthly fourth Thursday, numbered 12: "Occurs every fourth Thursday from 1:00 PM to 1:30 PM effective Thu 1/28/2027 until Thu 12/23/2027"
<!-- SECTION:NOTES:END -->
