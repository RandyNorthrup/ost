---
id: TASK-0805
title: >-
  New meeting form: the time row and formatting buttons run past the form on an
  800 px window
status: Done
assignee:
  - '@claude'
created_date: '2026-12-14T04:30:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - calendar
  - layout
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
At OST's narrowest window, 800x600 (current main, with #543's merged detector), New meeting's form (MeetingForm, the native form) runs its time row past the form's edge. The start date, start time, the arrow, end date, end time, the duration, then the All day switch and label need about 680 px, more than the form's 726 px of room less its margins, so "All day" is cut ("text runs past the side of a list", All day at x 765, 34.9 of its 41.7 px shown). The body's formatting buttons also run past the details box: undo and redo are cut off at the window's edge. Found 2026-12-14 04:27 UTC (2026-12-13 20:27 PT) on testpc2 as OST Test 2 (--cal-overlaps, cal19 = main + #543); not at 820x600 or wider.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 At 800x600 and wider, nothing in the New meeting form runs past the form or a box (the --cal-overlaps check: 0 on form and assistant)
- [x] #2 The time row and the formatting buttons wrap onto a second line when they don't fit, and their boxes grow with them
- [x] #3 Checked in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live (2026-12-14 11:29-11:32 UTC / 03:29-03:32 PT, cal21 = this branch, testpc2 WSL, OST Test 2, 800x600, Light): --cal-overlaps over the 13 surfaces: 0 findings, form 0 and assistant 0 (main had form 1 here); the form's capture (f16_form_l) shows the time row wrapped, All day on its own line under the dates, nothing past the form's edge. Dark and High contrast live (2026-12-15 14:56-15:02 UTC / 06:56-07:02 PT, cal21, testpc2 WSL, OST Test 2, 800x600, --cal-theme): form 0 and assistant 0 in both (captures f23_f578d_ov-form, f23_f578h_ov-form: the time row, All day under the dates, nothing past the form's edge). The two other findings in both, Work week's and Week's "text runs past the window", are a long-titled test event's title inside its clipped tile at the window's edge (the grid, not this form). AC #3 checked.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. New meeting's form fits at 800x600 and wider: the time row and the formatting buttons wrap onto a second line and their boxes grow with them. --cal-overlaps found 0 on the form and the assistant at 800x600 in Light (2026-12-14; main had 1) and in Dark and High contrast (2026-12-15), on the calendar agent's build cal21 (testpc2, OST Test 2).
<!-- SECTION:FINAL_SUMMARY:END -->
