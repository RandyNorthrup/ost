---
id: TASK-0843
title: >-
  Video effects: keep a fast, motion-blurred hand in the person mask (no
  ghosting)
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-15T21:19:00Z'
updated_date: '2026-12-25T22:38:00Z'
labels:
  - video-effects
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With MediaPipe Selfie Segmentation (#650), a hand or forearm sweeping fast and motion-blurred is sometimes left out of the mask for a frame (camera_replay on the CC0 clip 'Public Holidays in Ghana - sign language interpretation', 8.5 s and 11.5 s). Teams 26304 kept raised, moving hands in nearly every capture on the same clip (2026-12-15), though it has whole-body dropouts of its own. Idea: where the new mask drops sharply at the person's edge, keep the previous mask for that frame (a hold or max over the last two masks, edge only). It must not bring back #649's ghosting: edge-only, at most one frame, never a trail.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A hand or arm the model drops for one frame, at the person's edge, stays in the mask that frame; nothing is held for longer than one frame
- [ ] #2 No ghost: where you were but no longer are (beyond one frame) is background again; the denoiser and mask easing don't combine into a trail
- [ ] #3 A unit test on a synthetic moving hand covers both (kept for one dropped frame; gone after it moves away)
- [ ] #4 camera_replay on the CC0 clip shows the 8.5 s and 11.5 s hands kept, with the per-frame time still within budget
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): not built: vfx/src/lib.rs:1105-1111 eases the whole mask; no edge-only one-frame hold, no synthetic-hand test, no camera_replay run on the CC0 clip. No commit names TASK-0843.
<!-- SECTION:NOTES:END -->
