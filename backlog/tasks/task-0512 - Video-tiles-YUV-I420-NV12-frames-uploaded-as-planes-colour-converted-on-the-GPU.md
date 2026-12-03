---
id: TASK-0512
title: >-
  Video tiles: YUV (I420/NV12) frames uploaded as planes, colour converted on
  the GPU
status: To Do
assignee: []
created_date: '2026-12-03T16:44:00Z'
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
