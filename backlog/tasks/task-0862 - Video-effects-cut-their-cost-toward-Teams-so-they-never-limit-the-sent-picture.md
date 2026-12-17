---
id: TASK-0862
title: >-
  Video effects: cut their cost toward Teams' so they never limit the sent
  picture
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-17T04:48:00Z'
updated_date: '2026-12-17T04:49:00Z'
labels:
  - video-effects
  - calls
  - performance
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The calls agent's #652 run (OST sending to Teams on the web, release build) put OST at 247 % of a core for 640x360 at 30 fps against Teams desktop's 29 % for 960x540 at 30 fps. With a background effect on, the effects took about 13 ms a frame and the segmentation about 60 ms, so the camera's overuse step (#651) kept it at 360p (busy about 0.45 there, about 1.0 projected at 540p). On a faster box (testpc2's WSL, camera_replay) MediaPipe Selfie Segmentation took 7 ms a mask; find what makes it 60 ms there first (build, threads, CPU features, the model's input). Then make the effects cheap enough that they don't decide the sent size: a smaller model input, the model every Nth frame with the mask carried between runs (no ghosting: see the fast-hands task's limits), the mask reused when the picture barely changes, compositing at the sent size, and a GPU or VA path where there is one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Where the 60 ms per mask on the #652 run's machine comes from is found and written down (against the 7 ms on testpc2)
- [ ] #2 Effects (segmentation plus compositing) cost per frame is measured before and after, with camera_replay and camera_bench --live, on the #652 machine and on a weaker two-core setting
- [ ] #3 With a background effect on, the effects take no more than about a third of a 30 fps frame's time on the #652 machine, so the overuse step isn't what keeps the camera at 360p
- [ ] #4 Mask quality stays as #650 measured it: no staircase, no ghosting beyond one frame; checked against Teams on the CC0 clip
- [ ] #5 The overuse step budgets the effects' size-independent cost apart from the size-dependent one (or the follow-up on #651 that does is linked)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Likely cause of the 60 ms (coordinator, 2026-12-17): the #652 run's build was main + #641 + #640 + #652 without #650, so it ran PP-HumanSeg (about 46 ms a mask on testpc2), not MediaPipe (7 ms). The calls agent confirms from its 'camera send' lines (model_ms) and adds an effects-on leg with #650 to its 07:55 rerun. If that holds, AC #1 is mostly landing #650, and what's left is the overuse split (fixed plus scaled cost) and compositing at the sent size.
<!-- SECTION:NOTES:END -->
