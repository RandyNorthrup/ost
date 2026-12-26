---
id: TASK-1154
title: 'Calendar: Remove end date can be reached with the options pane open'
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T14:18:00Z'
updated_date: '2026-12-26T05:51:00Z'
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
- [x] #1 With the options pane open, every control of the repeat row (number, unit, weekdays, Until, Remove end date) lies inside the time panel and can be clicked, laid out as Teams 26334 lays out a panel that narrow (measured)
- [x] #2 Repeat every's number, the unit, each weekday circle and Remove end date are Tab stops with Fluent's focus outline, and Enter/Space act on them
- [x] #3 A QML test with real input clicks Remove end date with the pane open and works the row from the keyboard, each red with its fix taken out
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26 (calendar agent), #1025 at 3a1de0f6c:
- #1: with the options pane open the time panel is 659 wide. Below 715.71 the repeat row goes on two lines, as Teams 26334 lays out a panel that narrow (measured): Repeat every, the number and the unit first; then the weekday circles from 18.67, and Until's date at 352.67 with Remove end date after it. Test: tst_calendar_repeat_row's test_remove_end_date_is_inside_the_panel_with_the_pane_open, which clicks it.
- #2: Interval, the unit, each weekday and Remove end date are Tab stops with Fluent's outline. Space or Enter opens the menu, toggles the day or removes the end. Removing the end from the keyboard puts the focus on "Choose an end date", and a date picked there puts it on Until. A click moves no focus. Tests: test_the_repeat_row_works_from_the_keyboard, test_a_click_moves_no_focus.
- #3: 13 red drills, each failing the test it should: no wrap; Interval without a Tab stop; the unit without Enter; a weekday without a Tab stop; a weekday without Space; a weekday without its outline; Remove end date without a Tab stop; Remove end date without Enter; either focus move left out (two); the focus moved on a click too; Interval's or the unit's menu closing with the focus lost (two).
- Runs at 3a1de0f6c's tree: all 140 QML test files passed (run 51902917717); harness tests 5830 run, 0 failed (run 51902887700).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The repeat row in an event's time panel fits a panel narrowed by the options pane: it goes on two lines as Teams 26334 lays it out, so Remove end date can be clicked. Its controls are Tab stops with Fluent's outline that act on Space and Enter, and the focus follows a removed or picked end. Tested in QML with real input, with 13 red drills (#1025).
<!-- SECTION:FINAL_SUMMARY:END -->
