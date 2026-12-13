---
id: TASK-0793
title: >-
  Linux desktop notifications, their clicks and the desktop Do not disturb
  certified live (notifycap, WSLg, sway, Hyprland)
status: To Do
assignee: []
created_date: '2026-12-13T23:07:00Z'
labels:
  - desktop
  - notifications
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Where OST draws no banner window (GNOME Wayland, WSLg Weston, OST_SYSTEM_NOTIFICATIONS=1) it shows the desktop notification (notify_bus.rs); the desktop Do not disturb opt-in (desktop_dnd.rs, freedesktop Inhibited) holds banners and notifications (TASK-0634 AC #2). Neither was checked live: WSLg and the compositor sandboxes had no notification server. tools/testinfra notifycap now provides one that records each notification and can click it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A chat message notification under WSLg (no banner window) carries Teams toast title, body and attribution, and clicking it opens that chat in OST, checked live with notifycap and two test accounts against Teams desktop
- [ ] #2 A meeting-started notification offers Join; invoking join joins the meeting in OST, checked live
- [ ] #3 With the opt-in setting on, the desktop Do not disturb (Inhibited) holds message banners and notifications, and turning it off lets them through again, checked live with notifycap
- [ ] #4 In the sway and Hyprland sandboxes, the desktop notification path (OST_SYSTEM_NOTIFICATIONS=1) delivers OST notifications and a click reaches OST
<!-- AC:END -->
