---
id: TASK-0506
title: >-
  GPU video item: VideoFrame drawn by the scene graph, redrawn on frame arrival
  (perf L3, review C-3)
status: In Progress
assignee:
  - '@q19-gpu-video'
created_date: '2026-12-03T14:10:00Z'
updated_date: '2026-12-03T14:10:00Z'
labels:
  - perf
  - video
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Video tiles used VideoFrame, a QQuickPaintedItem that scaled, cropped and clipped every frame on the CPU with QPainter (GUI thread blocked during the paint), polled by 33/66 ms QML timers. Make it a scene-graph item: each frame uploaded as a texture and drawn by a shader (scale, crop/fit, letterbox bars, rounded corners, straight alpha) on the GPU, redrawn when a frame arrives instead of on timers; software-renderer fallback. Keep the QML API (source, hasFrame, frameWidth/Height, fit, radius, letterbox, refresh, mirroring by transform). Part of making OST faster than Teams in calls.

Built so far: #179 / TASK-0472 removed the per-paint RGBA clone (interim fix).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 VideoFrame draws through updatePaintNode with a GPU texture and shader (no QPainter), with fill-crop, fit with and without bars, rounded corners, mirroring and straight alpha unchanged
- [ ] #2 Tiles redraw when their stream publishes a frame (calling::frames listener), with no QML polling timers
- [ ] #3 Falls back to Qt Quick's software renderer (same picture, square corners)
- [ ] #4 A harness test feeds synthetic frames and checks the rendered pixels, run in CI offscreen
- [ ] #5 Before/after numbers on linuxlt: CPU at 1, 4 and 9 tiles, GUI-thread time, frame latency; real call between test accounts; Teams on testpc1 compared where possible
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. frames.rs: a listener called on publish/clear.
2. video_item.rs: base QQuickItem, updatePaintNode override calling videonode.cpp (texture + custom material, software fallback with image/rectangle nodes); watchers queue refresh() on the GUI thread per new frame.
3. shaders/video_frame.{vert,frag} baked by build.rs.
4. Remove the QML refresh timers.
5. --video-item-test (pixel read-back, CI offscreen) and --video-item-bench (CPU/thread/latency) harness modes.
6. Measure before/after on linuxlt (bench 1/4/9 tiles, real meeting test2+test3 with test cameras), Teams on testpc1.
<!-- SECTION:PLAN:END -->
