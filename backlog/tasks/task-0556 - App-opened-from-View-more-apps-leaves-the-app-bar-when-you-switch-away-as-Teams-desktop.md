---
id: TASK-0556
title: >-
  App opened from View more apps leaves the app bar when you switch away, as
  Teams desktop
status: To Do
assignee: []
created_date: '2026-12-05T13:35:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0555 on testpc1 (Teams 26334, ost-test1, 2026-12-05): open Shifts from View more apps and it takes the bar's extra slot under the divider, selected. Pick Calendar and Teams drops Shifts from the bar at once. OST keeps it there unselected (AppRail.qml openApp/openedEntries keep it in 'opened'). Check Teams' code for the hoisted tile's lifetime before changing it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Switching from an app opened from View more apps to another app removes it from the app bar as Teams desktop does, checked side by side
<!-- AC:END -->
