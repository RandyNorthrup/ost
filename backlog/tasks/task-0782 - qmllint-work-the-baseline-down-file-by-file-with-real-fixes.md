---
id: TASK-0782
title: 'qmllint: work the baseline down file by file with real fixes'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-13T20:11:00Z'
labels:
  - qml
  - lint
dependencies: []
references:
  - tools/lint/qmllint-baseline.json
  - tools/lint/qmllint.py
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/lint/qmllint-baseline.json holds the QML findings that predate the lint check (32,842 in 353 files on main 44028459). It may only shrink, but nothing was shrinking it. Shrink it file by file by fixing the findings properly: typed properties, required properties for delegate roles, pragma ComponentBehavior: Bound, qualified lookups (root.x, id.x), typed theme references, correct imports. No dodges: no bracket indexing to hide an access, no untyped var detours, no qmllint disable comments or other suppressions. Every change is behaviour- and look-neutral and makes nothing slower. Files an open PR touches are skipped until it merges. Findings that cannot be fixed properly (qmllint limitations, the Rust backends until qmllint sees their types (TASK-0664, #408), the theme where it needs TASK-0666s coordinated change) stay, with the reason recorded here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each PR lowers the baseline only for the files it changes, by fixing findings, with each files before/after counts in its body, and raises no count
- [ ] #2 No lint dodges: no bracket indexing, untyped var detours, qmllint disable comments or suppressions
- [ ] #3 Each change is behaviour- and look-neutral: node --test desktop/tests and the QML lint (CIs qmllint 6.10.2) pass, and non-trivial changes are live-checked with the harness on a build box
- [ ] #4 Nothing gets slower than main: no lazily created object or binding becomes eager
- [ ] #5 Findings left in the baseline that cannot be fixed properly are listed here with the reason
<!-- AC:END -->
