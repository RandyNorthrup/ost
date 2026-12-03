---
id: TASK-0472
title: >-
  Review fixes: native/C++ and video hardening (clip recorder teardown,
  FFmpeg/NV12 checked math, banner, richtext code blocks, vfxplayer bitstream,
  video paint/soften/screencast perf)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T06:58:00Z'
updated_date: '2026-12-03T08:35:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Batch Q9 of the external review fixes (overall-verified batch 12, security M-05/H-11/L-03 clipedit, perf B5). Verified against 7b54ab60; re-checked on main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 ClipRecording disconnects recorder signals in its destructor, connects them queued, and emits stopped/failed queued (C3, H-11)
- [ ] #2 clipedit.cpp null-checks every FFmpeg allocation and caps the EAGAIN loop: try the other sink once, then fail (C4b, L-03, C-8)
- [ ] #3 native.cpp banner null-checks and skips on Wayland (H14a)
- [ ] #4 cameo height clamped with usize math (H14c); NV12 sizes use checked_mul with an 8192 cap in vfx lib/avatar and desktop video_effects/avatars (H14d)
- [ ] #5 richtext: a code block followed by a table no longer duplicates the first cell (M4a); code-block lang is allow-listed and JSON built with QJsonObject (M4b)
- [ ] #6 apm.cpp allocates with nothrow (L1c); vfxplayer checks allocations and rejects 1-bit bitstream formats (L1d, M-05)
- [ ] #7 main.rs set_var runs before the listener thread starts; lipsync uses .first() (M-05)
- [ ] #8 video_item paints from a borrowed QImage without a per-paint clone; clipframes checks ready before the 33 ms copy; soften reuses its buffer and the background cache is keyed by Arc; screencast rate-limits before converting (perf B5)
- [ ] #9 Tests cover the checked math, richtext code-block-then-table, vfxplayer bitstream reject and C++ behaviour through Rust FFI tests
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check each verified finding (C3, C4b, H14a/c/d, M4a/b, L1c/d, M-05, H-11, L-03 clipedit, perf B5) on current main.
2. Fix in the owned files only; shared NV12 size check as ost_vfx::yuv420_len.
3. Tests: vfx checked math + soften reuse, avatars/video_effects size refusal, vfxplayer PBM reject via FFI, richtext code-block-then-table + lang allow-list via a C++ test export, cameo fit/compose, screencast frame gate.
4. Build and test on a test PC build box; PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Re-checked on main ca0c5e7e; every item still present.
- C3/H-11: ~ClipRecording disconnects recorder, audio/frame inputs and ticker before teardown; durationChanged/recorderStateChanged/errorOccurred are Qt::QueuedConnection (ticker as context), so ost_clip_frames_stopped/failed never re-enter the item from inside Stop and a released recording takes its pending calls with it.
- H-10: tick() skips making the frame copy while the encoder has no room (ready, reset by readyToSendVideoFrame).
- C4b: every FFmpeg allocation in clipedit.cpp checked (inouts and their names, both codec contexts, both streams, packet, frame; parameters_from_context results; zero sample rate refused).
- L-03/C-8: an EAGAIN from one sink tries the other once; both stalled (or the other finished) fails with a message instead of spinning.
- H14a: banner place null-checks title/corner/screen/layer-shell surface and only anchors on Wayland; toolbar place gets the same guard; window_titled null-safe.
- H14c: cameo fit() clamps to 1280x1280 keeping the shape; compose() uses usize math and returns the blank picture when pixels are missing.
- H14d: ost_vfx::yuv420_len (checked_mul, 0 and >8192 refused) used in filter::put_processed, avatar::put_output, video_effects::decode_frame, avatars::decode.
- M4a: documentHtml steps back after a code run so the next block (a table) is handled on its own turn.
- M4b: codeLanguage() allow-lists [A-Za-z0-9+#._-]{1,32} (else plaintext) on import, apply and export; ost_rich_state/regions JSON built with QJsonObject/QJsonArray.
- L1c: apm.cpp new(std::nothrow) + null checks. L1d/M-05: vfxplayer nothrow Player, checked dec/params/pkt/frame, size >= 2, rejects AV_PIX_FMT_FLAG_BITSTREAM frames.
- M-05: QML_XHR/QTWEBENGINE set_var moved before hand_over_to_running_instance (listener thread); tract out[0] -> .first() in avatar (lip-sync lock), segmentation, sign detection, voice isolation.
- Perf: VideoFrame paints via ost_paint_rgba (native.cpp) from a QImage borrowing the frame (no per-paint clone); soften keeps its integral-image buffer (Processor.soften_sum); background cache holds the Arc (Arc::ptr_eq, no raw-pointer key, unsafe Send impl removed); screencast take_frame() drops frames under 26 ms apart before to_i420.
- Tests: yuv420_len, soften buffer reuse across sizes, avatars/video_effects size refusal, vfxplayer PGM plays / PBM (monowhite) refused via FFI, richtext code-then-table and lang allow-list via ost_rich_blocks_to_html (offscreen QGuiApplication), cameo fit/compose, screencast frame gate, clip render of a lavfi test pattern + broken graph error via FFI.
<!-- SECTION:NOTES:END -->
