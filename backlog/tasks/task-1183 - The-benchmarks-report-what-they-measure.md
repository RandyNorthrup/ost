---
id: TASK-1183
title: The benchmarks report what they measure
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T02:59:00Z'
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
- [ ] #1 #755 camera_replay: the phase times (denoise, input, wait, effects) are gathered for every frame; only the mask age and the model per mask stay behind mask_age
- [ ] #2 #738 camera_bench: the bitrate is the first argument that is a number (kbps), wherever it stands, or --kbps; an unreadable one is an error, not 1500
- [ ] #3 #739 receive_bench: each published picture is tied to its own access unit (a running number carried through in the picture), not FIFO; pictures never published are counted and printed
- [ ] #4 #737: the segmentation worker keeps its inference times apart from the newest mask (when asked to), and camera_replay reads those
- [ ] #5 The pure parts (argument reading, matching, summing) are functions with small tests, each red-drilled; the examples build with their features
<!-- AC:END -->
