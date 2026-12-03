---
id: TASK-0506
title: >-
  GPU video item: VideoFrame drawn by the scene graph, redrawn on frame arrival
  (perf L3, review C-3)
status: Done
assignee:
  - '@q19-gpu-video'
created_date: '2026-12-03T14:10:00Z'
updated_date: '2026-12-03T17:31:00Z'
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
- [x] #1 VideoFrame draws through updatePaintNode with a GPU texture and shader (no QPainter), with fill-crop, fit with and without bars, rounded corners, mirroring and straight alpha unchanged
- [x] #2 Tiles redraw when their stream publishes a frame (calling::frames listener), with no QML polling timers
- [x] #3 Falls back to Qt Quick's software renderer (same picture, square corners)
- [x] #4 A harness test feeds synthetic frames and checks the rendered pixels, run in CI offscreen
- [x] #5 Before/after numbers on linuxlt: CPU at 1, 4 and 9 tiles, GUI-thread time, frame latency; real call between test accounts; Teams on testpc1 compared where possible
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## Measurements (linuxlt, 8 threads, heavily loaded by other agents' builds: load average 30–38)
The "before" build is origin/main's `video_item.rs` and QML with the same harness. Bench tiles are 1280x720 at 30 fps and the old build polls with its 33 ms timers.

**`--video-item-bench`: CPU of the process without the frame feeder, two runs each**

| tiles | before | after |
|---|---|---|
| 1 | 32.5% / 17.9% | 6.2% / 6.7% |
| 4 | 76.7% / 43.7% | 21.9% / 21.5% |
| 9 | 79.0% / 34.2% (137–243 frames/s drawn) | 39.0% / 28.2–33.1% (173–216 frames/s drawn) |

At 9 tiles of 640x360, CPU per drawn frame is about 15% lower, and 13% more frames are drawn.

**Publish-to-draw latency (mean / p95)**

| tiles | before | after |
|---|---|---|
| 1 | 16.3 / 31 ms | 0.7–0.9 / 3 ms |
| 4 | 17 / 31–33 ms | 7.7–8.7 / 18–19 ms |
| 9 | 16.5–21.8 / 31–45 ms | 13–19 / 30–44 ms |

**GUI-thread time per frame** (`qt.scenegraph.time.renderloop`: GUI blocked in sync)

| tiles | before | after |
|---|---|---|
| 1 | 5.9 ms | 0.08 ms |
| 4 | 22.2 ms | 0.42 ms |
| 9 | 28.4 ms | 2.4 ms |

The render-thread frame times were 9.0/32.4/31.1 ms before and 2.8/11.9/25.5 ms after.

**Real meeting between test accounts with video on both sides.** OST Test 2 on test camera A and ost-test1 (`spatest`) on test camera B, both OST on linuxlt. The cameras were v4l2loopback devices showing a 16-block wall-clock pattern (`OST_VIDEO_STAMP=1` reads it back from every drawn frame).
- **Receiver's CPU, one remote tile:** 25.3% before (pooled painter threads 1.8%, render thread 1.1%, GUI thread 2.4%) and 21.8% after (render thread 1.35%, GUI thread 1.6%). The rest is network and decoding.
- **Camera-to-draw latency**, inflated by the load:
  - remote tile: mean about 1098 ms before, about 956 ms after;
  - self view: about 1007 ms before, about 890 ms after.
- **Teams desktop on Windows 11 testpc1** (ost-test1) in the same meeting, showing OST Test 2's video full-stage: 9.2–9.9% of one core for ms-teams plus its WebView2 processes. That is different hardware (12 logical CPUs), and Teams is alone in the meeting at 37%.
Follow-up: TASK-0512 (YUV planes + GPU colour conversion; needs the calling code's frame store).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
## Cause
`VideoFrame` was a `QQuickPaintedItem`. For every frame it scaled, cropped and clipped the picture on the CPU with QPainter, through QImage's smooth scaling on Qt's thread pool, and the GUI thread waited during that sync. QML timers then polled each tile every 33 or 66 ms, which added up to 33 ms between a frame arriving and being drawn. #179 removed the per-paint copy; the CPU painting was still there.

## Fix
- **Scene-graph item.** `desktop/src/video_item.rs` now derives from `QQuickItem` and overrides `updatePaintNode`, implemented in the new `desktop/src/videonode.cpp`:
  - Each new frame is uploaded as a texture.
  - One shader pair (`desktop/shaders/video_frame.{vert,frag}`, baked by build.rs) draws it on the GPU: fill and crop, or fit with or without the #1F1F1F bars, antialiased rounded corners (`radius`), and straight alpha (a presenter's cut-out camera).
  - Mirroring is still the QML `transform`.
  - The vertex shader is also baked in its batchable variant (`qsb -b`). The item's own coordinates travel in a second attribute, because Qt's batch renderer can move positions into another item's space.
- **Software renderer.** When there is no RHI backend, Qt Quick's own image and rectangle nodes draw the same picture, with square corners.
- **Redraw on frame arrival.** `src/calling/frames.rs` gets a listener that runs on every publish and clear (a small, additive change). Each item watching that stream queues one `refresh()` on the GUI thread, at most one pending per item, and the queueing happens outside the list's lock. All the QML polling timers on `VideoFrame` are removed: MeetingTile, CallWindow (×5), PreJoin, VideoFlyout, VideoEffectsPane, AvatarPanel, FaceCaptureDialog, ContentCameraDialog and SettingsView.
  - Hidden items skip redraws and draw the newest frame when they're shown again.
  - Size and option changes update the node.
- **Unchanged QML API:** `source`, `hasFrame`, `frameWidth`/`frameHeight`, `fit`, `radius`, `letterbox`, `refresh()`.
- **Cleanup:** `ost_paint_rgba` in native.cpp is removed.

## Tests
- **`--video-item-test=<dir>`** (harness only, `qml/VideoItemTest.qml` + `desktop/src/video_item_test.rs`). It feeds synthetic frames and grabs the window at each step. It then checks 21 pixels:
  - fill/crop, fit with and without bars, mirroring, rounded corner (RHI) and straight alpha;
  - a second frame drawn with nothing polling for it;
  - the stream cleared.
- **CI:** a new "Video tiles draw their frames (offscreen)" step runs it with the software renderer, since the runners have no GPU. On linuxlt it passes on both the RHI (Wayland, GPU) and software paths.
- **Unit tests:** `frames::listener_hears_new_frames_and_clears`, plus three in video_item_test.rs (frame halves, the corner check per renderer, stamp read-back).
PR #197: CI green (VIDEOTEST PASS, 21 checks, in the offscreen software step); Codex clean. Numbers in the notes. Follow-up: TASK-0512.
<!-- SECTION:FINAL_SUMMARY:END -->
