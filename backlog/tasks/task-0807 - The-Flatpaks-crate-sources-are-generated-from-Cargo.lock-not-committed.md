---
id: TASK-0807
title: The Flatpak's crate sources are generated from Cargo.lock, not committed
status: Done
assignee:
  - '@claude'
created_date: '2026-12-14T06:21:00Z'
updated_date: '2026-12-14T08:04:00Z'
labels:
  - packaging
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/packaging/flatpak/cargo-sources.json (flatpak-cargo-generator's list of the crates in Cargo.lock) was committed and documented as "regenerate it whenever Cargo.lock changes", but release.yml regenerates it before every Flatpak build, so the committed copy was only read by builds by hand, and it drifted silently (on main: serde 1.0.229 for 1.0.230, a stale qt-build-utils). Dependabot's #579 made it drift again. Decision (coordinator, 2026-12-14): stop committing it; one script generates it for release.yml and for builds by hand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 cargo-sources.json is no longer in the repository and is ignored by git
- [x] #2 One script (desktop/packaging/flatpak/cargo-sources.sh) generates it with the pinned flatpak-cargo-generator and hashed requirements, and release.yml's Flatpak job runs it
- [x] #3 just flatpak-sources runs it, and the manifest's header and docs/desktop.md say to run it before a Flatpak build by hand
- [x] #4 A release dry run builds the Flatpak with the generated file
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Release dry run 49226515921 on 09dae5323 (success): the Flatpak job ran cargo-sources.sh ("desktop/packaging/flatpak/cargo-sources.json from Cargo.lock"), built module ost with it, and the bundle passed its start and --check-web (exit 0).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Flatpak's crate sources (cargo-sources.json) are generated from Cargo.lock on demand instead of committed, so they can't drift.

- desktop/packaging/flatpak/cargo-sources.sh: the one place the generator is pinned (flatpak-cargo-generator.py at an exact commit and SHA-256, hashed requirements); release.yml's Flatpak job runs it.
- just flatpak-sources runs it; the manifest header and docs/desktop.md say to before a by-hand build.
- The file is removed and ignored by git; SECURITY.md points at the script.

Tests: release dry run 49226515921: the Flatpak built from the generated file and passed --check-web.
<!-- SECTION:FINAL_SUMMARY:END -->
