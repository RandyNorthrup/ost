---
id: TASK-0867
title: >-
  Perf: a 1:1 video call's CPU, about 180 % of a core against Teams desktop's 29
  %: where it goes, and the biggest cost cut
status: Done
assignee: []
created_date: '2026-12-17T11:03:00Z'
updated_date: '2026-12-20T22:39:00Z'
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
- [x] #3 The biggest cost found is cut, measured before and after on the same rig, and nothing is above main
- [x] #4 The call's CPU is within reach of Teams desktop's on the same clip, or what remains is listed with its cause
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Where the CPU goes (2026-12-17/18):
- testpc1's WSLg (the calls agent's runs, QSG_INFO): OST is drawn by llvmpipe (Mesa's software GL; the WSL user can't open the GPU). In a call (release, camera on, one video in), ost-desktop 217%: llvmpipe-0..11 162%, ost-video-tx (OpenH264) 25.7%, QSGRenderThread 11.2%, ost-camera-pw 8.6%; the gst-launch camera feeder (harness) 12.8% apart. So the 180% was the test rig's software rendering.
- linuxlt, native GPU (Intel UHD CML GT2, Mesa iris), main's release build, the same clip through pwcam, Teams web answering with audio: ost-desktop 29.6% (Teams desktop: 29%): ost-camera-pw 20.7%, ost-video-tx 3.2% (640x360 at 15 fps), tokio 2.0%, QSGRenderThread 1.0%; the feeder 10.1% and kwin_wayland 2.9% apart. A frame drawn takes about 0.02-0.08 ms on the render thread. Without the camera, audio leads: Opus encoding (silk, celt) and WebRTC's echo canceller, about 4% each.
- A Qt Quick software backend on llvmpipe isn't possible: Qt WebEngine needs OpenGL and the scene graph's backend is the whole process's.
Built so far: the preview pacer (video_pace.rs): your camera's preview drawn with the call's other video when that video's next frame is due within a refresh (never held longer, nor for a slower, stalled or ended video). On linuxlt, two streams: 1112 frames drawn in 30 s against 1011, ost-desktop 34.6% against 33.9%. Its gain is under software GL. Next: the camera thread (about two thirds of OST's cost natively).

Built so far (the I420 scaler, 2026-12-18): scale_i420 shrinks every camera frame bigger than the size a call asks for (640x360) on the camera thread, and frames the send loop shrinks for the processor's limit or the efficient mode. It now blends in 8.8 fixed point with each output column's sources worked out once, and averages 2x2 blocks at exactly half the size. On an i7-8550U, the luma plane of 1280x720 to 640x360 3.30 -> 0.18 ms (identical output), to 960x540 7.35 -> 1.42 ms (within one level); the whole 1280x720 frame to 640x360 took 5.06 ms before, 15% of a core at 30 fps. Measured in OST: next.

