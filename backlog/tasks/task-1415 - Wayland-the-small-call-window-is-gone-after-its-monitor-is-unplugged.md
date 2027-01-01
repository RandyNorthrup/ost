---
id: TASK-1415
title: 'Wayland: the small call window is gone after its monitor is unplugged'
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-28T14:05:00Z'
labels:
  - bug
  - desktop
  - calls
  - wayland
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in the second two-monitor run for TASK-1251 (2026-12-28, a headless KWin 6.6.7 with two virtual monitors, LayerShellQt, a drawn call): the call window is on the second monitor and minimised, its small window shows in that monitor's corner. When the second monitor is turned off, KWin moves the call window to the first one, but the small window isn't there any more (QML says visible is false), and it doesn't come back when the monitor is turned on again. So the call goes on without its small window. The build before TASK-1251 does the same, so it's no fault of that change. Under X11 the small window goes to the first monitor's corner.

Not settled by that run: whether the call window was still minimised after the monitor went (then the small window should show), and what hid it. To look at first: a compositor closes a layer surface whose output goes away, and LayerShellQt then closes the window; the visible binding of CompactCallWindow in CallWindow.qml isn't evaluated again until one of the values it reads changes. The question under it (CallMonitorSuggestion.qml) is a layer surface too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the call window still minimised, the small window shows on a remaining monitor after its own is unplugged, on Wayland's layer shell too
- [ ] #2 It's settled and noted whether the call window stays minimised when its monitor goes (KWin)
- [ ] #3 Closing the small window for another reason (the call's end, Minimize, the setting that hides it) still keeps it away
- [ ] #4 A test closes the window the way the compositor does and fails without the change
<!-- AC:END -->
