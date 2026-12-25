---
id: TASK-1154
title: 'Calendar: Remove end date can be reached with the options pane open'
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T14:18:00Z'
labels:
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the event form's time panel (Outlook's, on your own calendar) the repeat row draws Until's date at x 573 and Remove end date at x 672, on one line, from wider measurements (cal54pre). With the options pane open the panel's inner Flickable is 659 wide, so Remove end date is outside it and nobody can click it; Teams 26334 wraps that row onto two lines in a narrow panel (T1, testpc2, 2026-12-25: row 2 holds the weekday circles plus Until [date] and the bin). Found by the calendar agent with TASK-1147's QML test, which closes the pane to reach it. Also: the row's other controls (Repeat every's number, the unit, the weekday circles, Remove end date) have no Tab stop or Enter/Space (TapHandler only); TASK-1147 gave Until and Choose an end date theirs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the options pane open, every control of the repeat row (number, unit, weekdays, Until, Remove end date) lies inside the time panel and can be clicked, laid out as Teams 26334 lays out a panel that narrow (measured)
- [ ] #2 Repeat every's number, the unit, each weekday circle and Remove end date are Tab stops with Fluent's focus outline, and Enter/Space act on them
- [ ] #3 A QML test with real input clicks Remove end date with the pane open and works the row from the keyboard, each red with its fix taken out
<!-- AC:END -->
