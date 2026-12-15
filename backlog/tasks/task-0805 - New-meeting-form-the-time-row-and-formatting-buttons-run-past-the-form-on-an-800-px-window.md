---
id: TASK-0805
title: >-
  New meeting form: the time row and formatting buttons run past the form on an
  800 px window
status: In Progress
assignee: []
created_date: '2026-12-14T04:30:00Z'
updated_date: '2026-12-15T12:25:00Z'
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
- [ ] #3 Checked in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live (2026-12-14 11:29-11:32 UTC / 03:29-03:32 PT, cal21 = this branch, testpc2 WSL, OST Test 2, 800x600, Light): --cal-overlaps over the 13 surfaces: 0 findings, form 0 and assistant 0 (main had form 1 here); the form's capture (f16_form_l) shows the time row wrapped, All day on its own line under the dates, nothing past the form's edge. Left: AC #3, the form at 800x600 in Dark and High contrast (the 2026-12-15 12:11 run opened Outlook's New event, not this form).
<!-- SECTION:NOTES:END -->
