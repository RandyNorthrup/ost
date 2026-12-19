---
id: TASK-0891
title: >-
  Harness builds: the QML archive (~600 MB, ~1,085 objects) costs minutes on
  every QML change
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-19T00:25:00Z'
updated_date: '2026-12-19T04:26:00Z'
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
- [x] #1 Test-harness builds serve the HarnessMode_*.qml files as plain qrc resources at the same path (compiled when a run makes one), not through qmlcachegen: release builds unchanged, --harness-modes-check still loads every mode
- [x] #2 A harness build after a QML edit, before and after, on one box: its time and the archive size and object count
- [x] #3 The archiving cost reported upstream to cc-rs (GNU ar rewrites the whole archive per batch), with a reproducer and timings; a PR if the fix is clear
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Archive timing (2026-12-19, each box re-archiving the objects of its own last ost-desktop build): testpc1 806 objects, 849 MB -> 1.1 GB archive: cc-rs's 4,000-byte batches 25 ar calls 1,204 s, one ar call 136 s, a thin archive 17 s; testpc2 961 objects: 109 s, 7 s, 4 s. testpc1's disk is the slow one (the merge loop's Rust check now leaves testpc1 out for PRs that change QML or desktop/build.rs: rustcheck_pr_check.sh).
- desktop/build.rs: in test-harness builds the HarnessMode_*.qml files are plain qrc resources at the same path (qrc:/qt/qml/com/ost/desktop/qml/), compiled when a run makes one; HarnessModes.qml stays a QML file of the module; release builds unchanged. CI (#765, run 50434682030): Build and test's --harness-modes-check 'HARNESS-MODES ok 431/431', the release build's harness check passes.
- Measurement (MacBook VM, 2026-12-19 03:19-04:25 UTC, one target folder; main f850c7654, then this change b0b49a2c3; harness build of ost-desktop): main cold 2,221 s; main after a QML edit 719 s, archive 2.5 GB with 965 members; this change (switching to it) 547 s; this change after the same QML edit 440 s, archive 2.1 GB with 532 members. A QML edit's harness build: 719 s -> 440 s (-39%), 433 fewer objects; --harness-modes-check with this build: HARNESS-MODES ok 430/430.
- Upstream: rust-lang/cc-rs#2187 (GNU ar rewrites the archive per 4,000-byte batch: roughly quadratic; reproducer and timings) and PR rust-lang/cc-rs#2188 (64 KiB batches outside Windows; Windows and MSVC librarians keep 4,000 bytes). The rest of the archive (2.1 GB, the module's other QML and the bridges) is upstream's batching.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Test-harness builds serve the ~430 harness mode files as plain qrc resources instead of compiling each through qmlcachegen into the build script's archive: a QML edit's harness build went from 719 s to 440 s on the MacBook VM (archive 965 -> 532 objects), every mode still loads (CI 431/431), release builds unchanged. The archiving cost itself (GNU ar rewriting the archive per 4,000-byte cc-rs batch: 1,204 s on testpc1) is reported upstream (cc-rs#2187) with a fix (cc-rs#2188).
<!-- SECTION:FINAL_SUMMARY:END -->
