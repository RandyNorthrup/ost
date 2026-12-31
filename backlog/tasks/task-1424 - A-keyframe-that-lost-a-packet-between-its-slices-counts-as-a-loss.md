---
id: TASK-1424
title: A keyframe that lost a packet between its slices counts as a loss
status: To Do
assignee:
  - '@lander2-agent'
created_date: '2026-12-31T03:54:00Z'
labels:
  - calling
  - video
dependencies:
  - TASK-1163
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a packet goes missing between two slices of one IDR picture, Depacketizer::push drops what it had of the picture, takes the slices after the gap and hands them on as a whole keyframe (any IDR slice ends the wait for one). The receiver then withdraws its keyframe request, and the decoder gets a picture with a part missing. Found by a probe while testing TASK-1163: slice 1, a lost packet, then slice 2 with the marker gave AccessUnit(slice 2 only, true).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A lost packet between two slices of one IDR picture is reported as a loss (a test that is red on main)
- [ ] #2 An IDR picture that starts after a loss still ends the wait
- [ ] #3 Whether Teams sends keyframes in several slices is known, read from a kept capture or the receiver's own counters in a call slot already booked
<!-- AC:END -->
