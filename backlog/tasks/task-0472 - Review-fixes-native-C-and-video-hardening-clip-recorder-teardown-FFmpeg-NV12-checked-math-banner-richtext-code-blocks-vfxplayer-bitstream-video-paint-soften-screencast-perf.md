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
