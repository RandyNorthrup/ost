---
id: TASK-1085
title: >-
  Wayland: the sharing bar and OST's other layer windows appear without taking
  the keyboard
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-24T08:42:00Z'
labels:
  - desktop
  - calls
  - wayland
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On wlroots compositors a layer-shell window mapped with keyboard interactivity on-demand gets the keyboard as it appears. In the compositor sandbox (2026-12-24, linuxlt), as the sharing control bar appeared: Hyprland moved the keyboard from the window being typed in to the bar and kept it there until a click in another window, so typed text went to the bar; sway moved it to the bar and back within a few milliseconds. The same on-demand setting is used as the generic layer window maps (ost_item_layer_prepare: share border, compact call window, call monitor suggestion) and as the annotation window maps; those were not each checked. Message banners already map with none for this reason (KWin does the same).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On Hyprland and sway, the sharing control bar, the windows made by ost_item_layer_prepare and the annotation window appear without taking the keyboard from the window being typed in; checked with a keyboard trace in the compositor sandbox for each window
- [ ] #2 A single click in a field of these windows (the sharing bar menus' search) still takes the keyboard and typing lands there, on Hyprland, sway and KWin
- [ ] #3 A check that fails when one of these windows maps with on-demand (red drill)
<!-- AC:END -->
