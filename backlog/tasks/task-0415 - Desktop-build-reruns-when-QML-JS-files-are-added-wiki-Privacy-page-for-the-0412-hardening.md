---
id: TASK-0415
title: >-
  Desktop build reruns when QML/JS files are added; wiki Privacy page for the
  0412 hardening
status: In Progress
assignee:
  - '@t415'
created_date: '2026-12-01T09:59:00Z'
updated_date: '2026-12-01T10:04:00Z'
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
- [ ] #1 build.rs emits rerun-if-changed for the qml directory and the asset directories it scans, and for every file it embeds, so adding, removing or editing a file there reruns it, without needless reruns (a no-op incremental build leaves the build script fresh)
- [ ] #2 Proved in a scratch build: a dummy .mjs added under desktop/qml is picked up by an incremental build (in the generated resources and the binary), and gone again after it is removed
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
<!-- SECTION:NOTES:END -->
