---
id: TASK-0867
title: >-
  Perf: a 1:1 video call's CPU, about 180 % of a core against Teams desktop's 29
  %: where it goes, and the biggest cost cut
status: In Progress
assignee: []
created_date: '2026-12-17T11:03:00Z'
updated_date: '2026-12-18T20:10:00Z'
labels:
  - perf
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a 1:1 video call with effects off, OST uses about 180 % of a core against Teams desktop's 29 % for the same noisy 720p30 clip (the calls agent's E3 leg on testpc1's WSL, release harness build 968fd61af, sending to Teams web). Encoding is about 20 % and the frame path about 10 %, so about 150 % is unaccounted for. Candidates: WSLg compositing and drawing the call window, decoding Teams' 720p on the receive side, the test-only pwcam virtual camera feeder (harness overhead, not OST's own), audio, polling loops.

Built so far: TASK-0497 measured and cut an audio call's CPU (call_cpu_pct at or below Teams desktop's); nothing yet on a video call's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A per-thread CPU breakdown of OST in a 1:1 video call on the E3 rig, with the pwcam feeder and the rest of the harness measured apart from OST
- [x] #2 Where the unaccounted ~150 % goes, profiled (perf, eBPF or Qt's scene-graph timing) on the same rig
- [ ] #3 The biggest cost found is cut, measured before and after on the same rig, and nothing is above main
- [ ] #4 The call's CPU is within reach of Teams desktop's on the same clip, or what remains is listed with its cause
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Where the CPU goes (2026-12-17/18):
- testpc1's WSLg (the calls agent's runs, QSG_INFO): OST is drawn by llvmpipe (Mesa's software GL; the WSL user can't open the GPU). In a call (release, camera on, one video in), ost-desktop 217%: llvmpipe-0..11 162%, ost-video-tx (OpenH264) 25.7%, QSGRenderThread 11.2%, ost-camera-pw 8.6%; the gst-launch camera feeder (harness) 12.8% apart. So the 180% was the test rig's software rendering.
- linuxlt, native GPU (Intel UHD CML GT2, Mesa iris), main's release build, the same clip through pwcam, Teams web answering with audio: ost-desktop 29.6% (Teams desktop: 29%): ost-camera-pw 20.7%, ost-video-tx 3.2% (640x360 at 15 fps), tokio 2.0%, QSGRenderThread 1.0%; the feeder 10.1% and kwin_wayland 2.9% apart. A frame drawn takes about 0.02-0.08 ms on the render thread. Without the camera, audio leads: Opus encoding (silk, celt) and WebRTC's echo canceller, about 4% each.
- A Qt Quick software backend on llvmpipe isn't possible: Qt WebEngine needs OpenGL and the scene graph's backend is the whole process's.
Built so far: the preview pacer (video_pace.rs): your camera's preview drawn with the call's other video when that video's next frame is due within a refresh (never held longer, nor for a slower, stalled or ended video). On linuxlt, two streams: 1112 frames drawn in 30 s against 1011, ost-desktop 34.6% against 33.9%. Its gain is under software GL. Next: the camera thread (about two thirds of OST's cost natively).

Built so far (the I420 scaler, 2026-12-18): scale_i420 shrinks every camera frame bigger than the size a call asks for (640x360) on the camera thread, and frames the send loop shrinks for the processor's limit or the efficient mode. It now blends in 8.8 fixed point with each output column's sources worked out once, and averages 2x2 blocks at exactly half the size. On an i7-8550U, the luma plane of 1280x720 to 640x360 3.30 -> 0.18 ms (identical output), to 960x540 7.35 -> 1.42 ms (within one level); the whole 1280x720 frame to 640x360 took 5.06 ms before, 15% of a core at 30 fps. Measured in OST: next.
<!-- SECTION:NOTES:END -->
