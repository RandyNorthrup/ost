---
id: TASK-1294
title: >-
  KWin: pointing at a notification, the floating call window or its suggestion
  takes the keyboard, and it doesn't come back
status: To Do
assignee: []
created_date: '2026-12-27T07:21:00Z'
labels:
  - wayland
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's layer windows other than the Sharing control bar ask for the keyboard while the pointer is over them and for none as it leaves (native.cpp, layer_keys_by_hover: the rule of TASK-1085: notifications, CompactCallWindow, CallMonitorSuggestion, and Annotate while its clicks go through). KWin activates a layer surface as soon as it starts to want keys and does nothing when it stops (LayerShellV1Window::handleAcceptsFocusChanged, Plasma 6.6). Read in headless KWin 6.6.7 on 2026-12-27 with a window made as CompactCallWindow is: the pointer passing over it without a click took the keyboard from another program's editor, and what was typed after the pointer had left never reached the editor. In the same run sway 1.11 left the keyboard with the editor. TASK-1148 solved it for the Sharing control bar's menus with a window that goes when its menu closes. Not seen in a real Plasma session.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On KWin the pointer passing over one of these windows leaves the keyboard where it was
- [ ] #2 A click in a notification's quick reply still types there; after Escape or sending, the keyboard is back where it was, also with other notifications still shown
- [ ] #3 Ctrl+Alt+T still gives the notification the keyboard, and Escape gives it back
- [ ] #4 sway and Hyprland behave as before
- [ ] #5 A check that fails when it breaks (red drill)
<!-- AC:END -->
