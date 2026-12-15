---
id: TASK-0793
title: >-
  Linux desktop notifications, their clicks and the desktop Do not disturb
  certified live (notifycap, WSLg, sway, Hyprland)
status: In Progress
assignee: []
created_date: '2026-12-13T23:07:00Z'
updated_date: '2026-12-15T04:07:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live so far (notifycap in each bus, cache off):
- Signed out, OST's test notification through the desktop path: testpc1 WSLg (Wayland: no banner window; X11 with OST_SYSTEM_NOTIFICATIONS=1) and the headless KWin, sway and Hyprland sandboxes on linuxlt: app OST, icon io.github.RandyNorthrup.ost, 'This is a test notification' / 'Message preview.', category im.received, 5 s; a click reaches OST (the test notification has no action of its own).
- Signed in, 2026-12-14 07:10 UTC (OST Test 2 on testpc1 WSLg Wayland; OST Test 3 sends): a 1:1 message's notification: summary 'OST Test 3', body the message, action default 'Open', category im.received, 5 s; clicking it opened the chat with OST Test 3. A meeting OST Test 3 started (OST Test 2 invited): summary the meeting's subject, body 'OST Test 3 started the meeting', actions Join / Chat / Open, category call, no timeout; Join brought OST to the meeting's chat, active (whether the pre-join window opened wasn't logged then: --notify-watch logs it now).
- Not settled yet: the Do not disturb pair (OST had the chat with OST Test 3 open after the click, and OST, as Teams, doesn't notify for the chat you're in, so both messages stayed quiet), and Teams' toasts on testpc2 (the watcher saw none: Teams was likely on that chat too). Both go into a second run with OST and Teams away from the chat.

Second run, 2026-12-14 13:20 UTC (OST Test 2 on testpc1 WSLg Wayland; Teams as OST Test 2 on testpc2, on its Calendar; OST Test 3 sends and starts):
- A scheduled meeting OST Test 3 started: Join opens the pre-join on both sides. Teams' toast (372x272, 'OST Test 3 started the meeting') Join opened its 'Meeting join | <subject>' window; OST's notification Join opened OST's pre-join (prejoin true, no call) with the main window on the meeting's chat. Parity.
- A Meet now in a group chat of only OST Test 2 and OST Test 3 (made for the run and left after): no toast in Teams and no notification in OST. Parity in its own right; a three-person chat's Meet now is the next check.
- The Do not disturb pair showed both messages: OST Test 3 is on OST Test 2's priority-access list (left from TASK-0607's checks), and priority contacts break through Do not disturb in Teams and OST alike. Re-run with the list emptied.
- A 1:1 message's click opened the chat again.
<!-- SECTION:NOTES:END -->
