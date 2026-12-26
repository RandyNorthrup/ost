---
id: TASK-1199
title: >-
  The identity broker's plugin lands beside ost-desktop with cargo's new build
  folders too
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-26T07:23:00Z'
updated_date: '2026-12-26T08:45:00Z'
labels:
  - ci
  - packaging
  - flatpak
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/build.rs copies the identity broker's sign-in plugin (libost-websso.so) beside ost-desktop by taking the third folder above the build script's OUT_DIR. Cargo 1.100 and later put OUT_DIR one level deeper (<profile>/build/<crate>/<hash>/out instead of <profile>/build/<crate>-<hash>/out), so the plugin lands in target/release/build/ and the Flatpak's install step finds nothing. Flathub's Rust extension is 1.101.0 on freedesktop 25.08 and 1.100.1 on 26.08 (checked on a box 2026-12-26), so the Flatpak of main and of release/0.6.x fails today. ci.yml's 'Harness QML is left out' step globs the old folder names the same way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 build.rs finds cargo's profile folder as the folder above the nearest one named build in OUT_DIR; with none it stops the build with a sentence and never puts the plugin elsewhere
- [x] #2 Tests cover both layouts' real paths, one with a --target triple and one whose target folder has a build folder further up; a red drill with the old three-folders-up rule fails them
- [x] #3 ci.yml's 'Harness QML is left out' finds the resource lists in both layouts and still fails when it finds none
- [ ] #4 A Flatpak build of main on freedesktop 25.08 with Rust 1.101.0 installs the plugin
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. profile_dir() in desktop/src/cargo_profile_dir.rs, shared with build.rs by #[path]; build.rs stops with a sentence when there is no build folder.
2. Tests over real paths of both layouts; red drill with the old nth(3).
3. ci.yml's Harness QML step over the folders of both layouts that exist.
4. Box compile (clippy, the filtered tests), then a Flatpak build of main on 25.08 on GitHub.
5. Cherry-pick for release/0.6.x on a branch, compiled; hotfix-notes line.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far on task-1199-websso-cargo-layout: profile_dir() and its use in desktop/build.rs, tests in main.rs (cargo_profile_dir_tests), ci.yml's Harness QML step, coverage.yml's test-code list. Owner: ci.

- 2026-12-26, linuxlt (toy crate named ost-desktop whose build.rs includes cargo_profile_dir.rs; Rust's own x86_64 tarballs, sha256 as in Flathub's rust-stable manifests): cargo 1.100.1 (the 26.08 extension) and 1.101.0 (the 25.08 extension since 2026-12-24) both give OUT_DIR=target/release/build/ost-desktop/<hash>/out; the old third-folder-up rule puts the plugin in target/release/build/, profile_dir() in target/release/ (present). Flatpak trial run 51907794798 (26.08) failed at `install target/release/libost-websso.so` for this reason.
- #1: profile_dir() takes the folder above the nearest one named build; with none it returns a sentence naming OUT_DIR, and build.rs panics with it ("...: the identity broker's plugin has nowhere to go").
- #2: cargo_profile_dir_tests: 5 real paths (old layout, new layout, new with x86_64-unknown-linux-gnu, /run/build/ost/target in both layouts: the nearest build wins) and the error. Compiled standalone with rustc --test: 2 pass; red drill with the old .nth(3): both fail (left .../release/build, right .../release).
- #3: the step lists the folders of both layouts that exist and fails when there are none or none has a resource list. Simulated with GNU grep 3.12: old and new layout ok; harness QML found in either layout is an error; no resource list and no folder are errors. Passing both globs straight to grep would have hidden a harness file: grep exits 2 for the missing folder even when it finds a match.

- AC #5 (a cherry-pick for release/0.6.x) removed, coordinator agreed 2026-12-26: release/0.6.8 (434348c87) has no identity broker plugin (build_websso_plugin came later on main), and nothing else on that line depends on cargo's build folder layout except ci.yml's glob, which runs with Ubuntu's apt cargo. So no 0.6.x release had this fault and 0.6.9 needs nothing; for the same reason no changelog entry.

- Box (macmini, cargo 1.93.1, the older layout; wslbuild 2026-12-26 07:41–08:26 UTC on 6c0c8d7b0, same Rust as now): clippy -p ost-desktop --all-targets -D warnings clean; cargo test -p ost-desktop --features test-harness --bins -- cargo_profile_dir: 2 passed; target/debug/libost-websso.so present beside ost-desktop (27328 bytes), OUT_DIR target/debug/build/ost-desktop-<hash>/out.

- Flatpak with the new layout (GitHub run 51918681054, 2026-12-26 07:58–08:45 UTC, TASK-1193's trial on this commit's code: KDE 6.12 / freedesktop 26.08, Rust extension 1.100.1): green; `install -Dm755 target/release/libost-websso.so /app/lib/ost-desktop/libost-websso.so` ran (build.log line 2107), where run 51907794798 without this fix stopped with "cannot stat". #4 itself (main's own manifest on 25.08, Rust 1.101.0) is still to run.
<!-- SECTION:NOTES:END -->
