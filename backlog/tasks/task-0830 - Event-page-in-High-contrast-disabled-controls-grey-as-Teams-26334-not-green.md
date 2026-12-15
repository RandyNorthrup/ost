---
id: TASK-0830
title: 'Event page in High contrast: disabled controls grey as Teams 26334, not green'
status: To Do
assignee: []
created_date: '2026-12-15T12:24:00Z'
labels:
  - calendar
  - theme
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On an event's page in High contrast, OST draws its disabled controls in Windows' high contrast green: the "Microsoft Teams meeting" toggle and its label, and "Sensitivity", are #3FF23F (f20h_812_page, 2026-12-15 12:16 UTC / 04:16 PT, #616's build, OST Test 2). Teams 26334's High contrast draws the same disabled toggle and label grey: the label #5C5C5C-ish, the knob #5C5C5C on #141414 (t3h_page, 2026-12-12, OST Test 2; Dark the same). Found in TASK-0812's check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The page's disabled controls (the Teams meeting toggle and its label, Sensitivity) take Teams' High contrast greys (measured from its DOM)
- [ ] #2 Compared side by side with Teams desktop 26334 in High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
