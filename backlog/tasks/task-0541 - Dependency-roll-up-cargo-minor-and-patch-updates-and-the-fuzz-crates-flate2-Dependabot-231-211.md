---
id: TASK-0541
title: >-
  Dependency roll-up: cargo minor and patch updates and the fuzz crate's flate2
  (Dependabot #231, #211)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T22:16:00Z'
updated_date: '2026-12-04T22:16:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex doesn't review Dependabot's pull requests, so they can't pass the merge gate. Redo the cargo minor/patch group and the fuzz lock update on our own branch, with fresh third-party notices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The twelve updates of #231 and fuzz's flate2 1.1.11 are in Cargo.lock and fuzz/Cargo.lock, with the third-party notices regenerated
- [ ] #2 ost-desktop (with the test harness) and teams-cli build, the desktop unit tests pass, and CI passes
<!-- AC:END -->
