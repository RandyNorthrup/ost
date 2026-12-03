---
id: TASK-0461
title: 'Call audio: no microphone backlog at call start, and cheaper audio paths (B3)'
status: In Progress
assignee:
  - '@claude-b3'
created_date: '2026-12-03T01:56:00Z'
updated_date: '2026-12-03T01:56:00Z'
labels:
  - performance
  - calling
dependencies: []
references:
  - src/calling/webrtc_audio.rs
  - src/calling/audio.rs
  - src/calling/datachannel.rs
  - src/calling/spatial.rs
  - src/calling/ringtone.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An external performance review (rows H-6, H-5, M-3 and C-8, batch B3) found:
- H-6: the call's microphone capture starts before ICE and DTLS, into a 50-frame (1 s) queue that send_loop only starts draining once the call connects, one 20 ms frame per tick. The queue fills during setup and the backlog stays for the whole call (newest frames dropped), so everything you say may reach the others about a second late. Also the data channel's DTLS read zeroes a fresh 64 KiB buffer every 20 ms.
- H-5: OST_VIDEO_META is read from the environment for every received video packet.
- M-3: Spatializer::process runs per-sample trig and allocations even when the audio is centred (spatial audio off), where the output equals the input.
- C-8: chime() (meeting timer running out) queues its frames in a tight loop, so the playback keeps only the last 200 ms of silence and the chime is not heard.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 At runtime the microphone queue depth when a WebRTC call starts sending is logged, and the end-to-end mic latency is measured before and after on a test call between test accounts with virtual mics
- [ ] #2 When a call starts sending, frames queued during setup are dropped; while it runs at most about 3 frames (one device period if larger) wait, oldest dropped first
- [ ] #3 The data channel's DTLS reads reuse one buffer instead of zeroing 64 KiB every 20 ms
- [ ] #4 OST_VIDEO_META is read once per call, not per video packet
- [ ] #5 Centred audio (spatial audio off) skips the spatializer's per-sample math and gives exactly the input on both channels
- [ ] #6 chime() and the ring are paced to real time so the whole chime plays
- [ ] #7 Unit tests cover the queue cap and start drain, and the spatial fast path equal to the full path
<!-- AC:END -->
