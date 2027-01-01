---
id: TASK-1163
title: A camera picture cut at the access-unit limit counts as a loss
status: Done
assignee:
  - '@lander2-agent'
created_date: '2026-12-25T17:23:00Z'
updated_date: '2026-12-31T04:22:00Z'
labels:
  - calling
  - video
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A received picture larger than MAX_ACCESS_UNIT (4 MiB) is cut short without a word: Depacketizer::push_nal drops each NAL unit that no longer fits, and a fragmented unit (FU-A) that would pass the limit loses its later pieces and goes on shortened. Neither sets `broken`, so the access unit is handed to the decoder as if whole and, when its IDR slice came before the cut, even clears the keyframe request. A keyframe is asked for only if the decoder itself returns an error; a picture with slices missing may decode with parts left out and no error.

Teams does not send pictures that large, so this is low priority; found while testing the limit for TASK-0657.29.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A picture that loses a NAL unit or fragment to the access-unit limit is reported as a loss (Output::Lost), so the receiver asks for a keyframe
- [x] #2 A picture that fits the limit exactly is still handed on whole, unchanged
- [x] #3 Tests at the depacketizer's interface show both, each red-drilled
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A NAL unit or fragment that would take the picture past MAX_ACCESS_UNIT drops the whole picture and marks it cut
2. The rest of a cut picture is left out, an IDR slice too, and the loss is reported once, at the packet that brought it over the limit
3. A picture that ends inside a fragmented unit counts as a loss when the next one starts
4. Tests at Depacketizer::push, one fault per rule put in on purpose
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-31. #1: an_access_unit_past_the_limit_is_reported_as_a_loss (single units and STAP-A, an IDR slice before the cut, the rest of the picture with and without a gap in it, the next keyframe ends the wait) and a_fragmented_unit_past_the_limit_is_reported_as_a_loss.
- #2: a_picture_that_fits_the_access_unit_limit_exactly_is_handed_on_whole, as single units and as fragments, also with SVC units left out on the way that would have passed the limit.
- #3: nine faults for the limit, one build each, all red at the predicted tests and nothing else red: the cut not reported, a unit dropped silently, a fragment dropped silently, the limit one byte less and one more, a cut that never ends, an SVC fragment and an SVC unit that count, the rest of a cut picture taken.
- Found on the way, in the same block: a picture that stopped inside a fragmented unit and left nothing else behind was no loss when the next timestamp came. It is now (a_picture_left_inside_a_fragmented_unit_is_reported_as_a_loss, red without the change).
- Cloud: the whole engine suite (5320 tests) and both clippy runs green before the second commit; with it the 134 webrtc_video tests.
- Not tried: a call. Teams doesn't send pictures that large.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A received picture that would pass the 4 MiB limit, or that stops inside a fragmented unit, is dropped whole and reported as a loss, so the receiver asks for a keyframe instead of decoding a part. A picture that fits the limit exactly goes on unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
