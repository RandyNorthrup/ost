---
id: TASK-0474
title: >-
  VFX processor: monotonic background cache id and fit_cover size check (review
  M8 d, g)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T07:22:00Z'
updated_date: '2026-12-03T11:36:00Z'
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
- [ ] #1 The fitted-background cache is keyed by a monotonic id, not a pointer, and unsafe impl Send is gone where the pointer was its only reason
- [ ] #2 fit_cover refuses or safely handles pictures and frames of zero or mismatched size (unit tests)
<!-- AC:END -->
