---
id: TASK-0891
title: >-
  Harness builds: the QML archive (~600 MB, ~1,085 objects) costs minutes on
  every QML change
status: To Do
assignee: []
created_date: '2026-12-19T00:25:00Z'
labels:
  - harness
  - build
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/build.rs builds every QML file of the module through qmlcachegen into C++, and cxx-qt-build compiles them with the bridges into one static archive, libost-desktop-cxxqt-generated.a, through cc-rs. In a test-harness build that is ~1,085 objects and ~600 MB (2026-12-19, testpc1), ~430 of them the harness mode files TASK-0866 split out. cc-rs adds objects to the archive in batches of at most 4,000 bytes of paths (~28 objects with this build directory), and GNU ar rewrites the whole archive for each batch, so the archive is written ~39 times: on testpc1 the write alone took ~35 min (the merge loop Rust check of a PR timed out twice), ~5 min on testpc2. Any QML edit reruns the build script, so every QML-touching harness build pays it. Built so far: nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Test-harness builds serve the HarnessMode_*.qml files as plain qrc resources at the same path (compiled when a run makes one), not through qmlcachegen: release builds unchanged, --harness-modes-check still loads every mode
- [ ] #2 A harness build after a QML edit, before and after, on one box: its time and the archive size and object count
- [ ] #3 The archiving cost reported upstream to cc-rs (GNU ar rewrites the whole archive per batch), with a reproducer and timings; a PR if the fix is clear
<!-- AC:END -->
