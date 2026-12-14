---
id: TASK-0807
title: The Flatpak's crate sources are generated from Cargo.lock, not committed
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-14T06:21:00Z'
updated_date: '2026-12-14T06:22:00Z'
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
- [ ] #4 A release dry run builds the Flatpak with the generated file
<!-- AC:END -->
