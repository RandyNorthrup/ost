---
id: TASK-1022
title: A toast shown while OST starts hidden in the tray waits for the window
status: To Do
assignee: []
created_date: '2026-12-23T06:56:00Z'
labels:
  - compose
  - notifications
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When OST starts hidden in the tray (Start with the computer, or a restart), a toast it shows at start (for example where documents or a recording were moved) runs its time while no window is visible, so it is gone before anyone opens the window and the message is never read. Its time should only run while the window is visible.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A toast shown while the main window is hidden (tray, minimized at start) starts its time only once the window is shown
- [ ] #2 Toasts shown while the window is visible keep their current durations
- [ ] #3 A QML test fails if a hidden window's toast times out before the window is shown, with its red drill
<!-- AC:END -->
