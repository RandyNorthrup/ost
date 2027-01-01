---
id: TASK-1332
title: >-
  After PipeWire itself restarts, rings and notification sounds go to the
  default speaker instead of the chosen one until OST is started again
status: In Progress
assignee: []
created_date: '2026-12-27T17:50:00Z'
updated_date: '2027-01-01T01:19:00Z'
labels:
  - audio
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Once PipeWire was stopped and started again (an update, a crash), OST's rings and notification sounds no longer go to the speaker chosen in Settings: they come out of the system's default speaker until OST is started again. Nothing says so.

Measured 2026-12-29 with a private PipeWire 1.6.2 (speakers that play into nothing, their node numbers changed by the restart): the chosen speaker was not the default one, and after the restart it got 0 of 5 rings and 0 of 5 notification sounds, in 3 of 3 runs of OST (Qt 6.10.2). The default speaker got them instead (250 to 261 loud samples, 0 on the chosen one). The same with Qt 6.12.1 in a small program. With the chosen speaker as the default, or with the same node numbers after the restart, all were heard; a restart of pipewire-pulse alone does no harm. A speaker plugged in after the restart is in OST's own list, not in Qt's.

Why: Qt's PipeWire backend aims at a speaker by the number it had when Qt listed it, and doesn't list the speakers again after the server was started again; WirePlumber sends a stream with an unknown number to the default speaker. A call's own sound doesn't go through Qt and looks its speaker up by name.

(First written on 2026-12-27 as "stay silent", which these runs didn't bear out.) Not covered yet: a PC with a sound card, the Flatpak and the AppImage. TASK-1202's criterion on a restarted sound server covers pipewire-pulse and PipeWire together.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a PC with a sound card, after PipeWire's restart: a ring and a notification sound come from the chosen speaker, not the default one, with the package, the Flatpak and the AppImage
- [x] #2 A ring and a notification sound are heard on the chosen speaker again after PipeWire's restart without starting OST again
- [ ] #3 A speaker plugged in after PipeWire's restart is listed in Settings and can be chosen for OST's sounds
- [x] #4 A test restarts a private PipeWire and is red without the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
OST plays its rings and notification sounds itself: Qt only decodes the file (QAudioDecoder, no speaker), and the engine plays it on the speaker of that name, looked up at each sound on a connection of its own (src/calling/sounds.rs). CI restarts a private PipeWire and records both speakers (tools/ci/sound-restart-test.sh).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far:
- OST plays its rings and notification sounds itself. Qt only decodes the file, on a thread of its own; the engine looks the speaker up by its name each time a sound starts.
- A ring that plays during the restart goes on afterwards on the same speaker, also when the speaker is unplugged and plugged in again (src/calling/sounds.rs and its tests).
- #2: tools/ci/sound-restart-test.sh runs OST itself (a test build, no account) with a private PipeWire 1.6.2, stops and starts PipeWire so that the speakers' numbers change, and records both speakers: the ring before, the notification sound and the ring after it were on the chosen speaker, and nothing on the default one.
- #4: CI runs that test. With the speaker chosen by its number, as before, it is red at the first sound after the restart.
- OST lists a speaker plugged in after the restart (same test).
- How long a sound holds up the window, longest stretch in ms, median of 8 runs each in one run, main against this: first ring 1.8 / 0.6, second ring 1.3 / 1.2, first notification sound 16.9 / 16.1, second 9.5 / 8.2. The first version held it longer (up to 32 ms); decoding has a thread of its own since.
- Quitting OST in the middle of a decode ended cleanly in 5 of 5 runs.
Open:
- #1, #3: not seen on a PC with a sound card yet, with the package, the Flatpak and the AppImage, nor a speaker plugged in there and chosen in Settings.
<!-- SECTION:NOTES:END -->
