---
id: TASK-0767
title: >-
  Compile OST's qml/*.mjs modules ahead of time (every packaged start recompiles
  them)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T10:39:00Z'
updated_date: '2026-12-13T16:09:00Z'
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
- [x] #1 Every qml/*.mjs module is compiled by qmlcachegen into the binary and loaded from there (no 'No pre-compiled unit found' for any .mjs in a qt.qml.diskcache log of a start)
- [x] #2 A test or build check fails if an .mjs module is shipped without its compiled unit
- [ ] #3 Cold and warm start-up of the AppImage's library stack (qml_ready, first frame, chat list), measured on linuxlt against main, alternating, is at or below main's
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- qt-build-utils 0.10 runs qmlcachegen over every file in the QML module and registers the units in its loader; qmldir lists only files whose names start uppercase, so the lowercase .mjs modules join the module without becoming types. build.rs now adds qml/*.mjs to the module (same qrc paths as before) and fails if a module's qmlcachegen unit (<OUT_DIR>/qmlcachegen/com/ost/desktop/<name>.mjs.cpp) is missing; it also refuses an .mjs whose name starts uppercase.
- Checked on testpc (release test-harness builds against Ubuntu's Qt 6.10, headless, qt.qml.diskcache logging): main (9845822a5) tried the disk cache for 29 .mjs modules at start (each compiled from source); this branch: 0, with 31 .mjs units compiled in. One headless start each: qml_ready 965 ms (main) vs 728 ms (this branch); the linuxlt A/B (cold and warm, AppImage stack, alternating) is still to run.
<!-- SECTION:NOTES:END -->