Measured in OST (linuxlt, 2026-12-19 01:30-01:40 UTC, two-stream call, camera on, pacer on; OST's log: test camera YUY2 1280x720 at 30 fps, encoder 640x360 at 15 fps): before the scaler (B1, B2) ost-desktop 33.9 / 33.8 %, ost-camera-pw 23.0 / 22.6 %; with it (S1) 19.7 % and 7.9 %. QSG_NO_DEPTH_BUFFER=1 (C1, C2 against B1, B2): 33.5 / 33.6 % against 33.9 / 33.8 %, render thread 1.8 % against 1.9 %, no measurable difference. The camera thread's profile with the scaler: pixfmt::to_i420 (full-size YUY2 to I420) 68 %, scale_plane 16 %, memset 3 %.
Real cameras: camera_mode picks the smallest mode covering the call's 640x360 that's fast enough, raw before Motion JPEG. A camera whose smallest such mode is 1280x720 takes the halving path (now one pass); a 4:3 camera at 640x480 is fitted to 480x360 and a 1080p-only one to a third, both through the general scaler (5x faster since the scaler change). Motion JPEG (capture cards, cameras whose raw modes are too slow) is mostly its decode: at 1280x720 4:2:2 on an i7-8550U, 6.9 ms a frame decoded, converted and halved, 4.6 ms with the one pass.
Built so far (one-pass conversion, 2026-12-19): pixfmt::to_i420_for converts and halves in one pass when half the picture is what's wanted, the same bytes as converting then halving (I420, YV12, NV12, NV21, packed 4:2:2, Motion JPEG). 1280x720 to 640x360 on an i7-8550U: YUY2 1.95 -> 0.42 ms, NV12 0.78 -> 0.27 ms. Measured in OST: next.

Measured in OST (one-pass conversion; linuxlt, 2026-12-19 10:16-10:29 UTC, the same two-stream call and rig, pacer on; S = #742's head, H = this change, legs S1 H1 H2 S2): H1 / H2 ost-desktop 14.6 / 15.2 %, ost-camera-pw 2.6 / 2.9 %; S2 19.4 % and 7.6 % (the night before, S1 on a quiet linuxlt: 19.7 % and 7.9 %). S1 (18.1 %, 6.6 %) is left out: its sample (about 10:20:05-10:20:40) fell inside another agent's nice'd file work on linuxlt (10:12-10:21). QSGRenderThread 1.9-2.1 % and frames drawn 1010-1027 in 30 s in every leg; ost-video-tx 3.4-4.0 % (the profile gives the encoder thread the same absolute time in both builds). The camera thread's profile with the change: to_i420_for 48 % (the chroma, inlined), half_plane 32 % (the luma), the rest PipeWire and the kernel.

The same-rig Teams reference (AC #3/#4; linuxlt, 2026-12-20 21:44-21:53 UTC, QUIET):
- Setup: the same two-stream 1:1 call with the other end being Teams web on winpc as ost-test1 with fake media. Legs O1 T1 T2 O2:
  - O: OST at #758's head as OST Test 3.
  - T: Teams web in Google Chrome 156 on linuxlt as ost-test3, in a throwaway profile at the same 1280x800 window. Chrome drew with the GPU (ANGLE on Intel UHD CML GT2): hardware compositing and raster, VA-API decode, OpenH264 software encode.
  - Both read the same clip (1280x720 YUY2 30 fps) from v4l2loopback /dev/video99, fed by ffmpeg, with the same null-sink mic. linuxlt's own camera driver (uvcvideo) was unloaded for the whole slot, so no other camera existed.
- Each leg: CPU over 30 s, 30 s after the camera came on (OST: ost-desktop; Teams web: Chrome's whole process tree). Sizes are from each side's getStats.
- OST: 13.5 % and 13.6 % of a core.
  - It sent 640x360 at 15 fps (about 600 kbit/s) and received 320x180 at 20 fps (about 118 kbit/s; winpc's sender was limited by bandwidth).
  - Threads: tokio 4.2-4.3 %, ost-video-tx 3.2-3.3 %, QSGRenderThread 2.0-2.1 %, pw_in 1.3 %. The camera thread (V4L2 here) was under 1.5 %.
- Teams web: 56.2 % and 59.3 % (renderer 36.6-42.2 %, GPU process 6.8 %, audio service 4.3-5.3 %, browser 2.6-5.7 %, video capture 1.4-1.5 %, network 1.0-1.3 %).
  - It sent 960x540 at 30 fps (about 1.1 Mbit/s, limited by bandwidth) and received 960x540 at 20 fps (about 444 kbit/s).
- Apart from both clients: the ffmpeg feeder 19.5-20.7 %; kwin_wayland 5.1 % with OST and 6.1-6.4 % with Teams web.
- Per sent megapixel a second: OST 3.9 % of a core (13.6 % for 3.46 MP/s), Teams web 3.7 % (57.8 % for 15.8 MP/s). Counting received pixels too: OST 2.9 % (4.6 MP/s), Teams web 2.2 % (26.2 MP/s).
- So OST uses about a quarter of Teams web's CPU in the same call on the same machine, while sending and receiving fewer pixels.
- What remains, with its causes:
  - OST sends 640x360 at 15 fps (its send setting, SEND_W/SEND_H/SEND_FPS), where Teams web sends 960x540 at 30.
  - OST receives 320x180 where Teams web receives 960x540: likely an OST receive-side issue, passed to the call bar agent by the coordinator.
  - On testpc1's WSLg the window is drawn by llvmpipe (software GL), a property of the rig and not of OST. The preview pacer (#742) cuts renders there.
  - The camera thread's last conversion cost (a low-priority follow-up task).
- A slip, recorded here: on 2026-12-19 at 17:00 UTC the first camera check called getUserMedia({video:true}) once. It opened linuxlt's real camera ('Integrated Camera') for a moment before stopping it. No footage was kept or sent.
  - Since 2026-12-20 the check lists the devices first and opens only the test device, by its exact deviceId; nothing is opened if the test device isn't listed.
  - uvcvideo is unloaded for every run, and reloaded with /dev/video0 confirmed afterwards (the exit trap and a systemd backstop).
  - The 2026-12-20 debug also showed that patching Teams web's own getUserMedia late leaves its camera blank, which is why attempt 3's Teams web legs sent no video. The runs no longer patch it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's CPU in a 1:1 video call, measured and cut.
- Where it went: on testpc1's WSLg (the E3 rig), llvmpipe software GL drew the window: 162 % of OST's 217 %. On linuxlt's GPU, the camera thread was two thirds of OST's cost.
- Built: the preview pacer and the I420 scaler (#742), and the one-pass convert and halve (#758).
- Result on linuxlt (two-stream call, test camera through PipeWire): ost-desktop 33.9 % to 14.6-15.2 %, the camera thread 23.0 % to 2.6-2.9 %.
- Against Teams web in Chrome on the same machine, call and clip: OST 13.5-13.6 % against 56.2-59.3 %.
  - OST sent 640x360 at 15 fps and received 320x180, where Teams web sent 960x540 at 30 and received 960x540 at 20.
  - Per sent plus received megapixel a second, Teams web was more efficient: 2.2 % of a core against 2.9 %.
- What remains: OST's send size, its receive size (the sender's feedback), GPU decode, and the camera's last conversion cost, each in a follow-up task or PR.
<!-- SECTION:FINAL_SUMMARY:END -->
