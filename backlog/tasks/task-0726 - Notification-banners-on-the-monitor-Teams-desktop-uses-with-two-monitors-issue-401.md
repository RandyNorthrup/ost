---
id: TASK-0726
title: >-
  Notification banners on the monitor Teams desktop uses with two monitors
  (issue #401)
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-12T02:18:00Z'
updated_date: '2026-12-12T04:50:00Z'
labels:
  - parity
  - desktop
  - notifications
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #401 (pbjorklund): on Wayland with two monitors an OST banner appeared on a different monitor from the main window. Today OST does not choose a monitor on purpose (X11: its own window's screen, usually the primary; Wayland: the compositor picks the layer-shell output, native.cpp ost_banner_place). testpc2 has two displays (DISPLAY1 1600x900 primary, Intel; DISPLAY4 1920x1080 at x=1600, Virtual Display Driver), so Teams 26304 can be measured there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams 26304 measured on testpc2 with its main window on each monitor: which monitor its toasts use, and whether a showing toast moves when the window moves
- [ ] #2 OST's banners use the same monitor on X11 and Wayland (the layer-shell output) and move, or stay, as Teams' do
- [x] #3 Checked live against Teams desktop with the main window on the second monitor
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on testpc2 (DISPLAY1 1600x900 primary; DISPLAY4 1920x1080 at x=1600), 2026-12-12 03:08, as OST Test 2: with its main window on the second monitor (1700,40) OST Test 3's reaction toasted at 1228,626 (372x136), the primary monitor's bottom-right corner; moving the window to the primary monitor while it showed left it there; the same with the window on the primary and moved to the second. Teams uses the primary monitor whatever the window does.
- OST: the banner goes to the primary screen (X11: before it's placed; Wayland: the layer surface's output, the QWindow's screen, set before it maps) and stays when the main window moves.
- Live, X11 (testpc2 WSLg, screens rdp-0 1600x900 primary and rdp-2 1920x1080 at x=1600; --banner-screen-test, build e52e869f): main window on rdp-2 at 1660,60, the banner on rdp-0 at 1228,674 (372x136); main window moved to rdp-0, the banner stayed on rdp-0 at the same place. (WSLg's work area doesn't leave the Windows taskbar out, so the banner sits 48 px lower than Teams' toast.)
- Wayland not checked live: no two-monitor desktop with a layer shell here (WSLg's compositor has none). AC #2 stays open for it.
<!-- SECTION:NOTES:END -->
