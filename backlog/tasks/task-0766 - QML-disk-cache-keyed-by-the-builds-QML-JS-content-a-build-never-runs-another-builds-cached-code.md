---
id: TASK-0766
title: >-
  QML disk cache keyed by the build's QML/JS content: a build never runs another
  build's cached code
status: To Do
assignee: []
created_date: '2026-12-12T10:35:00Z'
labels:
  - qml
  - reliability
dependencies: []
references:
  - desktop/build.rs
  - desktop/src/main.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt keeps the units it compiles at run time (OST's qml/*.mjs modules, which aren't compiled ahead of time) in ~/.cache/OST/qmlcache, named by the file's qrc path and checked only by the resource's time stamp (Qt 6.10/6.12 CompilationUnit::verifyHeader: no content hash). Two builds whose resources carry the same time stamp share each other's compiled JavaScript: a build loaded another build's older html_attr.mjs (an empty event page). Package builds use rcc format 1 (no time stamps), so Qt never saves those units and released packages aren't affected; builds from a checkout (format 3, file times) are, and any packaging change that gives rcc time stamps would expose users.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The QML disk cache lives in a folder named by a hash of the shipped QML and JS sources (computed at build time), so a build only ever reads units compiled from its own sources; other builds' folders are removed
- [ ] #2 A test fails when the compiled-in key doesn't match the sources on disk (build.rs not rerun) and when two different contents give the same key
- [ ] #3 QML_DISK_CACHE_PATH set from outside is respected (test harness, measurements)
<!-- AC:END -->
