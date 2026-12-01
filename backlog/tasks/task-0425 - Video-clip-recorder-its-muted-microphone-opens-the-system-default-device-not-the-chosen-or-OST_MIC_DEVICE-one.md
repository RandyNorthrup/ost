---
id: TASK-0425
title: >-
  Video clip recorder: its muted microphone opens the system default device, not
  the chosen or OST_MIC_DEVICE one
status: To Do
assignee: []
created_date: '2026-12-01T17:27:00Z'
labels:
  - video-clips
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0420 (2026-12-01, linuxlt). The recorder (VideoClipRecorder > ClipFrames, desktop/src/clipframes.cpp) always puts a QAudioInput in its session (muted when the mic is off or testSilent: the MP4 muxer needs an audio track). On linuxlt that input recorded from the built-in microphone (PulseAudio stream "OST" on alsa_input.*) for the whole recording, even with micId set to a listed PipeWire virtual source (ost_t420_vmic, Audio/Source/Virtual); it could not be moved (pactl move-source-output: Invalid argument). OST_MIC_DEVICE (honoured by calls through cpal) is not used by the recorder, and a remap-source mic is not in QMediaDevices.audioInputs. Teams records from the microphone chosen in Settings > Devices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A recording uses the microphone picked in the recorder, else the one chosen in Settings > Devices, else OST_MIC_DEVICE's, and never another
- [ ] #2 With the microphone off (or a silent test run) no microphone is opened; the clip still gets a silent audio track
<!-- AC:END -->
