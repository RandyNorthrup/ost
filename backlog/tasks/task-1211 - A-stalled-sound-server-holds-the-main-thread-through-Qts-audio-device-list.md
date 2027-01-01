---
id: TASK-1211
title: A stalled sound server holds the main thread through Qt's audio device list
status: In Progress
assignee:
  - '@close-out-agent'
created_date: '2026-12-26T12:26:00Z'
updated_date: '2026-12-31T01:38:00Z'
labels:
  - audio
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With PipeWire stopped, a ring held OST's main thread about 2.5 s (linuxlt 2026-12-26, t=105 in both the s and sp rounds: chooseMs through outputLive and other QMediaDevices::audioOutputs() callers). Every caller of Qt's audioDevices() waits on its call_once while the backend waits for the server.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A ring and a device list holds the main thread for at most 200 ms with the sound server stopped, measured on linuxlt
- [ ] #2 The callers that reach Qt's device list on the main thread are listed in the notes, each with its measured wait
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. No view and no ring asks the sound server on the main thread (#1199).
2. Measured on linuxlt with a release build and a private PipeWire that is stopped: how long a ring and a device list hold the main thread.
3. The numbers go into the notes; what still holds it longer than 200 ms gets its own fix.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1199): 2026-12-27, the first PR. The wait wasn't Qt's list but OST's own question to PipeWire (`audioDevices()`: three queries of up to 3 s each, then ALSA's stand-ins, which were shown as real devices). Qt asks the sound server only while it makes its list, once per process at OST's start (6.10.2: std::call_once in qplatformmediaintegration.cpp, getDeviceLists in qpipewire_audiodevicemonitor.cpp); after that audioOutputs() and defaultAudioOutput() give a kept list, and starting or stopping a sound doesn't wait for the server. So the ring's 2.5 s of 2026-12-26 couldn't be measured again on main; the note above names a caller that isn't in main.

Callers on the main thread, PipeWire stopped (SIGSTOP), ten times each with `--sound-device-test` on a private PipeWire 1.6.2 with null sinks, Qt 6.10.2:
- `audioDevices()`: CallWindow (every 5 s while its bar shows), PreJoin, AudioFlyout, AudioSettingsPane, AudioTestDialog, TestCallDevices, CallsDialPane, VoiceCaptureDialog, VideoClipRecorder, SettingsView. Before 9016-9043 ms (7-28 ms with the server running), after 0-4 ms.
- A ring: choosing its speaker 0-1 ms before and after; starting it 0-2 ms after (not logged before).
- A banner with its sound, the card included: 7-28 ms before, 7-52 ms after (a build ran beside it).
- `spatialAudioCapable()`: AudioFlyout and AudioSettingsPane as they open, Settings, OST's start, each changed setting, a call's tiles as they move. Before 6.0 s, 3.0 s with a speaker chosen (its two queries timed by themselves). After: the kept list, no query of its own on the main thread; not measured yet.
- The end of a test call (its report asked for the devices): about 4 s before, from the code. After: the kept list; not measured yet.

What it does now: device_lists.rs keeps the last list. One thread asks, whoever and however many ask, and asks again until the server answers; a failed question changes nothing. Until the first answer the list says `"known": false`, which no view takes for "none". `audioDevicesRev` tells the views of a changed one. One PipeWire query gives the nodes, the cards and the defaults of one moment. Only the classes cpal 0.18.2 lists are offered, since a call opens its devices from that list. The ring (CallRinger.qml) and the banners take the speakers Qt last listed; a banner's sound that isn't heard within 2 s is dropped.

Left: #1 on linuxlt with a build of this (also TASK-1202 #6): PipeWire stopped for 85 s in a 120 s `--sound-device-test` run, a speaker unplugged and back, a changed default, a call that rings while it is stopped, 30 s stopped during a call with the audio flyout opened, and both sound servers restarted.

Measured on linuxlt, 2026-12-28 22:26 to 22:42 UTC (#1): a private PipeWire with two null sinks, stopped with SIGSTOP, `--sound-device-test`, builds of main 841417d6b7 (has #1199) and 6c2e37b77e (from before it).
- With #1199, six runs: 8 or 9 device lists a run, at most 1 ms each; 8 or 9 rings a run, at most 31 ms (choosing the speaker and starting it added up); 8 or 9 banners a run, at most 60 ms.
- Before #1199, one run as the control: a device list held the main thread for up to 9080 ms.
- The machine was busy with a build during the control and the first run (load about 6) and again at the last one (5.8); the others ran at 0.04 to 1.7. The result was the same.

Left after that: #2, because two callers haven't been measured with #1199 yet (`spatialAudioCapable()` and the end of a test call). Of the list above under "Left", the stopped server is done; the speaker unplugged and back, the changed default, the call that rings meanwhile, the 30 s during a call and the restart of both sound servers have not been run.
<!-- SECTION:NOTES:END -->
