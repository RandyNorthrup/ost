---
id: TASK-0948
title: >-
  Reproducible build: both builds install the same Ubuntu packages (one archive
  snapshot per run)
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-22T00:26:00Z'
updated_date: '2026-12-26T05:35:00Z'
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
- [ ] #4 Every apt step in the workflows (ci.yml, release.yml, reproducible.yml, agent-build.yml and the rest) has its own timeout-minutes (about 8) and one retry, so a hung apt costs minutes, not the job's whole limit
- [ ] #5 What hangs is found and written down: apt-mirror.sh, the Azure mirror, or a dpkg/apt lock. Seen on 2026-12-22: #858's Format job hung in "Install cargo and rustfmt" (run 50978506853, job 157382186136) and #848's Clippy in "Install build dependencies" from 05:02 UTC (run 50976603113)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: code on branch task-repro-apt-snapshot, not merged. (Collection 2026-12-25: this file comes to main as it was on that branch. No other task on main pins the Reproducible build workflow to one archive snapshot or gives apt steps their own timeouts; TASK-0453 and TASK-0572 pin snapshot.ubuntu.com only for the bundled libraries sources. Owner: ci.)

- State check 2026-12-26 (main babc5d5f7): no criterion proven on main; In Progress is right: the code is on the pushed branch task-repro-apt-snapshot (074e04cb2) with no PR, so main pins no archive snapshot and has no per-step apt timeouts. Missing: a PR rebased on main and its Reproducible build run (#1, #2's red drill), the docs (#3), the apt timeouts on every workflow (#4), and #5's finding written down. Owner: ci.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
created: 2026-12-22T05:54:00Z

---

Added 2026-12-22 for main after 0.6.1, at the coordinator's request. Two apt hangs in one night cost a job's full time limit each (Format and Clippy on release/0.6.1 PRs).

---
<!-- COMMENTS:END -->
