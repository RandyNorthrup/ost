---
id: TASK-1307
title: >-
  After the message bus was restarted: global call keys, screen sharing, tray,
  headset calls and the keyring work again
status: To Do
assignee: []
created_date: '2026-12-27T15:18:00Z'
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
- Keyring (the vendored secret-service store): you stay signed in, but a renewed sign-in can't be saved, so the next start may ask you to sign in; signing out can't remove the saved entry.

Hardly noticed:
- Bluetooth headset calls (hfp_calls.rs, both buses): the headset's answer and hang-up buttons do nothing. Only where call control was set up at all.
- The frame around a shared window on KDE (follow_shared_window): stays where it was until sharing ends.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Sharing a screen, the global call keys and the portal's camera work after the session bus was restarted, without a restart of OST
- [ ] #2 The tray icon comes back
- [ ] #3 A sign-in renewed after the restart is in the keyring, and signing out removes it
- [ ] #4 Headset answer and hang-up work again where they worked before
- [ ] #5 Each has a test on a private bus that is restarted, red without the fix
<!-- AC:END -->
