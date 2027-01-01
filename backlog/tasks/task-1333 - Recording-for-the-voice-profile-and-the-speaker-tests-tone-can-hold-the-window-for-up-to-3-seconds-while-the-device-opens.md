---
id: TASK-1333
title: >-
  Recording for the voice profile and the speaker test's tone can hold the
  window for up to 3 seconds while the device opens
status: To Do
assignee: []
created_date: '2026-12-27T17:50:00Z'
labels:
  - audio
  - desktop
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not measured; 0.6.9 has it too. Both open their device from a button's handler on the main thread and wait there until it is open, for up to 3 seconds (opened_in_time, src/calling/audio.rs):

- voice_capture_start (desktop/src/backend_calling.rs) for the voice profile's recording.
- The speaker test's tone (play_loop, src/calling/audio_test.rs), as its button is pressed and once the tone is downloaded.

A Bluetooth headset that switches to its call profile can take most of a second; a stopped or stuck sound server takes all three. The device lists' own wait is TASK-1211.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Starting either of them never holds the main thread for more than 200 ms with the sound server stopped
- [ ] #2 A device that doesn't open in time is still said, as now
- [ ] #3 A test with a device that opens late is red without the fix
<!-- AC:END -->
