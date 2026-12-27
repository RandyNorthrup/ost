---
id: TASK-1349
title: >-
  With PipeWire and a session bus that accepts but never answers, OST never
  opens its window
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T20:49:00Z'
labels:
  - desktop
  - bug
  - rust
  - audio
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST makes Qt's audio device list before it loads its window (desktop/src/audio_start.rs, TASK-1202). On a system with PipeWire that makes a PipeWire client, whose realtime module asks the session bus for realtime priority and waits for the answer with no limit. When the bus takes connections and never answers, OST never gets to its window. Its notice that it waits for the sound service can't be shown either: it goes over the same bus.

Measured 2026-12-27:
- Ubuntu 26.10 package job of #1184 (run 52159944448, Qt 6.11.2, libpipewire 1.6.8): OST started itself again after 8 s, and the second attempt was still waiting after 111 s, when the test stopped it.
- Without OST, same versions: `pw-cli info 0` still waiting after 151 s; back in 23 ms with rtportal and rtkit off in its client.conf. A QML file that only reads MediaDevices: stopped at 15 s without an answer; 0.9 s with QT_AUDIO_BACKEND=pulseaudio (Qt 6.10 and later).
- desktop/packaging/stand_in_bus.py SOCKET silent is such a bus.

Two ways to look at: ask the session bus with a time limit before the list is made, and take PulseAudio when it doesn't answer; or make the list off the start's path, so that no hang in it, whatever its cause, keeps the window away (Qt makes the devices once per process, and every later use waits for that).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a system with PipeWire and a session bus that takes connections and never answers, OST's window is there within about 10 seconds
- [ ] #2 A test shows it, and is red on the code before the fix
- [ ] #3 A normal start isn't slower: measured before and after
- [ ] #4 Written in the notes: whether the audio device list can be made off the start's path, and why it is done or not
<!-- AC:END -->
