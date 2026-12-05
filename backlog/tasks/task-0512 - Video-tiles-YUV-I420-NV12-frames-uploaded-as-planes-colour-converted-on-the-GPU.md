---
id: TASK-0512
title: >-
  Video tiles: YUV (I420/NV12) frames uploaded as planes, colour converted on
  the GPU
status: Done
assignee:
  - '@perf-yuv'
created_date: '2026-12-03T16:44:00Z'
updated_date: '2026-12-05T01:07:00Z'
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
- [x] #1 Decoded frames reach VideoFrame as YUV planes and are converted in its shader (RHI path); the software renderer still gets a correct picture
- [x] #2 Readers of frames::latest that need RGBA (snapshots, recorder, filter app) still get it
- [x] #3 --video-item-bench shows lower CPU per tile than TASK-0506's numbers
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## Design
- calling::frames keeps decoded and captured pictures as 4:2:0 YUV packed in one buffer (`frames::Yuv`): luma rows, then rows holding a U row and (from the middle byte) a V row, then an optional alpha plane; rows are the width rounded up to 8 bytes. `Frame::rgba()` converts once per frame, on demand, and every reader of that frame shares the result.
- VideoFrame (RHI) uploads that buffer as it is, as an RGBA8 texture four bytes a texel (1.5 B/px; 2.5 B/px with alpha), and `shaders/video_frame.frag` samples each plane bilinearly and converts it. One-channel textures aren't available: Qt Quick's plain textures convert every QImage format except RGBA8/BGRA8/float to RGBA8, and the QRhi headers that would allow R8 textures are not in Ubuntu's qt6-base-dev (they are semi-private). The software renderer, and any RGBA frame, takes the RGBA path as before.
- Colour: OpenH264 hands back raw planes; the old code converted them as BT.601 limited range (openh264 `write_rgba8`: 255/219, 1.402*255/224, ...; ost_vfx `i420_to_rgba`/`implicit_mask_rgba`: 1.164, 1.596, 0.392, 0.813, 2.017). The shader and `ost_vfx::yuv420_to_rgba` use the same BT.601 limited-range formula. Chroma is sampled bilinearly (the CPU used each 2x2 block's sample), centre-sited.

## Producers / readers
- Producers: `webrtc_video::decode_loop` (decoder planes copied; masked presenter streams get the restored luma + alpha plane from `ost_vfx::implicit_mask_planes`), camera previews (`publish_preview`, the send loop's preview and CameraPreview), the content camera (preview and shared). Screencast publishes nothing to frames. Test/harness RGBA publishes still work (`frames::publish`).
- RGBA readers: CameraFeed `save_frame`, the preview colour picker, the cameo feed (converted on its blocking thread), backend `videoFrameStats`/`saveVideoFrame`, harness stamps (read straight from the luma). The clip recorder's `showIn` now hands the planes to Qt as a YUV420P QVideoFrame (BT.601, video range) instead of converting on the GUI thread.

## Tests
- ost-vfx: `planar_conversion_matches_i420_to_rgba` (exact, padded rows, odd sizes), `implicit_mask_planes_match_implicit_mask_rgba` (exact).
- frames: packing incl. odd sizes and alpha, conversion once on demand, and `decoded_frames_keep_the_decoders_colours`: colour bars encoded and decoded by OpenH264; the frame's RGBA vs the decoder's own `write_rgba8` within 2, bars within 24 of nominal.
- webrtc_video: previews published as YUV equal `i420_to_rgba`; the receiver/masked tests check YUV (alpha plane) + RGBA on demand.
- `--video-item-test`: step 1 is RGBA as before; steps 2 and 3 feed the same items YUV (100% colour bars, 100 x 50: fitted 1:1, filled 2x, mirrored, rounded; and the mask stream as YUV with an alpha plane), checked within 6 of the CPU conversion. The test QML is unchanged (no new qmllint findings). linuxlt RHI (Wayland, GPU): PASS, every check within 1 (e.g. white 255 vs 254, cyan 1,255,255 vs 0,255,255). Software (offscreen): PASS, exact. CI runs the software one.

## Measurements (linuxlt, 2026-12-04 16:21-16:37 PST, same machine and hour, interleaved before/after; 1-min load 0.04-1.08, median 0.52)
Before = origin/main 333457b6 harness build; after = this branch; `--video-item-bench=<n> --video-item-bench-secs=20`, 1280x720 tiles at 30 fps, 5 runs each, medians. CPU = the process without the feed thread.

| tiles | before | after (YUV) | after, fed RGBA | per tile before -> after |
|---|---|---|---|---|
| 1 | 5.1% | 2.9% | 4.9% | 5.1 -> 2.9 |
| 4 | 14.2% | 10.0% | 13.9% | 3.55 -> 2.50 |
| 9 | 23.6% | 14.3% | 22.8% | 2.62 -> 1.59 |

- Whole process incl. the feed thread (which clones each picture as a decoder writes one): 9.7 -> 5.1% (1 tile), 36.5 -> 18.6% (4), 67.2 -> 29.9% (9).
- All frames drawn in every run (30/120/270 per s). Publish-to-upload latency p50/p95: 1 tile 0.5/0.6 -> 0.3/0.4 ms; 4 tiles 4.3/13.3 -> 6.7/15.7; 9 tiles 6.7/15.4 -> 8.5/16.4 (p95 within a vsync either way).
- TASK-0506's own numbers (under load 30-38): 6.2-6.7% / 21.5-21.9% / 28-39% at 1/4/9 tiles; today's before build at low load 5.1/14.2/23.6, after 2.9/10.0/14.3.

## Live check (linuxlt, real meeting)
- OST Test 2 (camera A, v4l2loopback fed SMPTE HD bars) and OST Test 3 in a meeting made for the test (deleted after). Test 3's call window (GPU) shows Test 2's decoded video; Test 2's self view (preview path) too. The GPU-drawn remote tile and the CPU conversion of the same stream (`--join-frames`, `Frame::rgba`) agree within 2 per channel on every bar (e.g. yellow 190,203,7 vs 189,203,7).
- Both equal the BT.601 limited decode of the source's YUV (yellow 168,44,136 -> 190,203,8). ffmpeg's smptehdbars is BT.709 by design (its BT.709 decode is 191,191,0), so the hue shift seen is the source, not the pipeline. OST kept its BT.601 interpretation from before.
- Test 3's own camera (camera B) stayed at "Starting camera..." in that run, so the reverse direction wasn't captured.

## Not verified
- What matrix Teams' own senders signal in the SPS VUI (OST still assumes BT.601 for every stream, as before).
- The GLSL ES 100 / ES2-only GPUs path (texel addressing needs highp; qsb emits `precision highp float`).

## Decoding thread
- `decoding_thread_cost` (ignored test; testpc2 WSL debug build, OpenH264 at opt-level 3, 200 frames): 1280x720 per frame 0.892 ms before (the decoder's RGBA conversion into a new 3.7 MB buffer) -> 0.244 ms after (planes copied into a new 1.4 MB buffer). At 9 streams x 30 fps that is about 24% -> 7% of one core on the decoding threads, on top of the drawing-side numbers above.
- Engine tests run on testpc2: the vfx, frames, webrtc_video and receiver tests above all pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
## Cause
VideoFrame (TASK-0506) draws on the GPU, but calling::frames still stored RGBA: each decoding thread converted I420 to RGBA on the CPU (OpenH264 `write_rgba8`, or `implicit_mask_rgba` for presenters), camera previews converted with `ost_vfx::i420_to_rgba`, and every tile uploaded 4 bytes a pixel.

## Fix
- **YUV frames.** `calling::frames` keeps decoded and captured pictures as 4:2:0 planes packed in one buffer (`frames::Yuv`, built with `YuvBuilder`; a presenter's mask as an alpha plane). `Frame::rgba()` converts once per frame on demand for RGBA readers (`ost_vfx::yuv420_to_rgba`, the same BT.601 limited-range formula as before), shared by every reader of that frame.
- **Producers:** the decoder (`decode_loop`; masked streams through the new `ost_vfx::implicit_mask_planes`), the camera previews (`publish_preview`) and the content camera.
- **GPU conversion.** VideoFrame uploads the packed buffer as is (an RGBA8 texture four bytes a texel: 1.5 B/px) and `video_frame.frag` samples the planes bilinearly and converts BT.601 limited range. The software renderer gets RGBA. RGBA frames keep the old path.
- **RGBA readers** (`rg frames::latest`): CameraFeed save_frame, the preview colour picker, cameo feed, backend video stats and snapshots, harness stamps (from the luma). The clip recorder's preview gets a YUV420P QVideoFrame (Qt converts), so nothing converts on the GUI thread.
- Unsafe audit rows for the new entry points (`ost_video_item_rhi`, `ost_camera_feed_show_yuv`).

## Results (linuxlt, same hour, load ~0.5, medians of 5)
`--video-item-bench`, 1280x720 at 30 fps, CPU without the feed: 1 tile 5.1% -> 2.9%, 4 tiles 14.2% -> 10.0%, 9 tiles 23.6% -> 14.3% (per tile 2.62 -> 1.59 at 9). The decoding thread's work per 720p frame: 0.89 ms -> 0.24 ms.

## Tests
Exact CPU-conversion tests in ost-vfx; frames packing and on-demand conversion; an OpenH264 encode/decode of colour bars matching the decoder's own RGBA within 2; `--video-item-test` feeds its tiles YUV after the RGBA step, checked within 6 of the CPU (linuxlt RHI within 1, software exact; CI runs the software one). Live: a real meeting between OST Test 2 and Test 3 with a test-pattern camera; GPU-drawn tile and CPU conversion agree within 2.

## Not verified
The colour matrix Teams' senders signal (OST assumes BT.601 for every stream, as before); GLES2-only GPUs.
<!-- SECTION:FINAL_SUMMARY:END -->
