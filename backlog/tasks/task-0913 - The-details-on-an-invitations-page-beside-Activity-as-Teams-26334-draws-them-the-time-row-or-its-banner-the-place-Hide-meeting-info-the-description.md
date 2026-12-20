---
id: TASK-0913
title: >-
  The details on an invitation's page beside Activity as Teams 26334 draws them:
  the time row or its banner, the place, Hide meeting info, the description
status: To Do
assignee: []
created_date: '2026-12-19T12:02:00Z'
labels:
  - desktop
  - parity
  - calendar
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On an invitation's page beside Activity (TASK-0863), Teams 26334 shows its details area differently from OST (cal34 Teams on testpc2, cal36 OST, 2026-12-19, side by side in Light, Dark and High contrast). Teams, from the top under the command bar: the time row (a 16 px calendar icon, "Friday, December 18, 2026 9:30 PM - 10:00 PM" 14/500), which on an updated invitation is the yellow time-change banner with the old time struck through; the place row ("Microsoft Teams Meeting", its 16 px location icon, #616161); a "Hide meeting info" button (outlined, brand text, ^); then the meeting's description. OST shows its own filled read-only fields (grey boxes) there.

cal34's dumps (the calendar agent's audit folder, cal34_<theme>_page.json) hold every element's box, font and colour for the three themes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An invitation's page beside Activity shows its time row (or the time-change banner), its place row and Hide meeting info with Teams 26334's icons, fonts, colours and spacing, then the description
- [ ] #2 Hide meeting info folds the meeting's join details as Teams does, and Show meeting info brings them back
- [ ] #3 Compared side by side with Teams 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh)
<!-- AC:END -->
