---
id: TASK-0541
title: >-
  Dependency roll-up: cargo minor and patch updates and the fuzz crate's flate2
  (Dependabot #231, #211)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T22:16:00Z'
updated_date: '2026-12-04T23:37:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex doesn't review Dependabot's pull requests, so they can't pass the merge gate. Redo the cargo minor/patch group and the fuzz lock update on our own branch, with fresh third-party notices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The twelve updates of #231 and fuzz's flate2 1.1.11 are in Cargo.lock and fuzz/Cargo.lock, with the third-party notices regenerated
- [ ] #2 ost-desktop (with the test harness) and teams-cli build, the desktop unit tests pass, and CI passes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Each crate of #231 moved with cargo update -p <crate> --precise on main's lock (the minimal resolution also moved their transitive crates; atomic and an old windows-sys dropped out). fuzz/Cargo.lock: flate2 1.1.11 (#211).
- Notices regenerated on linuxlt with cargo-about 0.9.3 (CI's musl binary, SHA-256 checked); --check passes.
- Flatpak cargo-sources.json regenerated with release.yml's pinned flatpak-cargo-generator.py and requirements (Codex on PR #237); only the updated crates' entries change.
- testpc2 (--locked): ost-desktop with test-harness and teams-cli build; cargo test -p ost-desktop --features test-harness --bins: 181 passed; fuzz/ checks. The 9 dead-code warnings of a featureless teams-cli build were there before.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Dependabot's cargo minor/patch group (#231) and the fuzz crate's flate2 update (#211), redone on our own branch because Codex doesn't review bot PRs.

- Cargo.lock: anyhow 1.0.105, ashpd 0.14.3, bytes 1.12.2, cc 1.12.0, clap 4.6.10, flate2 1.1.11, openh264/openh264-sys2 0.9.10, regex 1.13.2, tract 0.23.11, uuid 1.29.3, zbus 6.5.0.
- fuzz/Cargo.lock: flate2 1.1.11.
- Third-party notices and the Flatpak cargo-sources.json regenerated.

Checks: ost-desktop (test harness) and teams-cli build; desktop unit tests pass (181); fuzz/ checks; CI on the PR.
<!-- SECTION:FINAL_SUMMARY:END -->
