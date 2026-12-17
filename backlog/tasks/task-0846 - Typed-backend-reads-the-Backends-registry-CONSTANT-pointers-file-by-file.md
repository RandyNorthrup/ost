---
id: TASK-0846
title: 'Typed backend reads: the Backends registry (CONSTANT pointers), file by file'
status: To Do
assignee: []
created_date: '2026-12-17T00:27:00Z'
labels:
  - qml
  - lint
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0842 measured four ways to read the Rust backends typed. The CONSTANT-pointer registry came out level against main: view creation of 45 moved files −0.90 % and of 15 untouched views −0.48 %, identical start-up medians, no null reads, +21,248 bytes. This task lands it and moves the files' backend reads onto it in small PRs, so qmllint checks every backend member and qmlcachegen compiles the reads. Main.qml keeps its ids (backend, chatBackend, callBackend, settingsBackend, filesBackend, appHostBackend, calendarBackend), and its own reads stay as they are. The experiment's code is on the local branch backends-constant (f6baee431, 4ce602c4f).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 desktop/src/backends_registry.rs registers a Backends QML singleton whose seven members (core, chat, call, settings, files, appHost, calendar) are CONSTANT pointers, set once by Backends.adopt(…) from a binding on Main.qml's last object; Main.qml keeps its ids
- [ ] #2 Files move in small PRs: each moved read becomes Backends.<member>.x, and the qmllint baseline is lowered for exactly those files
- [ ] #3 qml_remote_image.mjs and the nonce test accept Backends.core calls as they accept backend's, with tests
- [ ] #4 Each PR shows, on a quiet box: no view of its files or of 15 untouched views slower beyond noise; qml_ready and first_frame at parity; a signed-in cold start to the chat list at parity (at least 20 alternating launches each); its binary and .deb sizes
- [ ] #5 Start-up prints no TypeError, null read or new QML warning (#590's check passes)
<!-- AC:END -->
