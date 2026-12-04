---
id: TASK-0525
title: >-
  Security advisories from Serph91P (2026-11-26): token-file opt-in, log
  permissions, sign-out web storage retry, release gating, AUR host key rotation
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T04:29:00Z'
updated_date: '2026-12-04T04:29:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Five private advisories reported by `Serph91P` against v0.3.0 are not fully fixed on main:
- GHSA-j86v-82wr-cgm2: OST_NO_KEYRING turns on the plaintext token file when merely present, so OST_NO_KEYRING=0 or empty opts in.
- GHSA-37vh-w7w2-5ph9: desktop logs owner-only. Built so far: TASK-0412 (v0.4.1) creates the current log 0600; TASK-0500 (main) makes the folder 0700 and rotates through RotatingLog. Left: a previous (rotated) log left by an older version keeps its mode.
- GHSA-jw27-jmvh-x4hw: the sign-out marker is removed even when deleting the web storage failed, so a failed wipe is never retried.
- GHSA-fghj-f8c2-qrxp: release.yml publishes without checking CI passed for the exact commit, and uploads with --clobber (a published release's files can be replaced; the backfill replaces SHA256SUMS). Built so far: TASK-0514 creates releases as drafts and publishes after every file is attached.
- GHSA-m5q3-mv7p-pgcx: Built so far: TASK-0482 pinned AUR's ed25519 host key with StrictHostKeyChecking. Left: a written rotation procedure, and the threat model still lists it as open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST_NO_KEYRING enables the token file only for 1/true/yes/on; unset, empty, 0, false and invalid values keep the keyring, with a regression test; the Settings opt-in still works
- [ ] #2 The current and previous desktop logs and the log folder end up owner-only, including files left by older versions, with a test
- [ ] #3 The sign-out marker stays until every web storage folder is gone or absent; a failed removal is logged as incomplete and retried at the next start, with a test
- [ ] #4 A non-dry-run release waits for a successful CI run (push to main) on the exact commit and fails otherwise, with tests of the decision logic
- [ ] #5 Release jobs never replace a file of a published release (no --clobber on published releases; the backfill adds its own checksum file instead of replacing SHA256SUMS)
- [ ] #6 update-aur.sh documents how to rotate the pinned AUR host key and fails closed on any other key; the threat model marks L-01 fixed
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. src/config: parse OST_NO_KEYRING as a boolean opt-in (1/true/yes/on), test every value.
2. src/log_file: make an existing previous log owner-only at open; test with 0644/0777 files and folder.
3. desktop backend: remove_web_storage reports success; keep the marker on failure, warn that cleanup is incomplete; test a failed removal then a retry.
4. release.yml: gate job waiting for CI success on the exact SHA (tools/ci/release-gate.mjs, node tests); refuse to replace files of a published release; backfill adds its own checksum file.
5. update-aur.sh: rotation procedure, explicit known_hosts files; threat model L-01 row.
6. CHANGELOG, PR, CI, Codex.
<!-- SECTION:PLAN:END -->
