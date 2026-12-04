---
id: TASK-0525
title: >-
  Security advisories from Serph91P (2026-11-26): token-file opt-in, log
  permissions, sign-out web storage retry, release gating, AUR host key rotation
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T04:29:00Z'
updated_date: '2026-12-04T05:29:00Z'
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
- [x] #1 OST_NO_KEYRING enables the token file only for 1/true/yes/on; unset, empty, 0, false and invalid values keep the keyring, with a regression test; the Settings opt-in still works
- [x] #2 The current and previous desktop logs and the log folder end up owner-only, including files left by older versions, with a test
- [x] #3 The sign-out marker stays until every web storage folder is gone or absent; a failed removal is logged as incomplete and retried at the next start, with a test
- [x] #4 Release jobs never replace a file of a published release (no --clobber on published releases; the backfill adds its own checksum file instead of replacing SHA256SUMS)
- [x] #5 update-aur.sh documents how to rotate the pinned AUR host key and fails closed on any other key; the threat model marks L-01 fixed
- [x] #6 A non-dry-run release runs CI on the tag's exact commit and attaches or publishes nothing unless it passes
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built so far (before this task): TASK-0412 (0.4.1) current log 0600; TASK-0500 (main) log folder 0700 + RotatingLog; TASK-0514 (main) releases drafted, published after all files; TASK-0482 (main) AUR ed25519 key pinned.
- src/config: no_keyring_opt_in (1/true/yes/on only), keyring_disabled public; the backend's token_storage_json uses it.
- src/log_file: an existing previous log is made owner-only on open (keep); test with 0666 files, a 0777 folder and rotation.
- desktop backend: remove_web_storage returns whether all are gone; wipe_marked_web_storage keeps the marker on failure (error log); test with a read-only folder, then the retry.
- Release: ci.yml gets workflow_call; release.yml's job ci calls it on the tag's commit and the release job needs it. A lookup of main's earlier CI run was rejected: prune-runs.yml deletes older main runs (v0.4.2's commit has no CI run left). CI's concurrency group now includes the workflow name, so the called run and main's own run of a commit don't cancel each other. tools/ci/release-gate.mjs refuses a published release; the backfill only adds new files with its own .SHA256SUMS. Node tests: desktop/tests/release_gate.test.mjs.
- update-aur.sh: rotation procedure; UserKnownHostsFile, GlobalKnownHostsFile /dev/null, UpdateHostKeys no. Live: the pinned key reaches authentication, a wrong key gives "Host key verification failed".
- Checks: lib tests (storage_tests, log_file) pass on testpc2; node tests pass; actionlint clean. release.yml not run (agent rules). Repository settings (immutable releases, v* tag ruleset) are Randy's.
- PR #219.

- Desktop test backend::web_storage_tests (3, including a_failed_web_storage_wipe_keeps_the_note_and_is_retried) passes on testpc2.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hardening from five private reports by `Serph91P` (PR #219).

Changes:
- OST_NO_KEYRING opts in to the token file only for 1/true/yes/on; unset, empty, 0, false and anything else keep the keyring. Settings' "forced" flag uses the same check.
- A previous desktop log left by an older version is made owner-only (the current log was 0600 since 0.4.1; the folder 0700 since TASK-0500).
- The sign-out web-storage marker stays until every folder is removed or absent; a failed wipe is logged as incomplete and retried at the next start or quit.
- Release: release.yml calls ci.yml (new workflow_call) on the tag's exact commit and the release job needs it; tools/ci/release-gate.mjs refuses to attach to a published release; the bundled-source backfill only adds new files with its own .SHA256SUMS. CI's concurrency group includes the workflow name.
- update-aur.sh: AUR host key rotation procedure; only the pinned known_hosts is trusted. Threat model: L-01 fixed, a release-integrity row added.
- Docs: CHANGELOG, SECURITY.md acknowledgements, docs/desktop.md.

Tests: storage_tests::only_an_explicit_yes_in_ost_no_keyring_selects_the_token_file, log_file::current_and_previous_logs_end_up_owner_only, web_storage_tests::a_failed_web_storage_wipe_keeps_the_note_and_is_retried (testpc2), desktop/tests/release_gate.test.mjs; CI green; actionlint clean; ssh against aur.archlinux.org with the pinned key and with a wrong key.

Not verified: release.yml wasn't run (its ci job and backfill changes run first at the next release/backfill). Immutable releases and a v* tag ruleset are repository settings for Randy.
<!-- SECTION:FINAL_SUMMARY:END -->
