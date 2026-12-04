---
id: TASK-0512
title: >-
  Video tiles: YUV (I420/NV12) frames uploaded as planes, colour converted on
  the GPU
status: In Progress
assignee:
  - '@perf-yuv'
created_date: '2026-12-03T16:44:00Z'
updated_date: '2026-12-04T22:14:00Z'
labels:
  - perf
  - video
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of TASK-0506 (perf L3 / review C-3). VideoFrame now draws on the GPU, but calling::frames still stores RGBA: the decoder threads convert I420 to RGBA on the CPU (openh264 write_rgba8) and each tile uploads 4 bytes per pixel. Store decoded frames as YUV planes (I420/NV12, with the presenter mask as an alpha plane where set) and convert in VideoFrame's shader, so the CPU conversion goes and uploads shrink to 1.5 bytes per pixel. Touches the calling code (webrtc_video.rs, content_camera.rs, screencast) and every frames::latest reader (save_frame, clip recorder, filter app).

Built so far: TASK-0506 (scene-graph item, texture + shader, frame-arrival redraw).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Decoded frames reach VideoFrame as YUV planes and are converted in its shader (RHI path); the software renderer still gets a correct picture
- [ ] #2 Readers of frames::latest that need RGBA (snapshots, recorder, filter app) still get it
- [ ] #3 --video-item-bench shows lower CPU per tile than TASK-0506's numbers
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. calling::frames keeps 4:2:0 YUV packed in one buffer (Yuv: luma rows, then rows of U | V, then an optional alpha plane), stride a multiple of 8; Frame::rgba() converts once per frame on demand (ost_vfx::yuv420_to_rgba, BT.601 limited, same formula as the previews' CPU path) and caches it for every reader.
2. Producers: webrtc_video decode_loop copies the decoder's planes (masked streams: restored luma + alpha plane via ost_vfx::implicit_mask_planes); camera previews and content camera publish I420 as YUV. Screencast publishes nothing to frames.
3. VideoFrame (RHI): the packed buffer is uploaded as an RGBA8 texture (4 bytes a texel, no CPU conversion; Qt Quick's plain textures are RGBA8 only and QRhi headers are not in Ubuntu's qt6-base-dev) and the shader samples each plane bilinearly and converts BT.601 limited range. Software renderer and any RGBA frame: RGBA path as before.
4. RGBA readers: save_frame, show_in (YUV420P QVideoFrame for the clip recorder, Qt converts), preview colour picker, cameo feed, backend snapshots/stats, harness stamps (read from luma).
5. Tests: vfx planar conversion == i420_to_rgba and implicit_mask_rgba exactly; frames packing/odd sizes; OpenH264 encode/decode test pattern vs the decoder's own write_rgba8 within 2; --video-item-test gains YUV bars + YUV-with-alpha tiles checked within 6 of the CPU conversion (software in CI, RHI on linuxlt).
6. Bench: --video-item-bench-format=rgba|yuv; measure origin/main vs this build on linuxlt same day (1/4/9 tiles, record load), plus decoding-thread cost per frame.
<!-- SECTION:PLAN:END -->
