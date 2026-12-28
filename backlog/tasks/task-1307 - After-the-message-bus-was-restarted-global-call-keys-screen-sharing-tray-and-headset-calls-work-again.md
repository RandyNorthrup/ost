---
id: TASK-1307
title: >-
  After the message bus was restarted: global call keys, screen sharing, tray
  and headset calls work again
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:18:00Z'
updated_date: '2026-12-28T10:37:00Z'
labels:
  - desktop
  - reliability
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The rest of what OST keeps on the message bus for its whole run. After the message bus was restarted these stay broken until OST is started again. (Read in the code, not tried yet.)

What a user would notice:
- Screen sharing, remote control and the portal's camera: sharing fails when you start it. ashpd keeps one shared session-bus connection for good; each of its portals also takes a connection of ours (with_connection), so OST can keep that one itself (message_bus.rs, kept) and name itself to the portal again (register_host_app_with_connection).
- Global call keys (global_shortcuts.rs, the same shared connection): the keys do nothing outside OST's window. The shortcuts list does say that no portal is there, and Assign fails.
- Tray icon (vendored ksni): gone, and with "keep running in the background" there is no icon to bring OST back with; starting OST again shows the window.

Hardly noticed:
- Bluetooth headset calls (hfp_calls.rs, both buses): the headset's answer and hang-up buttons do nothing. Only where call control was set up at all.
- The frame around a shared window on KDE (follow_shared_window): stays where it was until sharing ends.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Sharing a screen, the global call keys and the portal's camera work after the session bus was restarted, without a restart of OST
- [x] #2 The tray icon comes back
- [x] #3 Headset answer and hang-up work again where they worked before
- [x] #4 Each has a test on a private bus that is restarted, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
OST has a connection of its own for the desktop's portals (src/calling/portal_bus.rs), made again after it was lost and named to the portal that is there. Tests on a private bus that is restarted, each red without its part of the fix: the camera portal; sharing your screen and remote control, up to the desktop's dialog; the call keys; the tray icon; a headset call (a stand-in for BlueZ, no real headset). A portal that comes up later than the bus or is restarted alone has tests too.
Not tried: a real desktop (a restart of its session bus ends the session on most), and the frame around a shared window on KDE, which has no test: it goes with the bus, as the share does.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
After a restart of the session's message bus, sharing your screen, remote control, the portal's camera, the call keys, the tray icon and a headset call's buttons work again by themselves; also when only the desktop's portal was restarted. Each has a test on a private bus that is restarted.
<!-- SECTION:FINAL_SUMMARY:END -->
