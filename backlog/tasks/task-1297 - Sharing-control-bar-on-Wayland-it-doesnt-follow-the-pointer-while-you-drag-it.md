---
id: TASK-1297
title: >-
  Sharing control bar: on Wayland it doesn't follow the pointer while you drag
  it
status: To Do
assignee: []
created_date: '2026-12-27T07:21:00Z'
labels:
  - wayland
  - sharing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The bar's Dragger sets new margins on its layer surface at each move, but margins count only from the surface's next frame on, and nothing asks for one. Read in headless KWin 6.6.7 on 2026-12-27 (software rendering, TASK-1148's live run): dragged by 120, 60 and held, the bar still stood at its old place, also after the button was let go; it jumped to the new one when a button on it was next pointed at. CompactCallWindow repaints after each move and leaves out the positions still reported from the old place, or the two chase each other (TASK-0326); the Dragger does neither. sway and Hyprland share the code and weren't read.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dragged on KWin and on sway or Hyprland, the bar follows the pointer and stays where it is let go, without jumping back and forth
- [ ] #2 X11 behaves as before
- [ ] #3 A check that fails without the change (red drill)
<!-- AC:END -->
