---
id: TASK-0448
title: 'Post view: a scheduled reply''s row in a narrow thread window as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:15:00Z'
updated_date: '2026-12-02T09:52:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Left from TASK-0424: the scheduled-reply row in a narrow (588 px) thread window wasn't measured against Teams; OST uses the wide post view's padding.

Teams 26304 (winpc 2026-12-02, ost-test1, a 588 x 493 pop-out of the TASK-0420 post, reply scheduled then deleted): the row is #FAFAFA, padded 8 18 inside a 0.67 px #D1D1D1 line above and below, 71.6 tall; the 20 px picture at (18, 8.7), the name (12/17.14) at (50, 8.7), "Sending on Wednesday, Dec 2 at 8:00 AM" (12/17.14, #616161) under it at (50, 25.8), the text at (50, 42.9); hover shows Edit and More options (32 x 31.3). At 900 wide the same row is 57.3 tall with the label after the name, and has the same lines.

Built so far: the scheduled row in the post view, thread windows and the channel window (TASK-0424).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a 588 wide thread window the scheduled reply's row matches Teams' measurements, side by side
- [x] #2 The row has Teams' 0.67 px #D1D1D1 lines above and below in the post view and thread windows
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Schedule a reply in Teams from a 588 x 493 post window (winpc, my pop-out), measure the row over CDP (and at 900 wide), delete it.
2. Compare OST's row in a 588 wide thread window and fix the differences.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on winpc (ost-test1, my 588 x 493 pop-out of the TASK-0420 post): scheduled "OST TEST 442 scheduled reply in a narrow window" for Wed Dec 2 8:00 AM, measured it, then deleted it (··· Delete; no draft left). Row: #FAFAFA, padding 8 18 inside a 0.67 px #D1D1D1 border-top and border-bottom, 71.6 tall; picture 20 at (18, 8.7), name 12/17.14 at (50, 8.7), "Sending on Wednesday, Dec 2 at 8:00 AM" 12/17.14 #616161 at (50, 25.8), text at (50, 42.9); Edit and More options (32 x 31.3) on hover. The bottom corners are square. At 900 wide: 57.3 tall, the label after the name on its line, the same two lines.
- OST (TASK-0424) already had the narrow geometry right (name 8.7, label 25.8, text 42.9, 71.6 tall) but drew no lines, and rounded the last row's bottom. PostThread's scheduled row now draws the two 0.67 px NeutralStroke1 lines and keeps square corners, in the post view and thread windows.
- Live (testpc1, OST Test 3, --post-view-check=schedule): "OST TEST 448 scheduled reply in a narrow window" scheduled from the posts list, shown in a 588 x 493 thread window and the post view: the row at y 2382.8, 71.6 tall, with both lines (pvcheck-window.png); then cancelled (SC after []).
- Not changed: the posts list's scheduled row (ChannelPosts) wasn't measured for the lines.

- The lines are at least a device pixel (theme.tableBorder), as Chromium draws Teams' 0.67 px border: a 0.67 px line on the row's fractional y missed every pixel at scale 1. Re-run on testpc1: #D1D1D1 rows at the row's top and bottom (pixels 308 and 378 of pvcheck-window.png); cancelled again (SC after []).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A scheduled reply's row in a narrow (588 wide) thread window now matches Teams.

- Measured in Teams 26304 (winpc, ost-test1, a 588 x 493 post window; the test reply was deleted): 71.6 tall, name 8.7 down, "Sending on ..." 25.8, text 42.9, #FAFAFA inside a 0.67 px #D1D1D1 line above and below, square corners; the same lines at 900 wide.
- OST already had that geometry; PostThread now draws the two lines (theme.stroke) and square corners in the post view and thread windows.
- Checked on testpc1 (OST Test 3, --post-view-check=schedule): the row is 71.6 tall at the same offsets with both lines; the schedule was cancelled.
- Not checked: the posts list's scheduled row (ChannelPosts) for the lines.
<!-- SECTION:FINAL_SUMMARY:END -->
