---
id: TASK-0543
title: >-
  esbuild 0.28.2 for the Loop loader bundle (Dependabot #243): rebuild
  fluid-loader.js and check Loop live
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-05T02:53:00Z'
updated_date: '2026-12-05T02:54:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dependabot proposes esbuild 0.25.0 -> 0.28.2 for desktop/vendor/fluid-loader. esbuild only builds the bundle that's embedded in the binary, so the bundle must be rebuilt with the pinned toolchain, shown to be reproducible, and a Loop component checked live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 fluid-loader.js rebuilt with esbuild 0.28.2 in Ubuntu 26.04 (CI's Node), and two builds in different folders are identical
- [ ] #2 The licence list (THIRD-PARTY-LICENSES.md) is current
- [ ] #3 A Loop component made, typed into and discarded live with a test account, with the new bundle
<!-- AC:END -->
