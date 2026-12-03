---
id: TASK-0474
title: >-
  VFX processor: monotonic background cache id and fit_cover size check (review
  M8 d, g)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T07:22:00Z'
updated_date: '2026-12-03T13:59:00Z'
labels:
  - vfx
  - review
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review M8d: vfx::Processor::fitted caches a raw *const Picture; a new picture at a reused address keeps the old fitted frame (animated backgrounds freeze), and the pointer is the reason for unsafe impl Send. M8g: fit_cover can underflow on a picture smaller than the frame. Both are in vfx/src/lib.rs, owned by the native/C++ batch (Q9) while TASK-0473 ran, so they were left for after Q9 merges.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The fitted-background cache is keyed by a monotonic id, not a pointer, and unsafe impl Send is gone where the pointer was its only reason
- [x] #2 fit_cover refuses or safely handles pictures and frames of zero or mismatched size (unit tests)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Picture gets a process-unique monotonic id; Processor caches the fitted background by (w, h, id) through fit_background.
2. fit_cover returns a grey frame for pictures under 2x2 or with short data (checked sizes).
3. Unit tests for both.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- M8d: TASK-0472 (#178) had already replaced the raw pointer with a held Arc and Arc::ptr_eq, and removed the unsafe impl Send. This task keys the cache by a monotonic per-picture id instead (Processor::fit_background), so the old picture is no longer held.
- M8g: fit_cover returns a neutral grey frame for pictures under 2x2 or with less data than their size (checked arithmetic); the old code underflowed `plane_w - 1` for a 1-pixel-wide picture.
- Tests: pictures_have_their_own_ids, a_new_picture_refits_the_background, fit_cover_handles_bad_pictures.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Picture has a process-unique monotonic id. Processor::fit_background caches the fitted background by (w, h, id) instead of holding an Arc and comparing pointers; the unsafe impl Send was already removed by #178. fit_cover gives a grey frame for pictures under 2x2 or with less data than their size, instead of underflowing. Tests: pictures_have_their_own_ids, a_new_picture_refits_the_background, fit_cover_handles_bad_pictures; the vfx suite passed (47).
<!-- SECTION:FINAL_SUMMARY:END -->
