---
id: TASK-1176
title: 'Calls: the software encoder sends a keyframe every 17 frames on a busy picture'
status: To Do
assignee: []
created_date: '2026-12-25T23:26:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On a busy picture OST's software H.264 encoder (OpenH264) sends a keyframe every 17 frames (0.567 s at 30 fps), each about 170-190 kB at 960x540: about 2.4 Mbit/s of keyframes alone against a video target of 1125 kbit/s, without any loss.

Seen in OST's logs ("keyframe sent", target_kbps=1125):
- 2026-12-25, a 1:1 call to Teams desktop with the "snow" test pattern (PR #860's build): 0.57 s apart, perfectly regular, in every phase.
- 2026-12-23, main's build (and a branch of it), a 1:1 call to Teams web: with the "snow" pattern 0.57 s apart, 172 kB, while the peer asked for a keyframe (PLI/FIR) only 21 times in 2.5 min; with the simple "ball" pattern 2.00 s apart, the encoder's own period (send_fps * 2 frames).

So it isn't the peer's keyframe requests, a size change or the period. The likely cause is OpenH264's scene-change detection, which is on by default (openh264 crate EncoderConfig::scene_change_detect) and isn't set in codec.rs soft_realtime: a busy or noisy picture looks like a new scene. A real camera in low light is noisy too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause is shown: the same busy picture encoded with OpenH264's scene-change detection on and off (keyframes per 60 frames, their size)
- [ ] #2 On a busy picture OST sends keyframes only at its period and when the peer asks (PLI/FIR, a layer request), and the video sent stays near its target; a test counts keyframes over a busy clip
- [ ] #3 Each keyframe sent says in the log why it was made (period, PLI/FIR, layer request, new encoder)
- [ ] #4 Live, a 1:1 call with the busy test pattern: keyframes at the period only, and the sent rate near the target
<!-- AC:END -->
