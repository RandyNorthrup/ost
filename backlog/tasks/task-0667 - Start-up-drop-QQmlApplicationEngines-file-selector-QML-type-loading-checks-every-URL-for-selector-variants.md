---
id: TASK-0667
title: >-
  Start-up: drop QQmlApplicationEngine's file selector (QML type loading checks
  every URL for +selector variants)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-10T15:18:00Z'
updated_date: '2026-12-10T18:40:00Z'
labels:
  - performance
dependencies: []
references:
  - desktop/src/native.cpp
  - desktop/src/main.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
QQmlApplicationEngine installs a QQmlFileSelector. Its URL interceptor runs every URL the QML type loader resolves through QFileSelector, which probes the resources for "+<selector>/" variants (QResource::isValid). OST has no +selector folders, so the probing buys nothing.

The TASK-0654 profile on linuxlt (perf, DWARF call graphs of the QQmlThread type loader) put it at 5% of all start-up samples under Qt 6.12. Setting QT_NO_BUILTIN_SELECTORS=1 moved qml_ready from 1276 to 1178 ms and the chat list from 1734 to 1600 ms (medians of 7 alternating cold launches). Qt 6.10 pays a smaller share of the same cost.

Removing the interceptor in C++ right after the engine is created gives the gain to every package format (.deb, .rpm, Flatpak and AppImage) on any Qt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OST deletes QQmlApplicationEngine's QQmlFileSelector after creating the engine and before anything loads; the engine's URL interceptors drop by one and a warning is logged if Qt ever stops making one
- [ ] #2 The development QML-folder interceptor (OST_QML_DIR) and the net guard still work
- [ ] #3 On linuxlt (quiet window, alternating cold launches, the distro Qt 6.10), qml_ready, first frame and chat list are at or below main's, and they are measured on Qt 6.12 as well
- [ ] #4 Every surface still loads: the test-harness smoke suites pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Delete QQmlApplicationEngine's QQmlFileSelector (its destructor removes its URL interceptor) right after the engine is made; warn if none.
2. Release builds of main and this branch against Ubuntu's Qt 6.10 and against Qt 6.12 (wslbuild, testpc).
3. linuxlt 17:35-18:20: alternating cold launches, qml_ready / first_frame / chatlist; profile the loader thread.
4. Smoke suites; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- v1 deleted nothing: QQmlApplicationEngine makes its QQmlFileSelector on its first load (ensureInitialized in startLoad, 6.10.2 to 6.12.1); the 17:55 linuxlt A/B logged the warning and measured main = fix.
- v2 loads one QtObject (deleted) to have the selector made, then deletes it. Reproducer (build/qml-loadtime, Qt's official binaries, 25 alternating launches): interceptors removed 1 on 6.10.2 and 6.12.1; load 141.9 -> 136.3 ms (6.10.2), 179.7 -> 140.9 ms (6.12.1). 6.12.1 hands the interceptors 2118 QML URLs for 301 files (6.10.2: 307).
<!-- SECTION:NOTES:END -->
