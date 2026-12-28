---
id: TASK-1291
title: >-
  Calendar: a monthly or yearly series' day choices in Set recurrence are one
  Tab stop that Tab enters and leaves
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-27T06:18:00Z'
updated_date: '2026-12-28T09:41:00Z'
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
- [x] #1 In Set recurrence with Month and with Year, Tab from Repeat unit lands on the picked day choice, and the next Tab leaves the choices for the next stop; Shift+Tab the same way back. Up and Down move between the choices, Space or Enter picks, as now
- [x] #2 A test of the Tab round through the day choices (Month and Year), red on both Qt versions before the fix (6.10 sticks on the choice, 6.11 skips it) and green on both after, with a red drill
- [ ] #3 Only if TASK-1161's second Orca run confirms it: a changed Start date is announced (its new value spoken), as End date's is
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find why Tab stays on the choices (done: Set recurrence had no other Tab stop; TASK-0857.01 adds them). 2. A test of the Tab round for Month and Year on both Qt versions, with red drills (done). 3. After TASK-1161's second Orca run: if a changed Start date isn't spoken, announce its new value as End date's is, with a test; otherwise close #3 as not confirmed.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: not the group of day choices. Set recurrence had no other Tab stop (Repeat every, the unit list, End date, Remove, Cancel and Save weren't stops), so Tab from the choices came round to them again: Orca's "stays on On day 21". TASK-0857.01's stops fix it; the group was right.
- #2's words "6.11 skips it" were wrong: that came from a fault in my first test, which opened a new meeting, and that offers no day choices. Qt 6.10 and 6.11 did the same thing, Tab stayed on the choice.
- Test: tst_calendar_repeat_choices, test_set_recurrence_day_choices_are_one_tab_stop (month by place, month by date, year). On main without the fix it is red on 6.10 and on 6.11, 3 of 3 rows each; with it green on both.
- Drills with the fix in: the choices as stops of their own, and the group no stop at all; both red in all three rows and in test_the_choices_are_one_keyboard_group.
- #3 waits for TASK-1161's second Orca run.

2026-12-28 (calendar agent): #3 is still open. In the second run with a real screen reader (Orca, linuxlt, 07:53-07:58 UTC) the walk didn't reach Start date, so it neither confirms nor refutes that a changed date is spoken; in the first run the change was silent, but there the focus was given by the test and not by Tab. The next run is the one in TASK-1161's notes.
<!-- SECTION:NOTES:END -->
