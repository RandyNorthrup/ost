---
id: TASK-0895
title: >-
  Camera scaler: one fused box-filter pass for 2-4x shrinks, at least as fast as
  plain bilinear
status: To Do
assignee: []
created_date: '2026-12-19T02:53:00Z'
updated_date: '2026-12-25T17:28:00Z'
labels:
  - calls
  - video
  - perf
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/pull/651
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The camera scaler (scale_plane, src/calling/webrtc_video.rs) halves a plane (2x2 means) while it shrinks by half or more, then runs TASK-0867 fixed-point bilinear (#651 merged with main). Halving first keeps a large step down from aliasing, but for a shrink between 2x and 4x that is not an exact half (1920x1080 to 640x360, a 1080p-only camera fitted to a third) the extra full-plane pass made it 1.72x slower than bilinear alone: 1.319 ms vs 0.766 ms a frame on an i7-8550U (full I420, best-round median, scratch bench comparing the two scale_i420 copied verbatim). Bilinear alone aliases badly there: against the 3x3 area average, mean/worst error 113/113 levels on a one-pixel checkerboard (full-contrast moire), 120/120 on one-pixel lines, 64/114 on fine noise, vs 14/15, 30/30 and 8/26 with halving first. Replace the halve-then-bilinear path for 2-4x shrinks with one fused pass (for example an area/box filter with fractional edge weights, or a 2-tap prefilter folded into the bilinear taps), so the camera thread pays no extra pass.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 1920x1080 to 640x360 (and 1280x720 to 400x226, 2560x1440 to 960x540) is at least as fast as plain TASK-0867 bilinear on the same machine and bench (full I420, best-round median, interleaved rounds)
- [ ] #2 Aliasing at those sizes is the same or better than halving first: mean and worst error against the area average on a one-pixel checkerboard, one-pixel lines and fine noise no worse than 14/15, 30/30 and 8/26 levels
- [ ] #3 Exact halves (1280x720 to 640x360, 1920x1080 to 960x540) and shrinks under 2x keep their current speed and values (i420_scaling_matches_bilinear_sampling, the halving and checkerboard tests pass unchanged)
- [ ] #4 A unit test pins the 2-4x quality numbers; the bench table goes in the PR
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): not built: scale_plane (webrtc_video.rs:2303-2319) still halves, then runs bilinear; no fused 2-4x box pass, no quality numbers pinned. The guard tests for #3 already exist (i420_scaling_matches_bilinear_sampling and the halving and checkerboard tests).
<!-- SECTION:NOTES:END -->
