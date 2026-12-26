---
id: TASK-1195
title: >-
  Calls: a shared screen keeps its size up to what the other side takes, not
  1280x720 at most
status: To Do
assignee:
  - '@calls'
created_date: '2026-12-26T05:26:00Z'
updated_date: '2026-12-26T06:45:00Z'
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
- [ ] #5 A share of text or slides keeps to its target rate over 10 s (measured at 500 and 1500 kbit/s, 1280x720 and 1920x1080), and what a full-picture change costs is known and bounded
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26, the share overshoot (found by TASK-1176's share measurement on GitHub's runner, OpenH264 0.9.10, scene-change detection on and off identical): drawn slides of text and a 14 px scroll, 10 fps unless said, 10 s each.
- 1280x720 at 500 kbit/s: 1947 kbit/s (slide change) and 1533 (scroll); 1280x720 at 1500: 2327 and 1855; 1280x720 30 fps at 2500: 2380 and 1950; 1920x1080 at 1500: 4866 and 4842.
- A full-picture change costs one frame of 233-605 kB (36-70 kB for the scroll at 1280x720), with PSNR 27-32 dB before it: OpenH264's QP ceiling of 42 stops the rate control.
- The pictures were drawn test patterns, which can be much harder than real text: measure again with a captured slide and a code window first.
- First levers, one at a time: frame skipping on for shares (skip_frames is false today), the QP ceiling, and fewer frames per second for shares as Teams does (1.6-2 fps read on 12-03).
- Order (coordinator): right after the 1149 stack's first PR, before TASK-1010; a share at three times its target can also hurt the call's audio on a slow line.
<!-- SECTION:NOTES:END -->
