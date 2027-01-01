---
id: TASK-1408
title: >-
  Flatpak: the build on main stops at the identity broker plugin (stdlib.h not
  found)
status: In Progress
assignee: []
created_date: '2026-12-28T12:48:00Z'
updated_date: '2026-12-28T12:48:00Z'
labels:
  - ci
  - packaging
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Release dry run 52281582790 (2026-12-28, main as of 175039799e) couldn't build the Flatpak: src/websso_plugin.cpp stopped with "cstdlib:83: fatal error: stdlib.h: No such file or directory". desktop/build.rs gives Qt's header folders to the compiler with -isystem; in the KDE runtime Qt's base folder is /usr/include itself, which then stands ahead of libstdc++'s folders, and <cstdlib>'s #include_next finds nothing after it. In main since the plugin came (2026-12-17); no released version has the plugin. A release from main would have stopped here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Flatpak builds in a release dry run of main
- [ ] #2 The plugin is in the Flatpak, the .deb and both .rpms as before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: build.rs no longer names /usr/include (the compiler searches it anyway); every other folder stays. Shown with a two-line program: the same error with -isystem /usr/include, none without. TASK-1193's Flatpak trial built green with the same change on KDE's 6.12 runtime. Left: both criteria need a release dry run, as no pull request check builds the Flatpak.
<!-- SECTION:NOTES:END -->
