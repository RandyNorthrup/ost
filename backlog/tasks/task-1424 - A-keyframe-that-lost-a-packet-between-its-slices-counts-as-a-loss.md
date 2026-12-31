---
id: TASK-1424
title: A keyframe that lost a packet between its slices counts as a loss
status: In Progress
assignee:
  - '@lander2-agent'
created_date: '2026-12-31T03:54:00Z'
updated_date: '2026-12-31T05:08:00Z'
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
- [x] #1 A lost packet between two slices of one IDR picture is reported as a loss (a test that is red on main)
- [x] #2 An IDR picture that starts after a loss still ends the wait
- [ ] #3 Whether Teams sends keyframes in several slices is known, read from a kept capture or the receiver's own counters in a call slot already booked
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. An IDR picture is a keyframe only with its first slice (first_mb_in_slice 0), as an I picture already is
2. Tests at Depacketizer::push for a gap within a keyframe, a lost first slice, and a keyframe that starts after a loss; one fault per rule
3. The receive stats say how many slices an IDR picture had at most; read it in the next booked call where OST gets Teams' camera
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built so far (this pull request): #1 and #2. Open: #3.
- 2026-12-31. #1: a_keyframe_with_a_packet_lost_within_it_is_a_loss (a gap between two slices, another slice after it, a fragment of the first slice lost) and a_keyframe_without_its_first_slice_is_a_loss. Both are red with main's condition, any IDR slice.
- #2: a_keyframe_that_starts_after_a_loss_ends_the_wait, for one slice and for two, and behind a picture whose end never came.
- Faults, one build each, red at the predicted tests: any IDR slice starts a keyframe; the second slice does; nothing ends the wait after a loss; the stats keep the last count instead of the highest.
- When OST comes in the middle of a keyframe with no loss before it, the picture still goes to the decoder, but the request for a keyframe stays.
- #3: no kept capture can say it (the calls' captures are encrypted). The log's video receive stats line has idr_slices now, the most slices one IDR picture had. If Teams never sends several, that is noted here and the change stays as small as it is.
<!-- SECTION:NOTES:END -->
