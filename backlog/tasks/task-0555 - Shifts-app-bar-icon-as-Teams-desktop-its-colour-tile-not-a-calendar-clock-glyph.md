---
id: TASK-0555
title: >-
  Shifts' app-bar icon as Teams desktop: its colour tile, not a calendar-clock
  glyph
status: To Do
assignee: []
created_date: '2026-12-05T10:26:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0554 against Teams desktop on testpc1 (2026-12-05, ost-test1). Teams desktop draws Shifts in the app bar as its own colour icon: a filled purple rounded square with a white clock hand. It looks the same selected or not, apart from the selection bar. OST draws the Fluent calendar-clock-20 glyph (filled when selected, since TASK-0554). Reference crop: the teamsref551 scratch folder (shifts-rail-crop-3x.png).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Shifts' app-bar button shows the same icon as Teams desktop, selected and not, checked side by side
<!-- AC:END -->
