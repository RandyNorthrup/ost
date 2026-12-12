---
id: TASK-0767
title: >-
  Compile OST's qml/*.mjs modules ahead of time (every packaged start recompiles
  them)
status: To Do
assignee: []
created_date: '2026-12-12T10:39:00Z'
labels:
  - performance
  - qml
dependencies: []
references:
  - desktop/build.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's JavaScript modules (qml/*.mjs) are added to the binary as plain resources, so Qt compiles every one from source at run time. Released packages build their resources without time stamps (rcc format 1), so Qt never even caches the result: every start of the AppImage, .deb, .rpm or tarball parses and compiles all of them again. qt-build-utils already runs qmlcachegen over the QML module's files and registers the compiled units; the .mjs modules can go through the same path (they're lowercase, so they don't become QML types in qmldir).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every qml/*.mjs module is compiled by qmlcachegen into the binary and loaded from there (no 'No pre-compiled unit found' for any .mjs in a qt.qml.diskcache log of a start)
- [ ] #2 A test or build check fails if an .mjs module is shipped without its compiled unit
- [ ] #3 Cold and warm start-up of the AppImage's library stack (qml_ready, first frame, chat list), measured on linuxlt against main, alternating, is at or below main's
<!-- AC:END -->
