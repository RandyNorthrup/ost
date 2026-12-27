---
id: TASK-1252
title: CI checks fmt and clippy of fuzz/ as well
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T02:30:00Z'
updated_date: '2026-12-27T02:30:00Z'
labels:
  - ci
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
fuzz/ is a Cargo workspace of its own, so CI's Format and Clippy jobs never look at it. On main rustfmt wants changes in check_safe_html (fuzz/src/lib.rs), and clippy with the video feature has 8 findings in the crate. Found while reading TASK-1105, which adds none.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 CI fails on a pull request whose fuzz/ code is not formatted or has a clippy finding
- [ ] #2 fuzz/ is clean in both on main
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. List main's findings, and compare them with TASK-1105's. 2. Fix them. 3. Two steps in the Fuzz corpus workflow, which has the dependencies and the build cache and runs when fuzz/ or code it reaches changes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Findings on main, listed in a container set up as CI's (2026-12-27, clippy --features video --all-targets): six needless borrows in the srtp target (fuzz/src/lib.rs, lines 152, 155 and 185) and the undeclared cfg ost_coverage in desktop/src/link_gate.rs and teams_link.rs, which the crate compiles in; the main workspace's crates declare it. rustfmt: four places in check_safe_html. With TASK-1105's change the list is the same, line numbers aside.

Two dead-code warnings in src/calling/much.rs (MAX_SPEAKERS, rate) are the engine's without its audio feature; they don't fail clippy of fuzz/ and stay.

Built so far: the findings are fixed, and .github/workflows/fuzz-replay.yml checks the format before the build and runs clippy with -D warnings after the replay.
Open: a run of the two steps, and a drill for each.
<!-- SECTION:NOTES:END -->
