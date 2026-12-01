---
id: TASK-0415
title: >-
  Desktop build reruns when QML/JS files are added; wiki Privacy page for the
  0412 hardening
status: Done
assignee:
  - '@t415'
created_date: '2026-12-01T09:59:00Z'
updated_date: '2026-12-01T11:27:00Z'
labels:
  - build
  - docs
dependencies: []
priority: medium
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An incremental build of the desktop crate doesn't pick up a newly added .mjs (or .qml/.js) file under desktop/qml: build.rs emits rerun-if-changed only for the files it found last time, not for the folder, so cargo doesn't rerun it when a file is added, and Main.qml then fails to load (the import isn't in the resources) until build.rs is touched. The same applies to the asset folders build.rs scans.

The wiki's Privacy and data (and Security) pages don't yet describe TASK-0412's hardening (PR #131).

Built so far: build.rs already emits rerun-if-changed for each .mjs it finds (TASK-0402), and cxx-qt-build emits it for every QML file and qrc resource it is given; neither covers a file added to (or removed from) the folders, which is the gap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 build.rs emits rerun-if-changed for the qml directory and the asset directories it scans, and for every file it embeds, so adding, removing or editing a file there reruns it, without needless reruns (a no-op incremental build leaves the build script fresh)
- [x] #2 Proved in a scratch build: a dummy .mjs added under desktop/qml is picked up by an incremental build (in the generated resources and the binary), and gone again after it is removed
- [x] #3 Wiki Privacy and data page (and Security page if one exists) covers TASK-0412: per-account web storage deleted at sign-out; the Bluetooth setup's consent and how to undo it; release builds carry no test hooks; the Flatpak permissions and their reasons (Secret portal instead of Secret Service; Flatpak users from 0.4.0 sign in again, with the secret-tool clear command); log redaction scope and the 0600 log file; all as arriving in the next release after 0.4.0, in the wiki's existing style
- [x] #4 wiki-coverage.md checklist rows for these features ticked where the checklist has them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. build.rs: a watch() helper; rerun-if-changed for desktop/qml and each scanned asset folder (a directory entry makes cargo rerun when a file in it is added, removed or edited) and for every embedded file (QML list, singletons, resources), instead of relying on cxx-qt-build alone.
2. Prove on a build box: warm build, add a dummy .mjs, incremental build (build script reruns; the file is in the generated qrc and the binary), a no-op build (build script fresh), remove it, rebuild (gone). Control run with main's build.rs shows the bug.
3. Wiki: read SECURITY.md / PRIVACY.md / PR #131 / task-0412; update Privacy-and-data (and Security if present) in the existing style; tick wiki-coverage.md rows.
4. PR, CI, Codex, threads; task Done on the branch.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: build.rs emitted rerun-if-changed for each .mjs it found (and cxx-qt-build for each listed QML file and qrc resource), but not for the folders it scans. Once a build script names any path, cargo reruns it only for those paths, so a file added to desktop/qml (or an asset folder) didn't rerun it: the new .mjs wasn't in the generated qrc and Main.qml's import failed until build.rs was touched.
- Fix (desktop/build.rs): watch() helper; rerun-if-changed for qml/ and each scanned asset folder (cargo scans a directory entry recursively, and the folder's own mtime covers removals), plus every embedded file itself (QML list, singletons, qrc resources incl. .mjs) instead of relying on cxx-qt-build. Nothing writes into these folders during a build, so a no-op build keeps the script fresh. Also a cargo warning when a .qml/.js in qml/ isn't in the QML list (such a file is never built in); none today.
- Wiki: commit 0db458a on RandyNorthrup/ost.wiki master: Privacy-and-data (new In the Flatpak and The log subsections, Signing out, Flatpak permissions reasons, Optional system changes consent and undo by hand, new Release builds have no test hooks section), plus one paragraph each in Configuration (research variables) and Bluetooth-headsets (Undo it). No Security page exists in the wiki. All new behaviour is labelled "the next release after 0.4.0".
- wiki-coverage.md: no tick column; rows 676, 677, 678 (Privacy-and-data) and 542 (Bluetooth undo) annotated "Text updated 2026-12-01 (TASK-0415, wiki 0db458a)". There are no rows of their own for the Flatpak permissions, sign-out web storage or release test hooks.

- First proof run (testpc2) showed the build script rerunning on EVERY build, main and the first version alike: a no-op build took 370-405 s. Its rerun list had two causes: (1) bake_shaders rewrote OUT_DIR/shaders/*.qsb and shaders.qrc each run, and those are watched (CxxQtBuilder::qrc and rcc --list of its files), so they were always newer than the last run; (2) cxx-qt-build's default crate_include_root watches the whole desktop/ folder and every subfolder (for header export; desktop/ has no headers), so any edit under desktop/ (tests, packaging, ...) reran it. Because of (1), main does pick up an added .mjs today (it reruns anyway): the missing-folder watch only bites once the needless reruns are gone.
- Fix extended: write_if_changed() for the baked .qsb (baked to .new, then compared), shaders.qrc and help_files.rs; .crate_include_root(None), with the paths build.rs uses watched one by one (qml/, asset folders, embedded files, shaders, help, cpp, bridges via cxx-qt-build).
- Proof run 2 (testpc2, cargo build -p ost-desktop --features test-harness -v, "build script ran" counted from cargo -v, probe looked up in OUT_DIR's .qrc files and grep -a in the binary):
  - main-noop: 370 s, script ran (control: needless rerun on main)
  - fix-noop: 1 s, script fresh
  - fix-add-mjs (qml/zz_probe_t415.mjs): 360 s, script ran, in qrc and binary
  - fix-noop2: 1 s, fresh
  - fix-edit-mjs: 371 s, ran, binary has the new content only
  - fix-rm-mjs-add-svg (assets/icons): 367 s, ran, .mjs gone, svg in qrc and binary
  - fix-rm-svg: 360 s, ran, gone
  - fix-unrelated-file (desktop/tests/zz_probe_t415.txt): 3 s, fresh (main reran here because of the crate-folder watch)
  - fix-noop3: 0 s, fresh. Probe files removed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The desktop crate's build script now reruns exactly when a file it uses is added, removed or edited, and no longer reruns on every build.

Cause:
- build.rs didn't watch the folders it scans (desktop/qml, the asset folders). A file added there was picked up only by accident, because every build reran the script anyway.
- The script rewrote the baked shaders (OUT_DIR/shaders/*.qsb, shaders.qrc) on every run, and those files are watched. A build that changed nothing still took about 6 minutes (370 s measured on main).
- cxx-qt-build's default crate_include_root also watched all of desktop/ for C++ headers the crate doesn't have. Editing a test or a package file reran the script too.

Changes (desktop/build.rs):
- watch(): rerun-if-changed for qml/ and each scanned asset folder, and for every embedded file (QML list, singletons, qrc resources including .mjs).
- write_if_changed() for the baked shaders, shaders.qrc and help_files.rs.
- .crate_include_root(None).
- A cargo warning for a .qml/.js file in qml/ that isn't in the QML list (such a file is never built in).

Proof (testpc2, incremental cargo build -p ost-desktop --features test-harness):
- no-op: 370 s with a script rerun on main, 1 s with the script fresh after the fix
- a dummy qml/zz_probe_t415.mjs added: rerun, in the qrc and the binary
- edited: rerun, new content
- removed: rerun, gone
- an svg added to and removed from assets/icons: the same
- a file added under desktop/tests: script fresh

Wiki (RandyNorthrup/ost.wiki 0db458a):
- Privacy and data covers TASK-0412: sign-out web storage, the Bluetooth setup's consent and undo, no test hooks in release builds, the Flatpak permissions with reasons (Secret portal; sign in again after 0.4.0, with secret-tool clear), log redaction and the 0600 log file. All of it is described as arriving in "the next release after 0.4.0".
- One paragraph each in Configuration and Bluetooth headsets.
- The wiki has no Security page.
- wiki-coverage.md rows 542 and 676-678 are annotated.

Risk: build.rs now lists what it uses itself. A new kind of input (another folder or generated file) needs its own watch() call.
<!-- SECTION:FINAL_SUMMARY:END -->
