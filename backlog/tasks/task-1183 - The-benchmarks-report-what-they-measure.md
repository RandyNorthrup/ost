---
id: TASK-1183
title: The benchmarks report what they measure
status: In Progress
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T02:59:00Z'
updated_date: '2026-12-26T04:03:00Z'
labels:
  - performance
  - rust
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Four Codex findings on the benchmark examples are still true on main (GitHub issues #737, #738, #739, #755), and TASK-0862's measurements would run on these tools: wrong figures there would cost twice. Benchmark examples only; the app's paths do the same work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 #755 camera_replay: the phase times (denoise, input, wait, effects) are gathered for every frame; only the mask age and the model per mask stay behind mask_age
- [x] #2 #738 camera_bench: the bitrate is the first argument that is a number (kbps), wherever it stands, or --kbps; an unreadable one is an error, not 1500
- [x] #3 #739 receive_bench: each published picture is tied to its own access unit (a running number carried through in the picture), not FIFO; pictures never published are counted and printed
- [x] #4 #737: the segmentation worker keeps its inference times apart from the newest mask (when asked to), and camera_replay reads those
- [x] #5 The pure parts (argument reading, matching, summing) are functions with small tests, each red-drilled; the examples build with their features
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (task-bench-reports, 8db409b72): teams_cli::bench (bitrate reading, picture numbers, matching) and ost_vfx::replay (the replay's figures), the worker's opt-in inference times, the three examples on them. Box linuxlt: clippy teams-cli --all-targets with audio,video,screencast and ost-vfx --all-targets green; cargo build --examples (teams-cli audio,video; ost-vfx) green; tests bench:: 10 passed, replay:: and the two kept-times tests 5 passed. Drills, each red at its own assert: d738 (the third argument again) bench_tests.rs:16 Ok(1500) vs Ok(600); d739 (FIFO again) bench_tests.rs:112 'its own, not 1's' Some(100) vs Some(300); d737 (the worker keeps nothing) cover_tests.rs:693 0 vs 29; d755 (steps only with a mask) replay_tests.rs:25 [] vs [3.0, 3.0]. (Clippy with audio,video and no screencast fails on main's SHARE_PREVIEW_TURN, webrtc_video.rs:1898, dead without screencast: not this task's; CI's feature set has screencast.)
<!-- SECTION:NOTES:END -->
