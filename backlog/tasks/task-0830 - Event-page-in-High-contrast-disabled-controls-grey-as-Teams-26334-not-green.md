---
id: TASK-0830
title: 'Event page in High contrast: disabled controls grey as Teams 26334, not green'
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-15T12:24:00Z'
updated_date: '2026-12-31T17:42:00Z'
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
- [x] #2 Compared side by side with Teams desktop 26334 in High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in Teams 26334 in slot s1021 (2026-12-31), the Teams switch of your own meeting that is one already, and its label: Light #BDBDBD on #F0F0F0, Dark and High contrast the same #5C5C5C on #141414, no edge. Built: Theme's hostedDisabled and hostedBgDisabled, used by the page's switches, their labels, Acceptable times, the command bar's buttons and Sensitivity. Dark's track was #3D3D3D in OST.
Open: Sensitivity isn't on your own meeting's page in Teams, only on an invitation's, so its grey was not read; OST gives it the same.

Side by side in High contrast (Teams' capture s1021/hc-page.png over OST's page drawn offscreen, 0800/page-side.png with the calendar agent): the switch and its label match. Other things on that page still differ there, because Teams' hosted form keeps Dark's colours: a hint text #999999 (OST white), the fields' lines #ADADAD (OST white), the title's line #7F85F5 while it has the focus (OST #1AEBFF), Scheduler's and Options' words #D6D6D6 (OST white).
<!-- SECTION:NOTES:END -->
