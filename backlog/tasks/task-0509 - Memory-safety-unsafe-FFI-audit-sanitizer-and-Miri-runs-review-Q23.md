---
id: TASK-0509
title: 'Memory safety: unsafe/FFI audit, sanitizer and Miri runs (review Q23)'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T14:36:00Z'
updated_date: '2026-12-03T14:36:00Z'
labels:
  - security
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit every unsafe block and FFI boundary (Rust in src/, desktop/src/, vfx/; C++ glue in desktop/src/*.cpp and src/calling/native/apm.cpp). SAFETY comments, unsafe_op_in_unsafe_fn and clippy::undocumented_unsafe_blocks, panics across FFI, QObject thread affinity. Run ASan/UBSan and Miri, fix findings, add a weekly sanitizers.yml workflow. Built so far: ~100 existing SAFETY comments; TASK-0472 (Q9) fixed the review's native/C++ items (M-05, H-11, C4b, H14a).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every unsafe block/fn in src/, desktop/src/ and vfx/ has a SAFETY comment; unsound ones fixed
- [ ] #2 deny(unsafe_op_in_unsafe_fn) and clippy::undocumented_unsafe_blocks enabled crate-wide where feasible
- [ ] #3 FFI boundaries reviewed: ownership, nulls, panics across FFI, QObject thread affinity
- [ ] #4 docs/security/unsafe-audit.md lists every unsafe site, why, invariant and test
- [ ] #5 Test suite run under ASan/UBSan (C++ glue and Rust) and Miri on pure-Rust modules on linuxlt; findings fixed with regression tests
- [ ] #6 .github/workflows/sanitizers.yml runs the sanitizer and Miri subsets weekly and on workflow_dispatch
<!-- AC:END -->
