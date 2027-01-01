---
id: TASK-0895
title: >-
  Camera scaler: one fused box-filter pass for 2-4x shrinks, at least as fast as
  plain bilinear
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T02:53:00Z'
updated_date: '2026-12-27T03:57:00Z'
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
- [x] #1 1920x1080 to 640x360 (and 1280x720 to 400x226, 2560x1440 to 960x540) is at least as fast as plain TASK-0867 bilinear on the same machine and bench (full I420, best-round median, interleaved rounds)
- [x] #2 Aliasing at those sizes is the same or better than halving first: mean and worst error against the area average on a one-pixel checkerboard, one-pixel lines and fine noise no worse than 14/15, 30/30 and 8/26 levels
- [x] #3 Exact halves (1280x720 to 640x360, 1920x1080 to 960x540) and shrinks under 2x keep their current speed and values (i420_scaling_matches_bilinear_sampling, the halving and checkerboard tests pass unchanged)
- [x] #4 A unit test pins the 2-4x quality numbers; the bench table goes in the PR
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): not built: scale_plane (webrtc_video.rs:2303-2319) still halves, then runs bilinear; no fused 2-4x box pass, no quality numbers pinned. The guard tests for #3 already exist (i420_scaling_matches_bilinear_sampling and the halving and checkerboard tests).

Built on task-0895-camera-scaler (2026-12-27; written with Gemini Neon, reviewed and rewritten shorter): a shrink of 2 to 4 times on both sides that isn't an exact half goes through shrink_plane (src/calling/webrtc_video.rs), one pass of area means in 8.8 fixed point, four output rows at a time. Everything else runs main's code unchanged.

- #1, bench on linuxlt (i7-10510U, rustc 1.93.1, -O3, one core; full I420, best-round median of 40 interleaved rounds, ms), now against bilinear alone: 1920x1080 to 640x360 0.506 / 0.728, 1280x720 to 400x226 0.261 / 0.294, 2560x1440 to 960x540 1.293 / 1.623. Main's code took 1.300, 0.551 and 2.690.
- #2, mean / worst error against the area average, the highest of the three sizes: checkerboard 0.7 / 1, lines 1.0 / 1, noise 0.3 / 1 (asked: 14/15, 30/30, 8/26).
- #3, exact halves 0.567 (main 0.566) and 0.254 (0.253) ms, 1920x1080 to 1280x720 2.852 (2.836) ms. i420_scaling_matches_bilinear_sampling and scaling_follows_a_ramp_and_averages_fine_detail_away pass unchanged.
- #4, src/calling/webrtc_video_tests.rs: a_shrink_of_two_to_four_times_is_the_mean_of_each_area (at most one level off, at the three sizes, both ends of the range and odd sizes) and a_shrink_of_two_to_four_times_keeps_white_white. The bench table is in the PR.
- Cloud run in CI's image at 0b8a108b2: teams-cli's 4734 tests pass; eight drills (the old scaler back, a weight past the span, no room after the row, the range too wide at either end, the last rows left out, a row forgotten, two rows swapped) each turned the predicted tests red. Clippy asked for a named type in the first test; that is the only code change after the run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A camera picture sent 2 to 4 times smaller is scaled in one pass: each output pixel is the mean of the area it covers. At the three sizes asked for it takes 0.26 to 1.29 ms instead of 0.55 to 2.69 (one core of an i7-10510U), less than bilinear sampling alone, and no pixel is more than one level off its area's mean. Exact halves, shrinks under 2 or over 4 times and enlarging are unchanged. Two unit tests hold the values.
<!-- SECTION:FINAL_SUMMARY:END -->
