---
id: TASK-0562
title: 'Q25 audit: release verification and supply-chain fixes'
status: To Do
assignee: []
created_date: '2026-12-05T22:46:00Z'
labels:
  - security
  - ci
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fixes from the Q25 pre-0.5.0 security re-audit (Antigravity security pass on 42cf9547, verified by hand): release verification, release signing, release-build caches, the CI docs-only skip, the fuzz lockfile's advisories and the headset-calls installer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tools/verify-release.sh fails when the folder holds a file SHA512SUMS doesn't list (other than the signature, key and sums files) and names every file it verified; a test covers both
- [ ] #2 A release.yml dry run never signs with the production ML-DSA-87 key
- [ ] #3 AUR_SSH_KEY is only in the environment of the step that pushes to the AUR
- [ ] #4 Release builds from a tag restore no Actions caches (dry runs may)
- [ ] #5 ci.yml's docs-only skip never skips a change to a docs file that builds or tests read (the policy example, the CBOM, the release key, docs/desktop.md)
- [ ] #6 fuzz/Cargo.lock has none of the RustSec advisories the main lockfile is free of (RUSTSEC-2026-0370/0371/0372)
- [ ] #7 install-hfp-calls.sh renders the system D-Bus policy straight into a root-owned file (never a user-writable temporary file sudo installs), and its text says what the ModemManager name grant lets the user's processes do
<!-- AC:END -->
