---
id: TASK-0912
title: >-
  Perf: the camera picture's packed 4:2:2 chroma at a quarter size with
  vectorised byte averages (the camera thread's last conversion cost)
status: To Do
assignee: []
created_date: '2026-12-19T10:31:00Z'
updated_date: '2026-12-20T22:39:00Z'
labels:
  - perf
  - video
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After the one-pass convert and halve (#758), a two-stream call on linuxlt (native GPU, the test camera at 1280x720 YUY2 30 fps, a call at 640x360) has the camera thread at 2.6-2.9 % of a core. perf puts 48 % of that thread in pixfmt::to_i420_for with quarter_422 inlined (the U and V planes: each pair of rows averaged, then each 2x2 block of those) and 32 % in half_plane (the luma). quarter_422 reads each 8-byte macropixel pair byte by byte from four rows. Averaging each pair of whole rows first, with a byte average that rounds up (what avg2 does, one vector instruction on x86 and ARM), and then picking the U and V bytes, should vectorise the larger part of it. Low priority: the camera thread is already under its 5 % target.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The output is byte for byte what to_i420 followed by scale_i420 gives, for every packed 4:2:2 layout, with and without row padding (the existing pixfmt tests)
- [ ] #2 1280x720 YUY2 to 640x360 measured before and after on a box, per frame
- [ ] #3 The camera thread measured before and after in the same two-stream call on linuxlt, and no other thread higher
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Follows TASK-0867 (OST's CPU in a 1:1 video call): the camera thread's last conversion cost there, after #742 and #758.
<!-- SECTION:NOTES:END -->
