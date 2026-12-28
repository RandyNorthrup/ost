---
id: TASK-1163
title: A camera picture cut at the access-unit limit counts as a loss
status: To Do
assignee: []
created_date: '2026-12-25T17:23:00Z'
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
- [ ] #1 A picture that loses a NAL unit or fragment to the access-unit limit is reported as a loss (Output::Lost), so the receiver asks for a keyframe
- [ ] #2 A picture that fits the limit exactly is still handed on whole, unchanged
- [ ] #3 Tests at the depacketizer's interface show both, each red-drilled
<!-- AC:END -->
