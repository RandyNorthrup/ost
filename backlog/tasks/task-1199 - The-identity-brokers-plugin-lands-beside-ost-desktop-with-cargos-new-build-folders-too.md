---
id: TASK-1199
title: >-
  The identity broker's plugin lands beside ost-desktop with cargo's new build
  folders too
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-26T07:23:00Z'
labels:
  - ci
  - packaging
  - flatpak
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/build.rs copies the identity broker's sign-in plugin (libost-websso.so) beside ost-desktop by taking the third folder above the build script's OUT_DIR. Cargo 1.100 and later put OUT_DIR one level deeper (<profile>/build/<crate>/<hash>/out instead of <profile>/build/<crate>-<hash>/out), so the plugin lands in target/release/build/ and the Flatpak's install step finds nothing. Flathub's Rust extension is 1.101.0 on freedesktop 25.08 and 1.100.1 on 26.08 (checked on a box 2026-12-26), so the Flatpak of main and of release/0.6.x fails today. ci.yml's 'Harness QML is left out' step globs the old folder names the same way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 build.rs finds cargo's profile folder as the folder above the nearest one named build in OUT_DIR; with none it stops the build with a sentence and never puts the plugin elsewhere
- [ ] #2 Tests cover both layouts' real paths, one with a --target triple and one whose target folder has a build folder further up; a red drill with the old three-folders-up rule fails them
- [ ] #3 ci.yml's 'Harness QML is left out' finds the resource lists in both layouts and still fails when it finds none
- [ ] #4 A Flatpak build of main on freedesktop 25.08 with Rust 1.101.0 installs the plugin
- [ ] #5 A cherry-pick for release/0.6.x is ready on a branch, compiled, and the hotfix notes say 0.6.9 needs it
<!-- AC:END -->
