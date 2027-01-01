---
id: TASK-1332
title: >-
  After PipeWire itself restarts, rings and notification sounds stay silent
  until OST is started again
status: To Do
assignee: []
created_date: '2026-12-27T17:50:00Z'
labels:
  - audio
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen on 2026-12-27 with Qt 6.10.2 and a private PipeWire 1.6.2 (null sinks, no sound card): once PipeWire has stopped and started again, Qt Multimedia doesn't connect to it any more ("pw_stream_connect failed: Host is down"). Every ring and every notification sound of OST is silent from then on, and nothing says so. A crash of PipeWire, or an update that restarts it, brings this about. A restart of pipewire-pulse alone doesn't.

Not seen on a PC with a sound card yet, and not with Qt 6.11 or later (the Flatpak and the AppImage have newer versions). A call's own sound doesn't go through Qt. TASK-1202's criterion on a restarted sound server covers pipewire-pulse and PipeWire together.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Seen on a PC with a sound card, with the Qt versions of the package, the Flatpak and the AppImage: which of them stay silent after PipeWire's restart
- [ ] #2 A ring and a notification sound are heard again after PipeWire's restart without starting OST again, or OST says that its sounds don't work until then
- [ ] #3 A test restarts a private PipeWire and is red without the fix
<!-- AC:END -->
