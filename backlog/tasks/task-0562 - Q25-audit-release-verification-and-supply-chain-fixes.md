---
id: TASK-0562
title: 'Q25 audit: release verification and supply-chain fixes'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-05T22:46:00Z'
updated_date: '2026-12-05T22:57:00Z'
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
- [x] #1 tools/verify-release.sh fails when the folder holds a file SHA512SUMS doesn't list (other than the signature, key and sums files) and names every file it verified; a test covers both
- [x] #2 A release.yml dry run never signs with the production ML-DSA-87 key
- [x] #3 AUR_SSH_KEY is only in the environment of the step that pushes to the AUR
- [x] #4 Release builds from a tag restore no Actions caches (dry runs may)
- [x] #5 ci.yml's docs-only skip never skips a change to a docs file that builds or tests read (the policy example, the CBOM, the release key, docs/desktop.md)
- [x] #6 fuzz/Cargo.lock has none of the RustSec advisories the main lockfile is free of (RUSTSEC-2026-0370/0371/0372)
- [x] #7 install-hfp-calls.sh renders the system D-Bus policy straight into a root-owned file (never a user-writable temporary file sudo installs), and its text says what the ModemManager name grant lets the user's processes do
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. verify-release.sh: named files or every non-metadata file must be listed and match; node test.
2. release.yml: no key or signing in dry runs; AUR key only in the push step; caches only in dry runs.
3. ci.yml: build-read docs files count as code; Lint required.
4. fuzz workspace gets the zbus 6 patches; lock re-resolved.
5. install-hfp-calls.sh: root-owned rendering, truthful text.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Findings (Q25 Antigravity security pass on 42cf9547, each verified by hand):
- #8 verify-release.sh passed a folder holding a file SHA512SUMS doesn't list (sha512sum -c --ignore-missing; it only required one listed file to be present).
- #9 a dry run (any branch) signed SHA512SUMS and the CBOM with the production ML-DSA-87 key; AUR_SSH_KEY was in the whole aur job's environment.
- #24 release builds restored Actions caches written by runs on main (cargo unpacks a cached .crate without checking it against Cargo.lock again).
- #25 the docs-only CI skip also covered docs files that builds, tests or releases read.
- Own finding: fuzz/Cargo.lock still had zbus 5 and zvariant (RUSTSEC-2026-0370/0371/0372, Scorecard's Vulnerabilities alert): the fuzz workspace didn't have the main workspace's vendored zbus 6 patches.
- #12 install-hfp-calls.sh installed a policy rendered into a user-writable temporary file, after its prompts; #10 its text said nobody else gains anything.

Changes:
- verify-release.sh: checks the files named after the folder, else every file but the signatures, key, sums files and attestation bundle; each must be listed in SHA512SUMS and match, and is named in the output. desktop/tests/verify_release.test.mjs stands in for openssl and sha256sum (no ML-DSA OpenSSL on the runners) and covers an unlisted file (fails on the old script), named files, a changed file and an empty folder.
- release.yml: a dry run's MLDSA_KEY is empty and the step stops before signing; AUR_SSH_KEY is only in the push step (its presence is read with secrets.AUR_SSH_KEY != ''); every actions/cache step runs only in dry runs.
- ci.yml: docs/security/cbom.cdx.json, policy.example.json, keys/* and docs/desktop.md count as code; Lint is one of the jobs a skip needs (8).
- fuzz/Cargo.toml: [patch.crates-io] ksni and zbus-secret-service-keyring-store from ../vendor; lockfile re-resolved on testpc2 (cargo metadata): zbus 6.2.1 only, no zvariant.
- install-hfp-calls.sh: sed | sudo sh -c (mktemp next to the policy, chown root, chmod 644, mv); the script's text and PRIVACY.md say what the name grant allows, including that other users can list the calls with the caller's name, as with a real modem (the GetManagedObjects caller-name path is filed in TASK-0568).
- Docs: release-signing.md and SECURITY.md describe the new verification and dry-run rule.

Not run: release.yml itself (no dry run started, per the rules); the node test runs in CI's JavaScript tests job (testpc2 has no node).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Release verification and supply-chain fixes from the Q25 re-audit.

- tools/verify-release.sh checks every file in the folder (or the files named) and fails on one SHA512SUMS doesn't list; it names each file it verified. Tested in desktop/tests/verify_release.test.mjs.
- release.yml: dry runs never get or use the ML-DSA-87 release key; AUR_SSH_KEY is only in the AUR push step; release builds restore no Actions caches (dry runs still do).
- ci.yml: the docs-only skip no longer covers docs files that builds, tests or releases read, and needs Lint too.
- Fuzz workspace: the zbus 6 patches, so its lockfile no longer has zvariant (RUSTSEC-2026-0370/0371/0372).
- install-hfp-calls.sh renders the system D-Bus policy straight into a root-owned file; its text and PRIVACY.md say what the ModemManager name grant allows.

Tests: the node test (CI's JavaScript tests). release.yml wasn't run (no dry run).
<!-- SECTION:FINAL_SUMMARY:END -->
