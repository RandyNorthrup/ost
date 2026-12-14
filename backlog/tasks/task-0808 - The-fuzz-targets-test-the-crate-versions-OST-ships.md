---
id: TASK-0808
title: The fuzz targets test the crate versions OST ships
status: To Do
assignee: []
created_date: '2026-12-14T06:34:00Z'
labels:
  - ci
  - dependencies
  - fuzzing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
fuzz/Cargo.lock had drifted behind Cargo.lock on 40 shared crates (serde 1.0.229 for 1.0.230, zbus 6.2.1 for 6.6.0, cc, tract, regex and more), so the fuzzers tested older dependencies than the packages ship. Dependabot updated it on its own monthly schedule, apart from the workspace's weekly updates, and a workspace bump that moved an exact pin (jiff in #579) broke the fuzz replay only after it had installed its packages.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every crate both locks have is at Cargo.lock's version in fuzz/Cargo.lock
- [ ] #2 Dependabot updates the workspace and the fuzz targets in one cargo entry (directories / and /fuzz, the same group and schedule)
- [ ] #3 The audit job checks first, in seconds, that fuzz/Cargo.lock still resolves its manifests (cargo metadata --locked)
<!-- AC:END -->
