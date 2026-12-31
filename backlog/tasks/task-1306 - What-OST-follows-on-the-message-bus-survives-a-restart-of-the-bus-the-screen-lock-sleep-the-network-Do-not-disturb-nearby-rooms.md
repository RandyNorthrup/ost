---
id: TASK-1306
title: >-
  What OST follows on the message bus survives a restart of the bus: the screen
  lock, sleep, the network, Do not disturb, nearby rooms
status: In Progress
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
When the connection to the desktop's message bus (D-Bus) is lost, for example because the bus was restarted, OST stops following what it learns there, without a word in its log, until it is started again. The connection's end isn't noticed: a zbus property stream falls silent then instead of ending. The one that matters most: "Turn off my camera and mic when my screen locks" stops working, and presence no longer follows the lock.

What OST keeps on a bus for its whole run, and what each does after a lost connection:

This task:
- screen lock and sleep (lock_watch.rs, system bus): was silent until a restart. Now noticed, logged, connected again; the lock's state is read anew, so a lock in the gap counts.
- network state for the offline banner (net_state.rs, system bus): the same.
- work location's NetworkManager (work_location.rs, system bus): the same; a lost connection no longer counts as "offline".
- nearby rooms and the room's beacon over Bluetooth (room_ble.rs, system bus): kept asking on the dead connection. Now scans and advertises again on a new one.
- the desktop's Do not disturb (desktop_dnd.rs, session bus): stayed as last seen. Now asked again at the next notification.
- unread count on the taskbar (launcher_badge.rs, session bus): was gone. Now back with the next change of the count.

Already fine:
- notifications' action signals (notify_bus.rs, session bus): the listener ends and the next notification connects anew. Clicks on notifications shown before are lost.
- one call each time, on a connection of its own: show in file manager, KWin scripts, single sign-on, saved screen-share choices.

The follow-up task: global call keys, screen sharing and the other portals, tray, Bluetooth headset calls, keyring.

Not OST's code: what Qt itself follows (the desktop's colours and theme). OST has no media key listener on the bus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After the system bus was restarted, OST follows the screen lock again by itself, and a lock that happened meanwhile turns off camera and mic in a call as the setting says (test on a private bus, red without the fix)
- [x] #2 The network state, work location, nearby rooms, Do not disturb and the taskbar count work again after a lost connection
- [x] #3 The log says when the lock or the network isn't followed and when it is again; a bus that is gone or keeps dropping OST gives neither a busy loop nor a log full of lines (tests for the pauses and the lines)
- [ ] #4 Seen in the running app on a private system bus: restart the bus in a call, lock, camera and mic go off
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: the lock, sleep, the network state, work location, nearby rooms, Do not disturb and the taskbar count are followed again after a lost connection (desktop/src/message_bus.rs). Tests on a private message bus that is stopped and started again under the running code: the lock (also one that happened meanwhile) and sleep, the network state, work location. Nearby rooms, Do not disturb and the taskbar count ask on a connection that is replaced once it was lost; that part has its test, those three have none of their own on a restarted bus. Eight drills, each taking one part of the fix out, turn the tests red that name it.
What the tests show for #1 is that the lock is reported again; that the report turns off camera and mic in a call is #4.
Left: #4, a look at the running app in a call on a private system bus.
<!-- SECTION:NOTES:END -->
