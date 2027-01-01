---
id: TASK-0862
title: >-
  Video effects: cut their cost toward Teams' so they never limit the sent
  picture
status: To Do
assignee: []
created_date: '2026-12-17T04:48:00Z'
updated_date: '2026-12-27T18:27:00Z'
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
- [x] #1 Where the 60 ms per mask on the #652 run's machine comes from is found and written down (against the 7 ms on testpc2)
- [ ] #2 Effects (segmentation plus compositing) cost per frame is measured before and after, with camera_replay and camera_bench --live, on testpc2 or winpc and on a weaker two-core setting
- [ ] #3 With a background effect on, the effects take no more than about a third of a 30 fps frame's time on testpc2 or winpc, so the overuse step isn't what keeps the camera at 360p
- [ ] #4 Mask quality stays as #650 measured it: no staircase, no ghosting beyond one frame; checked against Teams on the CC0 clip
- [ ] #5 The overuse step budgets the effects' size-independent cost apart from the size-dependent one (or the follow-up on #651 that does is linked)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Likely cause of the 60 ms (coordinator, 2026-12-17): the #652 run's build was main + #641 + #640 + #652 without #650, so it ran PP-HumanSeg (about 46 ms a mask on testpc2), not MediaPipe (7 ms). The calls agent confirms from its 'camera send' lines (model_ms) and adds an effects-on leg with #650 to its 07:55 rerun. If that holds, AC #1 is mostly landing #650, and what's left is the overuse split (fixed plus scaled cost) and compositing at the sent size.

- Calls agent's r845 legs, 2026-12-17 ~10:56–11:08 UTC. OST test3 on testpc1's WSL called Teams web test1 1:1 (the #652 run's machine). Release harness builds, the noisy 720p30 clip through pwcam, ~100 s per leg.
  - E3, effects off (v652r 968fd61af = main + #641 + #640 + the #652 stack):
    - frame path 3.1–3.6 ms, encode 6.3–7.1 ms, busy 0.28–0.33, overuse level 0;
    - Teams received 1280x720 at 30 fps, ~2.5 Mbit/s;
    - OST 180 % of a core.
  - E5, blur with #650 (v652fx 5b279157e = the same tree + #650 0dd8a98b6, MediaPipe):
    - model 14.0–14.3 ms, mask age 33 ms (one frame), effects 8.8–9.9 ms, encode 5.3–6.5 ms, busy 0.46–0.50, overuse level 0;
    - Teams received 1280x720 at 30 fps (1.3–1.45 Mbit/s: the blurred background needs fewer bits);
    - OST 199 % of a core.
  - Before, 04:30 (v652r, PP-HumanSeg): model ~60 ms, mask age ~107 ms, effects 13.3 ms, busy 0.45, overuse level 2 from the start (held at 360p), OST 247 %.
- AC #1: the 60 ms per mask was PP-HumanSeg, in a build without #650. On the same machine MediaPipe takes 14 ms a mask (testpc2: 7 ms).
- AC #3 holds with #650: effects take 8.8–9.9 ms of a 33 ms frame, and the camera holds 720p30 at busy 0.5. It depends on #650 merging.
- With effects off, OST is still at 180 % of a core against Teams desktop's 29 %. The effects add only ~19 % of a core, so the gap lies outside the effects (not this task).
- Left: AC #2 (camera_replay and camera_bench --live before and after on testpc1, and a two-core setting), AC #4 (#650's quality checks, once it lands) and AC #5. The live runs never left overuse level 0, so the fixed-plus-scaled projection still needs a weaker box to show it matters.

Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): #1 already ticked. #2 open (live): the tools are there (vfx/examples/camera_replay.rs, examples/camera_bench.rs), but no before/after run with them on the #652 machine and a two-core setting is recorded (the r845 legs were live calls); testpc1's WSL, no accounts, about 45 min. #3 open (live): r845 E5 measured 8.8-9.9 ms of a 33 ms frame at overuse 0, 720p30, but on the pre-merge tree (5b279157e + #650), not main; to be rerun from main (testpc1 WSL, OST test3 to Teams web test1, about 20 min), and no test or bench guards the third-of-a-frame budget. #4 open (live): mask quality against Teams on the CC0 clip through pwcam, a Windows test PC, 1 Teams + 1 OST account, about 45 min. #5 not built: Overuse::note_at (webrtc_video.rs:2727-2743) scales all of the busy time by pixels; no fixed part, and no follow-up task linked.

Task check 2026-12-25: status was To Do with #1 ticked. Its two commits on main are backlog notes only (8599ace55, c8a8c5aba), and #650's code is on main. Work is under way (#1 met, r845 measured), so In Progress. #2 to #5 stay open, as the closing pass above says.

Back to To Do, no assignee (callbar's ask, 2026-12-25): no branch, local or on GitHub, and no code toward #2-#5; what is left is measurement: #2 camera_replay and camera_bench --live before and after on testpc1 and a two-core setting; #4 #650's quality check against Teams on the CC0 clip; #5 the overuse split. #1 stays ticked (r845, 12-17); #3's numbers in the notes were taken with #650, merged 12-19.

Place changed 2026-12-27: the #652 run's machine was testpc1, which is no longer a test machine. #2 and #3 are measured on testpc2 or winpc instead (in WSL; no account for #2), before and after on the same one, and the result names it. testpc1 was the slow one (60 ms per mask against 7 ms on testpc2), so the two-core setting is what shows the difference now.
<!-- SECTION:NOTES:END -->
