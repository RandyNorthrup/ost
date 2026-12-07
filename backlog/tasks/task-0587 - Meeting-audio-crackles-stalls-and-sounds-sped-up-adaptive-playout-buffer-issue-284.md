---
id: TASK-0587
title: >-
  Meeting audio crackles, stalls and sounds sped up: adaptive playout buffer
  (issue #284)
status: In Progress
assignee:
  - '@claude-i284'
created_date: '2026-12-07T20:46:00Z'
updated_date: '2026-12-07T21:58:00Z'
labels:
  - audio
  - calling
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/issues/284
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub issue #284 (0.4.2 AppImage, Arch): incoming meeting audio crackles and stalls now and then, then sounds sped up for a short while as if catching up.

Cause found in code: decoded call audio goes straight into the speaker ring (src/calling/audio.rs start_frames) with no jitter buffer: no start level, a hard cut to silence when it runs dry, late frames then stay queued as extra delay, and a 200 ms cap that drops 20 ms pieces of speech when a burst arrives (the "sped up" catch-up). The PipeWire callback thread is not real-time.

Built so far: nothing (no jitter buffer, playout stats or drift compensation in the code or history).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A live meeting on linuxlt (far side sending a known test tone) is recorded from OST's output on a null sink and measured: underruns per minute, gaps, discontinuities and playback rate, before and after
- [ ] #2 OST's call playout keeps an adaptive cushion (starts at a frame + device period + margin + jitter allowance), fades instead of cutting, and corrects extra or missing audio by at most 1 % speed or by skipping silence, so delay can't build up and a sender clock off by 0.1 % plays without gaps
- [ ] #3 After the fix the measured meeting audio has fewer underruns/gaps than before under the same conditions (with and without CPU load), with no 20 ms chunk drops, and the playout delay stays within what Teams uses
- [ ] #4 No added CPU in a call beyond noise; unit tests cover steady, late, bursty, drifting, paused and stalled arrival patterns
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Map the playout path (audio.rs start_frames/open_playback, webrtc_audio recv loop, cpal pipewire host).
2. Baseline: two OST instances in a test meeting on linuxlt (test2 sends a 1031.25 Hz tone with 1 s markers from a virtual mic, APM off; test3 receives to a null sink), record the null sink monitor, analyse zero runs, dropouts, phase jumps, rate; idle and under CPU load.
3. Fix: src/calling/playout.rs adaptive playout buffer used by AudioPlayback; periodic playout stats log.
4. Unit tests with replayed arrival patterns; re-measure live with the same rig; check CPU.
5. PR (Fixes #284 only if reproduced and removed).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Reproduced on linuxlt (Wi-Fi): test2 (OST, APM off) sends a 1031.25 Hz tone with 1 s markers from a virtual mic; test3 receives into a null sink recorded with parec; sender reference recorded from the tx sink monitor (always clean).
- Baseline (main): 1.6-5 underruns/min (exact-zero gaps up to 129 ms), 1-16 phase jumps/min, marker intervals as short as 65-605 ms after stalls: the 200 ms cap dropping speech after a burst (the "sped up" catch-up). CPU load (8 busy loops) did not add xruns; no cpal xrun errors logged.
- Second cause found: lost packets (Wi-Fi loss bursts of 4-7 %/s) were simply dropped from the time line (no Opus FEC/PLC), so speech skipped 20 ms per lost packet in both builds; late (reordered) packets were played out of order.
- Fix: src/calling/playout.rs (adaptive playout buffer) and loss concealment in the receive loop (Opus in-band FEC for the last lost packet, PLC for the others, up to 5; late packets dropped) for plain Opus and x-much2.
- RT priority for the cpal output thread not changed: no xruns seen under load, and it would add dependencies (audio_thread_priority/dbus).

- A/B on linuxlt, both receivers in the same meeting at once (base = main as test3, fix = this branch as spatest), sender test2 with the tone; ref = sender's source (always clean):
  - idle 3 min (ab3): glitches 5.45 -> 1.02 /min, exact-zero underruns 5.45 -> 0.34 /min, -2.3 rad skips 7 -> 0, latency (sender mic to OST output) median 297 -> 286 ms
  - 8 busy loops 3 min (ab4): underruns 2.38 -> 0.68 /min, glitches 4.09 -> 2.72 /min, latency 426 -> 300 ms (main's ring sat near its 200 ms cap)
  - content skips and dropouts at identical times in both receivers (upstream of playout: network loss beyond 5 packets or the loaded sender on the same box) are not changed by a receiver fix.
- Release micro-benchmark of the playout path: 76 us per audio-second (old ring 105 us), with 10 % of samples speed-corrected; no added CPU.
- Allowance decay slowed to 0.5 ms/s after a run where 110-150 ms Wi-Fi stalls every 1-2 min outlasted it; packet-loss line added to the log.
<!-- SECTION:NOTES:END -->
