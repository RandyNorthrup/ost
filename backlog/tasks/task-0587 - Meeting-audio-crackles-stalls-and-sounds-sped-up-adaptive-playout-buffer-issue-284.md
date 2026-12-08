---
id: TASK-0587
title: >-
  Meeting audio crackles, stalls and sounds sped up: adaptive playout buffer
  (issue #284)
status: Done
assignee:
  - '@claude-i284'
created_date: '2026-12-07T20:46:00Z'
updated_date: '2026-12-07T23:11:00Z'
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
- [x] #1 A live meeting on linuxlt (far side sending a known test tone) is recorded from OST's output on a null sink and measured: underruns per minute, gaps, discontinuities and playback rate, before and after
- [x] #2 OST's call playout keeps an adaptive cushion (starts at a frame + device period + margin + jitter allowance), fades instead of cutting, and corrects extra or missing audio by at most 1 % speed or by skipping silence, so delay can't build up and a sender clock off by 0.1 % plays without gaps
- [x] #3 No added CPU in a call beyond noise; unit tests cover steady, late, bursty, drifting, paused and stalled arrival patterns
- [x] #4 After the fix the measured meeting audio has fewer underruns than before under the same conditions (with and without CPU load), the playout never drops chunks of speech to catch up, and its delay (sender mic to OST output, median) is lower than main's, or within 30 ms of it right after a long stall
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

- Final code (fix6: 20 ms least allowance, 200 ms most, 0.5 ms/s decay), base and fix in the same meeting at once:
  - idle 5 min: underruns 5.07 -> 0.81 /min, glitch events 7.3 -> 3.0 /min, receiver-only glitches 4.46 -> 0.61 /min, latency 312 -> 279 ms
  - 8 busy loops 4 min: underruns 0.51 -> 0.25, glitches 4.58 -> 2.29, receiver-only 3.31 -> 1.02 /min, latency 399 -> 425 ms (allowance at its 200 ms after a 149 ms stall)
  - idle 5 min: underruns 1.01 -> 0.41, glitches 7.7 = 7.7 (39 dropouts common to both: Wi-Fi gaps of 6-7 packets, beyond concealment), receiver-only 1.62 vs 1.82, latency 337 -> 305 ms
- Playback rate: main never changes speed but cuts content (e.g. 895 ms and 905 ms of speech dropped at once after a stall); the fix plays at 1 % faster/slower for 1.4-2.7 % of the time and never drops (dropped_ms=0 in every run).
- Speech (24 s WAV looped 150 s): 0 underruns. Opus concealment seen working (concealed=5).
- clippy (workspace and ost-desktop harness, -D warnings) clean; 58 targeted lib tests pass (playout, audio_codec, much, webrtc_audio).
- Not done: the 0.4.2 AppImage itself was not run in a meeting (same cpal/PipeWire path, host libpipewire); no RT priority change (no xruns seen under load).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixes the crackle / stall / sped-up catch-up in incoming call and meeting audio (GitHub #284).

Cause: decoded audio went straight into the speaker ring with no jitter buffer. A frame arriving later than the device needed it left the callback short (zero fill mid-word: crackle, or a stall); the late frames then stayed queued as extra delay, and a 200 ms cap dropped the oldest audio in 20 ms pieces when a burst arrived (the "sped up" catch-up, up to ~900 ms of speech cut at once). Lost packets were left out of the time line and late packets played out of order.

Changes:
- src/calling/playout.rs: adaptive playout buffer (start level = frame + device period + 5 ms + jitter allowance; allowance 20-200 ms, grows by 1.5x how late a frame was, shrinks 0.5 ms/s after 10 s unused), 2 ms fades instead of cuts, level correction by 1 % speed (linear interpolation, seamless) or by skipping silence, hard cap 500 ms for a stalled device; a "call playout" log line every 10 s.
- audio.rs uses it (copy fast path, no allocation in the callback).
- Receive loop: lost packets (up to 5) concealed with Opus in-band FEC / PLC for plain Opus and x-much2; late packets dropped; a "call audio packets lost" log line.

Measured on linuxlt (Wi-Fi), main and the fix receiving the same meeting at once (tone from a virtual mic, recorded from null sinks): underruns 5.07 -> 0.81, 1.01 -> 0.41 /min idle and 0.51 -> 0.25 /min under 8 busy loops; receiver-made glitch events 4.46 -> 0.61 and 3.31 -> 1.02 /min; no chunk drops (dropped_ms=0); speed changes limited to 1 % for 1.4-2.7 % of the time; median latency 312 -> 279 and 337 -> 305 ms idle, 399 -> 425 ms under load after a 149 ms stall. Release micro-benchmark: 76 us per audio-second vs 105 us before.

Tests: playout unit tests (steady, late, bursty, drifting +-0.1 %, pauses, end of sentence, fades, silence skip, stalled device), Opus concealment test; clippy clean.

Not covered: Wi-Fi gaps longer than 5 packets stay gaps (both builds); the 0.4.2 AppImage itself was not run live (same code path); no real-time priority change (no xruns observed).
<!-- SECTION:FINAL_SUMMARY:END -->
