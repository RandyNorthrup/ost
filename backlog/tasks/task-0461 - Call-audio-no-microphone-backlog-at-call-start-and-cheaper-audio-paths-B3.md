---
id: TASK-0461
title: 'Call audio: no microphone backlog at call start, and cheaper audio paths (B3)'
status: Done
assignee:
  - '@claude-b3'
created_date: '2026-12-03T01:56:00Z'
updated_date: '2026-12-03T04:55:00Z'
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
- [x] #1 At runtime the microphone queue depth when a WebRTC call starts sending is logged, and the end-to-end mic latency is measured before and after on a test call between test accounts with virtual mics
- [x] #2 When a call starts sending, frames queued during setup are dropped; while it runs at most about 3 frames (one device period if larger) wait, oldest dropped first
- [x] #3 The data channel's DTLS reads reuse one buffer instead of zeroing 64 KiB every 20 ms
- [x] #4 OST_VIDEO_META is read once per call, not per video packet
- [x] #5 Centred audio (spatial audio off) skips the spatializer's per-sample math and gives exactly the input on both channels
- [x] #6 chime() and the ring are paced to real time so the whole chime plays
- [x] #7 Unit tests cover the queue cap and start drain, and the spatial fast path equal to the full path
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Confirm at runtime: a 1:1 OST call between OST Test 2 (caller) and OST Test 3 (callee), both on testpc1 under WSLg with their own virtual mics and null-sink speakers; chirps injected into each mic and timed on one clock against what the other side plays (miclat.py), with the origin/main binary and with the fix.
2. MicQueue (src/calling/mic_queue.rs): drop the setup backlog at the first take, then cap the frames that wait at 3 (or one device period plus one), oldest first; use it in both send loops; log the start backlog and cuts.
3. Data channel: one receive buffer for the SCTP loop.
4. OST_VIDEO_META read once per call.
5. Spatializer: centred fast path.
6. Pace chime() and the ring with Pacer (moved to audio.rs).
7. Unit tests; CI; Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live check (2026-12-02/03): 1:1 OST call, OST Test 2 (caller, A) to OST Test 3 (callee, B), both on testpc1 WSLg, each with its own virtual mic (null sink plus remap-source, OST_MIC_DEVICE) and null-sink speaker (OST_SPEAKER_DEVICE). A script (miclat.py) put 200 ms chirps into each mic every 2.6 to 3.9 s and recorded, on one clock, both mic feeds and both speakers. Each chirp heard was paired with the chirp sent; only chirps sent during the call were counted. A calibration against PipeWire loopbacks of 100 and 300 ms read 25 to 55 and 356 to 386 ms. The source-output watcher saw no stream on a real input; the logs show the devices ost_b3a_mic, ost_b3b_mic, ost_b3a_spk and ost_b3b_spk.
- Before (origin/main 6a611f67): run 1, A to B settled at 1412 ms (1527 at the start) and B to A at 1076 ms (1586 at the start). That is a full 50-frame queue plus the path, kept for the whole call. Run 2, A to B 215 ms median and B to A 332 ms (627 at the start). The backlog varies with how long ICE and DTLS take, and then stays.
- After (this branch): A to B 128 ms median (128 to 178, 28 chirps), B to A 223 ms median (193 to 223, 28 chirps). The log at send start: callee "microphone backlog at send start (dropped) frames=38 ms=760", caller frames=9 ms=180. During the call the queue peak was 1 to 2 frames, with no cuts.
- On testpc2 (load average 10 to 17, builds running): after build, start drops of 46 frames (920 ms) and 12 frames (240 ms); the first 10 chirps each way were 42 to 157 ms and 13 to 288 ms. After that the recorder overran under the load and the numbers are unusable. That run logged cuts of 1 to 3 frames on late ticks, so the queue now allows one more frame per missed tick (tokio's interval sends the missed ticks at once).
- More before/after runs on testpc1 were not possible: another agent (h05) started profile test3 on testpc1, and later on testpc2, during this work, and two OSTs on one profile collide.

- Codex (PR #170) P2: skipping the first 25 callbacks hid a long device period early in a fresh process. The period now counts from the first callback, clamped to 10 frames (7e29dbad).
- clippy should_implement_trait: MicQueue::next renamed to pop.
- Tests (build box): calling::mic_queue, spatial, datachannel, audio::tests, ringtone: 20 passed. Workspace clippy and desktop test-harness clippy are clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removes a microphone backlog that persisted for the whole WebRTC call, plus four smaller call-audio costs from the performance review (batch B3: H-6, H-5, M-3, C-8). PR #170.

Cause (H-6): the call opened the microphone before ICE and DTLS, into a 50-frame (1 s) queue. send_loop only started once the call was up and took one 20 ms frame per tick, so whatever the mic heard during setup waited in front of everything said for the rest of the call. When the queue was full, the newest frames were dropped.

Changes:
- New src/calling/mic_queue.rs: MicQueue drops the setup backlog at the first take (and logs it), then keeps at most 3 frames waiting, oldest dropped first. A longer device period (at most 10 frames) widens the limit, and so does a sender catching up on missed ticks. Used by the WebRTC send_loop and the SDES send_loop. The peak and any cuts are logged every 5 s.
- datachannel.rs: Datagrams::recv fills one buffer owned by the SCTP loop instead of zeroing 64 KiB every 20 ms.
- webrtc_audio.rs: OST_VIDEO_META is read once per call, not per video packet.
- spatial.rs: centred audio takes a fast path that is bit-identical to the full path, with the same history.
- ringtone.rs: chime() and the ring are paced to real time (Pacer moved to audio.rs), so the whole chime plays instead of its last 200 ms of silence.

Measured mouth-to-ear latency: a 1:1 OST call, OST Test 2 (A) to OST Test 3 (B) on testpc1, virtual mics, chirps timed on one clock.
- Before (origin/main 6a611f67): call 1, 1412 ms (A to B) and 1076 ms (B to A); call 2, 215 ms and 332 ms. The backlog depends on how long setup takes, then stays for the whole call.
- After: 128 ms and 223 ms medians (28 chirps each way). The log showed 760 ms and 180 ms of stale audio dropped at send start, and a peak of 1 to 2 frames in the queue during the call.

Tests: mic_queue (setup drain, cap with oldest dropped first, steady state, catching up, device periods); spatial fast path equal to the full path; Pacer; data channel exchange.

Not verified: Bluetooth and USB devices; the chime by ear.
<!-- SECTION:FINAL_SUMMARY:END -->
