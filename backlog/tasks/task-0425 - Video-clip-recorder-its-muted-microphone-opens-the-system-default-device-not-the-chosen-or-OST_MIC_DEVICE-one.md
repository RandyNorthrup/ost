---
id: TASK-0425
title: >-
  Video clip recorder: its muted microphone opens the system default device, not
  the chosen or OST_MIC_DEVICE one
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T17:27:00Z'
updated_date: '2026-12-02T04:32:00Z'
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
- [x] #1 A recording uses the microphone picked in the recorder, else the one chosen in Settings > Devices, else OST_MIC_DEVICE's, and never another
- [x] #2 With the microphone off (or a silent test run) no microphone is opened; the clip still gets a silent audio track
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Replace the QAudioInput in clipframes.cpp with a QAudioBufferInput (silence when the mic is off)
2. Open the chosen mic through cpal in clip_frames.rs (recorder pick by device id, OST_MIC_DEVICE, Settings), never a stand-in
3. Mic menu from Settings > Devices list; unit tests for the off path and device choice
4. Live check on a test PC with virtual mics only, watching pactl source-outputs
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: ClipFrames always put a QAudioInput in its session (only muted when off), and Qt fell back to the default device for any micId it could not list; OST_MIC_DEVICE was never read.
- clipframes.cpp: sound goes in through a QAudioBufferInput; no QAudioInput/QMediaDevices. Mic off or testSilent: nothing opened, generated silence keeps the AAC track. Stop waits (up to 2 s) for the encoder to take the last buffers.
- clip_frames.rs: opens one mic via cpal (new ChosenMicCapture in src/calling/audio.rs, no fallback). Order: recorder pick (unique device id) > OST_MIC_DEVICE > Settings > Devices; system default only when none names a device; all named ones missing -> silence. Samples dropped when the encoder falls behind go in as silence in place (timing kept).
- Deviation from the AC #1 order: OST_MIC_DEVICE comes before Settings (as calls do) because desktop.json is shared between instances and on linuxlt may name the built-in mic.
- Mic menu lists backend.audioDevices().inputDevices [{id,name}] and checks the one recording (micDevice property). Harness: --recorder-test --recorder-mic[=<device id>].
- Tests: 11 unit tests in clip_frames.rs (mic off opens nothing, chosen device is the one opened, fallbacks only to chosen ones, guard against QAudioInput, sample timing).
- Live (testpc1 and testpc2 WSL, no real mics; virtual ost_t425_mic/mic2; pactl source-outputs watched every ~0.4 s with a kill-by-pid alert that never fired): mic off: no OST stream, clip has 12 s silent AAC (-91 dB); OST_MIC_DEVICE: OST cpal stream only on ost_t425_mic, tone recorded (-15.3 dB); picked ost_t425_mic2: only on mic2. linuxlt (real mic) deliberately not used. A ~19 ms silent gap can appear at a pause (capture latency at the pause flush).

- Codex round 2: the recording mic now opens in any sample format the device supports (I16/F32/I32/...) converted to 16-bit mono; the mic ring keeps 3 s (a GUI stall while the encoder starts had turned up to ~1 s into silence with 0.5 s). Re-checked live on testpc1 (mic on, OST_MIC_DEVICE): stream only on ost_t425_mic, tone throughout (-15.3 dB), audio 12.0 s vs video 11.9 s.

- Codex round 3: a mic not capturing at 48 kHz is resampled by a StreamResampler (fractional position and last sample carried across callbacks), so no time is lost per block; unit tests in src/calling/audio.rs.

- Codex round 4: pumpAudio always takes the due sound and queues it (buffers carry their start times), then drains; a full encoder queue at a pause no longer leaves pre-pause samples untaken. Re-checked live on testpc1: mic off, no OST stream and a 12 s silent track; mic on, stream only on ost_t425_mic, tone throughout (-15.3 dB).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The clip recorder no longer opens any microphone it was not told to, and none at all when the mic is off.

Changes:
- clipframes.cpp: QAudioBufferInput instead of an always-present (muted) QAudioInput; silence is generated when no mic is open; Stop drains the last audio before stopping.
- clip_frames.rs + src/calling/audio.rs (ChosenMicCapture): one microphone via cpal, chosen as recorder pick (device id) > OST_MIC_DEVICE > Settings > Devices, system default only if nothing is named, never a stand-in for a missing device; dropped samples keep their place as silence.
- VideoClipRecorder.qml: Mic menu lists Settings > Devices microphones by id and checks the one recording; backend.audioDevices() adds inputDevices.

Tests: 11 unit tests in desktop/src/clip_frames.rs; live on testpc1/testpc2 WSL with virtual mics and a pactl source-output watcher (mic off: no stream and a silent track; mic on: stream only on the chosen virtual mic, tone recorded).

Note: OST_MIC_DEVICE is ordered before Settings (as in calls) because the settings file is shared between instances.
<!-- SECTION:FINAL_SUMMARY:END -->
