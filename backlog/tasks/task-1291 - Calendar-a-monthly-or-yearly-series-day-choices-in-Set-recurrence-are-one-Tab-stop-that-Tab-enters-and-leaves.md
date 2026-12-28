---
id: TASK-1291
title: >-
  Calendar: a monthly or yearly series' day choices in Set recurrence are one
  Tab stop that Tab enters and leaves
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-27T06:18:00Z'
labels:
  - calendar
  - accessibility
  - qml
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In Set recurrence with Month (or Year), the day choices ("On day 21", "On the third Thursday", …; RepeatChoiceList, a RovingColumn, TASK-1098) should be one Tab stop, as a radio group is: Tab lands on the picked choice and the next Tab leaves for End date. They aren't, and the two Qt versions fail differently. Live (TASK-1161's Orca run, 2026-12-27, Qt 6.10 on Linux): the first Tab landed on "On day 21" (Orca: "On day 21 not selected radio button.") and the next five Tabs stayed there, a keyboard trap. Laptop (Qt 6.11, tst_dialog_field_keys): a Tab round from Repeat every goes Repeat unit, End date, Remove, Cancel, Save, never reaching the day choices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In Set recurrence with Month and with Year, Tab from Repeat unit lands on the picked day choice, and the next Tab leaves the choices for the next stop; Shift+Tab the same way back. Up and Down move between the choices, Space or Enter picks, as now
- [ ] #2 A test of the Tab round through the day choices (Month and Year), red on both Qt versions before the fix (6.10 sticks on the choice, 6.11 skips it) and green on both after, with a red drill
- [ ] #3 Only if TASK-1161's second Orca run confirms it: a changed Start date is announced (its new value spoken), as End date's is
<!-- AC:END -->
