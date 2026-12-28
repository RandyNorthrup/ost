---
id: TASK-1251
title: >-
  X11 with several monitors: the compact call window opens on the wrong monitor
  or outside all of them
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-27T02:17:00Z'
labels:
  - bug
  - desktop
  - calls
  - x11
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while reading TASK-0801. CompactCallWindow.qml places itself at screen.virtualX + screen.desktopAvailableWidth - its width - 6.67, and the same way down. Qt's desktopAvailableWidth and desktopAvailableHeight are the whole desktop's, not the window's monitor's: with 1600x900 at 0,0 and 1920x1080 at 1600,0, both monitors say 3520x1080 (measured with Qt 6.11's offscreen platform and two screens, 2026-12-27).

So under X11 with those two monitors the window, called from the left one, goes to the right one's corner; from the right one it goes to x = 1600 + 3520 - 521 - 7, outside both. With one monitor the values are right. This is by reading the code and that measurement; it hasn't been looked at on an X11 desktop, where the window manager may move the window back.

The same values are used in three more places:
- CompactCallWindow.qml moveBy() keeps a dragged window inside them, on Wayland's layer shell too, so there it can be dragged past its monitor's edge.
- CallMonitorSuggestion.qml centres itself in them (X11 only; the layer shell centres it otherwise), and measures its 70 px from the monitor's top, not the work area's.
- CallWindow.qml hands Screen.desktopAvailableHeight to setShareScreen as the shared screen's work-area height, which goes to the others with the sharer's screen size.

SharedDisplayWindow.qml uses them only where there is one monitor, so it's right as it is.

TASK-0801's desktop/src/work_area.rs and native.cpp x11_work_area() know a monitor's work area under X11; elsewhere QScreen::availableGeometry() is the monitor's own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With two monitors under X11, the compact call window opens in the bottom right corner of the work area of the monitor the call window is on
- [ ] #2 Dragged, it stays inside that monitor, on Wayland's layer shell too
- [ ] #3 The suggestion under it is centred on that monitor, 70 px below its work area's top
- [ ] #4 The work-area height sent with a screen share is the shared monitor's own
- [ ] #5 A test with two screens (Qt's offscreen platform takes a screen list) fails with the old placement
<!-- AC:END -->
