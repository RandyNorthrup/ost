---
id: TASK-0555
title: >-
  Shifts' app-bar icon as Teams desktop: its colour tile, not a calendar-clock
  glyph
status: In Progress
assignee:
  - '@claude-t555'
created_date: '2026-12-05T10:26:00Z'
updated_date: '2026-12-05T13:10:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find how Teams desktop draws Shifts' app-bar tile (its bundles on testpc1 and the live app bar).
2. Make OST draw the same from the app's definition at run time; no Microsoft artwork in the repo.
3. A test that fails without the fix.
4. Live: OST on linuxlt against Teams desktop on testpc1, Shifts selected and not.
<!-- SECTION:PLAN:END -->
