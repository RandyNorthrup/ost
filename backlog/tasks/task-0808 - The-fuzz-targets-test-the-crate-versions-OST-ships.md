---
id: TASK-0808
title: The fuzz targets test the crate versions OST ships
status: Done
assignee:
  - '@claude'
created_date: '2026-12-14T06:34:00Z'
updated_date: '2026-12-14T06:35:00Z'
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
- [x] #1 Every crate both locks have is at Cargo.lock's version in fuzz/Cargo.lock
- [x] #2 Dependabot updates the workspace and the fuzz targets in one cargo entry (directories / and /fuzz, the same group and schedule)
- [x] #3 The audit job checks first, in seconds, that fuzz/Cargo.lock still resolves its manifests (cargo metadata --locked)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- fuzz/Cargo.lock: every crate both locks take from crates.io moved to Cargo.lock's version with cargo update --precise (40 crates; serde 1.0.230, zbus 6.6.0, cc, tract 0.23.11, regex, syn, uuid…); a script on testpc1 compared the locks after each round until none differed. cargo metadata --locked resolves it.
- .github/dependabot.yml: one cargo entry with directories ["/", "/fuzz"] (weekly, the cargo-minor-and-patch group, foreign-types' pin); the fuzz-only monthly entry is gone. GitHub's docs don't say whether a group over two directories opens one PR or one per directory: at worst two PRs on the same Monday.
- ci.yml's audit job: first step `cargo metadata --locked --manifest-path fuzz/Cargo.toml` (seconds), so a bump that moves an exact pin fails at once instead of in the fuzz replay after its package installs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The fuzz targets now test the crate versions OST ships, and future dependency updates cover both locks.

- fuzz/Cargo.lock synced to Cargo.lock: all 40 shared crates that had drifted (serde, zbus, cc, tract, regex…).
- Dependabot: one cargo entry for / and /fuzz, so the fuzz lock moves with the weekly group.
- CI: the audit job first checks the fuzz lock resolves (cargo metadata --locked), so a stale fuzz lock fails a PR in seconds.
<!-- SECTION:FINAL_SUMMARY:END -->
