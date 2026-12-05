---
id: TASK-0554
title: Events and Shifts rail icons blank when selected (no filled glyph)
status: In Progress
assignee:
  - '@slim550'
created_date: '2026-12-05T10:07:00Z'
updated_date: '2026-12-05T10:08:00Z'
labels:
  - bug
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0550's AppImage smoke tests, and the same in 0.4.2 and on main: the log says `icon failed: ticket-diagonal-20-filled`. The app rail draws a selected app's glyph with its "-filled" twin, as Teams desktop does (AppRail.qml: `modelData.icon + "-filled"`). Events' ticket-diagonal-20 had no filled file, so the selected Events button showed no icon. Shifts (calendar-clock-20) had the same gap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Selecting Events (and Shifts) in the app rail shows the filled glyph as Teams desktop does, and nothing logs 'icon failed'
- [ ] #2 A test fails when an app rail glyph lacks its regular or filled icon
<!-- AC:END -->
