---
id: TASK-0948
title: >-
  Reproducible build: both builds install the same Ubuntu packages (one archive
  snapshot per run)
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-22T00:26:00Z'
updated_date: '2026-12-22T00:29:00Z'
labels:
  - ci
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CI's Reproducible build compares two builds of one commit, but each build installs its Ubuntu packages from the live archive when it starts. On #843 (9f0bae807) an Ubuntu update landed between the two: one bundled krb5 1.22.1-2ubuntu4.3, the other 4.4, and the compare failed on apt's timing, not on OST's build. Both builds should install from the same snapshot of the archive (snapshot.ubuntu.com), so the comparison measures only the build.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both builds of the Reproducible build workflow install from one snapshot.ubuntu.com time fixed for the run, and a build stops if the snapshot can't be used rather than falling back to the live archive
- [ ] #2 Red-drilled: a run whose second build uses an earlier snapshot (krb5 4.3 against 4.4) fails the comparison
- [ ] #3 docs/security/reproducible-builds.md says how CI pins the archive, and its rebuild-a-release recipe pins it the same way
<!-- AC:END -->
