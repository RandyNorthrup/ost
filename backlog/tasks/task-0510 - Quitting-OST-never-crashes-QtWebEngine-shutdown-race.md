---
id: TASK-0510
title: Quitting OST never crashes (QtWebEngine shutdown race)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T15:28:00Z'
updated_date: '2026-12-03T16:47:00Z'
labels:
  - bug
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST sometimes crashes as it quits: 2 of 3 screenshot-and-quit harness runs on main crashed, and the search harness segfaulted when it quit early (#187's notes). Find the QtWebEngine shutdown race and quit in an orderly way (close the web views, delete the web profiles, stop the Rust runtime, then quit the application). Built so far: 5d580813 (_exit after teardown, against Qt Multimedia's PipeWire teardown) and 7dee60b5 (sign-out restarts by exec without tearing down QML).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The crash is reproduced on linuxlt with symbolized backtraces and its root cause is recorded
- [ ] #2 The screenshot-and-quit harness flow quits without a crash 20 times in a row
- [ ] #3 A normal quit (tray Quit, closing the window when not kept running) quits without a crash 20 times in a row
- [ ] #4 Sign-out restart and an early quit during start-up do not crash
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce on linuxlt (screenshot-and-quit, tray Quit, window close) with crash backtraces (LD_PRELOAD SIGSEGV backtrace shim, gdb attached as root with a stack scan: Chromium has no unwind info).
2. Root cause from the stacks; check kernel segfault lines of earlier crashes.
3. Orderly quit in C++/Rust main (no Main.qml change: PR #185 is rebasing it): close the web profiles (and their pages) while QML is alive, then the engine, then any view left, then the app.
4. 20 quits of each kind before/after; a deterministic probe (runJavaScript replies queued at quit) through OST_QML_DIR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Reproduced on linuxlt with main's harness build: crashes in screenshot-and-quit (2 of ~23 runs) and tray Quit (2 of 6 when quitting ~65 s in). Every crash, including the earlier ones in the kernel log (06:07, 06:25, 06:29, 07:43), is the same: segfault at 0x10 in libQt6Qml QJSEngine::create+31 (a null QJSEngine).
- Stack (SIGSEGV shim + gdb stack scan): ost_desktop::main → drop(engine) → QQmlApplicationEngine::~ → cleanUp → ~QQuickWindow (Main) → QObject::~ → deleteChildren → ~QQuickWebEngineProfilePrototype (Main.qml's webAppsProfile) → ~QQuickWebEngineProfile → ~ProfileAdapter → WebEngineContext::flushMessages → WebContentsAdapter::didRunJavaScript → the WebEngineView runJavaScript callback → qmlEngine(view)->toScriptValue(result) with qmlEngine() null.
- Cause: deleting the main window ends the QML context of everything in it before deleting its children; the shared web profile is deleted before the views, and ~ProfileAdapter delivers Chromium's queued runJavaScript replies to views whose context has ended. OST's views poll with runJavaScript (the video filter host every 250 ms for 30 s after start, Loop, Copilot, web apps), so a reply is often queued at quit. Not the Tokio runtime or qt.queue: no Rust frame or worker thread is involved.
<!-- SECTION:NOTES:END -->
