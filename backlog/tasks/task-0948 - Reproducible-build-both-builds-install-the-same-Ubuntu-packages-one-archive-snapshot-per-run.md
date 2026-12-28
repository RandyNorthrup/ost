---
id: TASK-0948
title: >-
  Reproducible build: both builds install the same Ubuntu packages (one archive
  snapshot per run)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-22T00:26:00Z'
updated_date: '2026-12-26T18:32:00Z'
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
- [x] #1 Both builds of the Reproducible build workflow install from one snapshot.ubuntu.com time fixed for the run, and a build stops if the snapshot can't be used rather than falling back to the live archive
- [x] #2 Red-drilled: a run whose second build uses an earlier snapshot (krb5 4.3 against 4.4) fails the comparison
- [x] #3 docs/security/reproducible-builds.md says how CI pins the archive, and its rebuild-a-release recipe pins it the same way
- [x] #4 Every apt install in the workflows goes through tools/ci/apt-install.sh, with a time limit per try, up to three tries and a report of what hung, so a hung apt costs minutes, not the job's whole limit (reworded 2026-12-26 by the coordinator: a limit per try instead of timeout-minutes per step)
- [x] #5 What hangs is found and written down: apt-mirror.sh, the Azure mirror, or a dpkg/apt lock. Seen on 2026-12-22: #858's Format job hung in "Install cargo and rustfmt" (run 50978506853, job 157382186136) and #848's Clippy in "Install build dependencies" from 05:02 UTC (run 50976603113)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1071): both builds install from one snapshot.ubuntu.com time fixed for the run (tools/ci/apt-snapshot.sh, the workflow's snapshot job), stopping rather than falling back to the live archive; docs/security/reproducible-builds.md says how. (Collection 2026-12-25: this file comes to main as it was on that branch. No other task on main pins the Reproducible build workflow to one archive snapshot or gives apt steps their own timeouts; TASK-0453 and TASK-0572 pin snapshot.ubuntu.com only for the bundled libraries sources. Owner: ci.)

- State check 2026-12-26 (main babc5d5f7): no criterion proven on main; In Progress is right: the code is on the pushed branch task-repro-apt-snapshot (074e04cb2) with no PR, so main pins no archive snapshot and has no per-step apt timeouts. Missing: a PR rebased on main and its Reproducible build run (#1, #2's red drill), the docs (#3), the apt timeouts on every workflow (#4), and #5's finding written down. Owner: ci.
- #4 (as reworded): built on main by 1d6aafd2d (tools/ci/apt-install.sh, 2026-12-23), not by this branch. Checked 2026-12-26 on main babc5d5f7 plus this branch: tools/lint/apt_installs.sh passes (every apt install in the workflows and CI scripts goes through apt-install.sh), and a grep of .github/workflows finds no direct apt-get install; ci.yml:304 only reads docs/desktop.md's sudo apt install line. apt-snapshot.sh installs nothing any more since f8b7234fb (it checks the snapshot with the runner's CA bundle, mounted read-only).
- #5: what hung was apt's single-connection downloads from azure.archive.ubuntu.com trickling at 25-110 kB/s: bytes keep coming, so Acquire::http::Timeout never fires. No deadlock and no dpkg lock. Proof: 0.6.3's Release run 51321139902, job 158544780013 (ci / Ubuntu 26.10 package, 11:30-12:43 UTC on 12-23), logged 'Fetched 5890 kB in 3min 54s (25.1 kB/s)' and 'Fetched 36.7 MB in 6min 17s (97.2 kB/s)'. Written down in apt-install.sh's header and 1d6aafd2d's message.

Runs (2026-12-26, ci; the branch at e3f4e7778, the same code after its rebase on main: range-diff "=" for both code commits, reproducible.yml, apt-snapshot.sh and the docs unchanged): base run 51942661925 green at 13:36:32 UTC (snapshot, both builds, compare: bit-for-bit the same); red drill run 51958033348 (wip/task-0948-drill: the second build one snapshot earlier) failed at compare at 15:52:22 UTC for the right reason: compare-builds.sh "DIFFERS OST-0.6.7-repro-x86_64.AppImage", and in diffoscope's package table only krb5's four libraries differ, libgssapi-krb5-2, libk5crypto3, libkrb5-3 and libkrb5support0 (1.22.1-2ubuntu4.4 against 4.3), nothing else. #1 by the base run, #2 by the drill; #3 by docs/security/reproducible-builds.md (how CI pins the archive; its rebuild recipe pins it the same way). After the next prune pass (run 51974454118, 16:22 UTC, 2255 runs, deleting 28) both runs were still listed (gh api runs/<id>).

#1: a second base run, #1071's own Reproducible build run 51974945263 on 8e1a20b35: green at 18:30:54 UTC (snapshot, both builds, compare: bit-for-bit the same).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
created: 2026-12-22T05:54:00Z

---

Added 2026-12-22 for main after 0.6.1, at the coordinator's request. Two apt hangs in one night cost a job's full time limit each (Format and Clippy on release/0.6.1 PRs).

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Both builds of the Reproducible build now install the same Ubuntu packages (#1071).

Changes:
- tools/ci/apt-snapshot.sh pins apt to snapshot.ubuntu.com as of an hour before the run; the workflow's snapshot job fixes that time once for both builds. It checks the snapshot server with the runner's CA bundle (installs nothing), stops rather than fall back to the live archive, and stops when an installed package is newer than the snapshot's.
- docs/security/reproducible-builds.md says how CI pins the archive; its rebuild recipe pins it the same way.
- Every apt install already goes through tools/ci/apt-install.sh (1d6aafd2d); the hangs were trickling Azure mirror downloads (#5).

Tests:
- Base run 51942661925 green (bit-for-bit the same); red drill run 51958033348 (second build one snapshot earlier) failed at compare on krb5's four libraries only.
<!-- SECTION:FINAL_SUMMARY:END -->
