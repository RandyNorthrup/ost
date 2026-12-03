---
id: TASK-0510
title: Quitting OST never crashes (QtWebEngine shutdown race)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T15:28:00Z'
updated_date: '2026-12-03T17:50:00Z'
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
- [x] #1 The crash is reproduced on linuxlt with symbolized backtraces and its root cause is recorded
- [x] #2 The screenshot-and-quit harness flow quits without a crash 20 times in a row
- [x] #3 A normal quit (tray Quit, closing the window when not kept running) quits without a crash 20 times in a row
- [x] #4 Sign-out restart and an early quit during start-up do not crash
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

- Fix (desktop/src/webengine.cpp ost_quit_web_begin/finish, called from main.rs around drop(engine)): after the event loop ends, with the engine alive, run pending deleteLater()s, note every web view (root objects, all windows incl. script-made pop-outs) and delete every WebEngineProfilePrototype (Qt WebEngine releases the profile's views, then flushes: replies land in live QML); then the engine goes (no custom profile left to flush); then views that outlived it are deleted; then the app. Logged: `quit: web views and profiles closed views=2 profiles=1 left=0`.
- Deterministic probe (OST_QML_DIR copy of main's QML, not committed): two hidden views (shared and default profile) asked for 50 runJavaScript results each in Qt.application.aboutToQuit, then 300 ms busy, so replies are queued at teardown. Main: 6 of 6 screenshot-and-quit runs segfaulted (same stack). Fix: 0 of 20.
- Natural runs, main (no gdb): screenshot-and-quit 2 segfaults in 68; tray Quit 4 in 60 (3 of 10 when the quit came ~65 s in). With gdb attached before the quit: 4 in 14.
- Natural runs, fix: screenshot-and-quit 0/20, tray Quit 0/20, closing the window (KWin script, not kept running) 0/20, early close (9-19 s after launch) 0 segfaults in 10. In 2 of those 10 the close came before the window could take it: one before the window existed; one at the pre-sign-in "Chat | OST" window, which hid without quitting. OST kept running to the 240 s timeout; the event loop was still running, so this isn't teardown.
- Restart (Refresh license and restart, the same restart_requested → exec path as Sign out's restart): 2 restarts in 4 min, then tray Quit, exit 0. Sign-out itself not run (it would sign the shared test3 profile out).
- Harness scripts live on linuxlt in ~/ost-build-quitcrash (qc*.sh, trayquit.py, kwin_close.py, segv_bt.c); removed at the end.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST no longer segfaults when it quits (screenshot-and-quit harness runs, tray Quit, closing the window).

Cause: destroying the QML engine deletes the main window, which ends the QML context of everything in it before deleting its children. Main.qml's shared web profile (WebEngineProfilePrototype) went before the views, and ~ProfileAdapter flushes Chromium's queued messages. A queued runJavaScript reply then reached a view whose context had ended, so qmlEngine(view) was null: a segfault at 0x10 in QJSEngine::create (libQt6Qml). Every crash seen on linuxlt had this signature.

Changes:
- desktop/src/webengine.cpp: ost_quit_web_begin runs pending deleteLater()s, notes the web views and deletes the web profiles while the engine is alive, so their pages close and the flushed replies land in live QML. ost_quit_web_finish deletes any view that outlived the engine, before the application goes.
- desktop/src/main.rs: calls them around drop(engine) and logs the counts. No QML change.

Before/after (linuxlt, OST Test 3):
- deterministic probe (replies queued at aboutToQuit): main 6/6 crashed, fix 0/20
- screenshot-and-quit: main 2 crashes in 68, fix 0/20
- tray Quit: main 4 in 60, fix 0/20
- window close: fix 0/20
- early close: fix 0 in 10
- restart path (Refresh license and restart): no crash

Not run: Sign out itself (it would sign the shared test3 profile out); its restart takes the same exec path.
<!-- SECTION:FINAL_SUMMARY:END -->
