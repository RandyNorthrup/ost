---
id: TASK-1195
title: >-
  Calls: a shared screen keeps its size up to what the other side takes, not
  1280x720 at most
status: To Do
assignee:
  - '@calls'
created_date: '2026-12-26T05:26:00Z'
labels:
  - calls
  - parity
  - performance
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST sends a shared screen at 1280x720 at most: screencast.rs MAX_W/MAX_H (1280x720) fit every capture inside it, and webrtc_video.rs SCREEN describes a share as "up to 1280x720 at 10 fps". The limit dates from the first sharing commit (9a702f20a, 2026-11-06); no reason for it is written in the code or the spec.

What Teams does: TASK-0504's note of 2026-12-03 has one reading, Teams desktop to Teams desktop, the viewer's Call health showing the share at 1920x1080, AV1, 1.6-2.0 fps (one screen size). What a peer takes: our sdp_dictionary.bin and the meeting_media test carry max-fs=8160 for H.264 (1920x1088); what the peer really grants for the sharing line isn't checked.

Small text on a 1920x1080 or larger screen scaled to 1280x720 loses strokes; the viewer of a slide or code sees it blurred where Teams shows it sharp.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Read from Teams desktop first: the size and frame rate it sends for a 1920x1080 screen, for a larger one and for a single window, in a 1:1 call and in a meeting
- [ ] #2 OST sends a shared screen at its own size up to the peer's negotiated limits (max-fs, max-mbps, level) and steps down when the estimate or the encoder can't hold it; a test per limit
- [ ] #3 The encoder's time per frame at the new size, software and hardware, measured before and after on the slowest box; the call's audio doesn't suffer
- [ ] #4 Small text on a slide reads at least as well as in Teams' share of the same slide
<!-- AC:END -->
