---
id: TASK-0726
title: >-
  Notification banners on the monitor Teams desktop uses with two monitors
  (issue #401)
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-12T02:18:00Z'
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
- [ ] #1 Teams 26304 measured on testpc2 with its main window on each monitor: which monitor its toasts use, and whether a showing toast moves when the window moves
- [ ] #2 OST's banners use the same monitor on X11 and Wayland (the layer-shell output) and move, or stay, as Teams' do
- [ ] #3 Checked live against Teams desktop with the main window on the second monitor
<!-- AC:END -->
