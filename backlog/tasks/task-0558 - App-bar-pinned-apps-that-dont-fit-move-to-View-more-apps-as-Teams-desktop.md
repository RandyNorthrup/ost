---
id: TASK-0558
title: 'App bar: pinned apps that don''t fit move to View more apps, as Teams desktop'
status: To Do
assignee: []
created_date: '2026-12-05T15:04:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0556 in Teams 26334's code (async-entry module 221020, the app bar context): the bar measures which tiles fit (visibilityVector → setOverflowIndex); locked and pinned apps past overflowIndex leave the bar and join View more apps (overflowItems = the sorted apps from overflowIndex on, minus the app in use and anchored ones), and picking one of them hoists it under the bar's last tile until another app is picked. OST's rail shows every pinned app and clips the ones that don't fit in a short window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a window too short for every pinned app, the ones that don't fit are in View more apps and the bar shows the rest, as Teams desktop does, checked side by side
- [ ] #2 Picking such an app shows it under the bar's tiles until another app is picked
<!-- AC:END -->
