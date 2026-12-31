---
id: TASK-1392
title: No test notices when the background mask of the camera picture changes
status: Done
assignee: []
created_date: '2026-12-28T08:37:00Z'
updated_date: '2026-12-28T09:06:00Z'
labels:
  - video
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The model that finds you in the camera picture (blur, background images) is run by the library tract. The tests with the real model look only at the mask's size, its range and that two runs give the same. A new version of the library that finds another mask passes them all, and a blur that leaves parts of the room visible would be seen first by somebody in a call. Found while reading the update from tract 0.23.11 to 0.23.12 (#1242); there a comparison by hand showed the same masks. The models for voice isolation and for sign language detection are downloaded at run time and aren't in the repository, so CI can't run them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A drawn person goes through the real model on every CI run, and the mask is compared with stored values; a mask moved by one point is noticed
- [x] #2 The test passes with both versions of tract and fails when a layer of the model computes something else, which today's tests don't notice (tried)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
a_drawn_person_gets_the_stored_mask (vfx/src/lib_tests.rs) draws a person before a wall in whole numbers, so every machine gets the same picture, and sends it the way a camera frame goes: I420, the model's size, the model. The mask is cut into 12 x 12 squares; each square's mean is stored in hundredths of a per cent and may be off by two.

Why two: a layer whose weights are 5 % off moves single squares by 11 and more, two orders of the same sums by 0.01. The first version allowed one per cent and stayed green with a layer 5 % off.

Tried on a cloud machine (AVX-512, on a tree with the test):
- tract 0.23.11 and 0.23.12: all 157 tests pass; the new one also in a release build and with both inner layouts tract can choose.
- conv8's weights x 1.05, conv3_3's x 1.01, block4.sub_block.conv2's x 1.5: each time only the new test fails, the other 156 pass.
- Red and blue exchanged on the way to the model: the new test fails, and the_models_input_is_the_frame_shrunk.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new version of the library that runs the camera's background model, or a change to the picture's way there, that moves the mask now fails a test on every CI run.
<!-- SECTION:FINAL_SUMMARY:END -->
