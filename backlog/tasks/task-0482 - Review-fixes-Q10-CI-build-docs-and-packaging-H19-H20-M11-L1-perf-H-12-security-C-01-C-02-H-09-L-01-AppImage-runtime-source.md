---
id: TASK-0482
title: >-
  Review fixes Q10: CI, build, docs and packaging (H19, H20, M11, L1, perf H-12,
  security C-01/C-02/H-09/L-01, AppImage runtime source)
status: Done
assignee:
  - '@claude-q10'
created_date: '2026-12-03T11:24:00Z'
updated_date: '2026-12-03T14:32:00Z'
labels:
  - review
  - ci
  - packaging
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fix the verified review findings in batch Q10: harness timers out of the production Main.qml (H19) and SECURITY.md wording; ost-vfx tests, docs/help CI skip and the build-deb tar exclusion (H20a-c); desktop.md deps, CONTRIBUTING link, shell.nix, AUR host key, RPM/Flatpak smoke tests (M11a-e); dead src/models, tracked __pycache__, AUR qt6-imageformats (L1a/b/f); one build pass per package in CI/debian/flatpak, qsb mtime skip, tray PNGs embedded once (perf H-12); Flatpak KWin grant and capture exclusion (C-01), install-hfp-calls.sh backup and state parsing (C-02), private runtime dir for the KWin script and dumps (H-09), AUR checksum against SHA256SUMS and persist-credentials false (L-01); AppImage type2-runtime source in the bundled-libraries archive (#159).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Harness timers live in a harness-only QML file loaded only in test-harness builds; harness flags still work; SECURITY.md describes it accurately
- [x] #2 CI and the Justfile run the ost-vfx tests; docs/help changes are not skipped; build-deb.sh's tar excludes its work dir
- [x] #3 docs/desktop.md deps match debian/control; CONTRIBUTING link works; shell.nix can build ost-desktop; update-aur.sh pins the AUR host key and checks SHA256SUMS; release.yml smoke-tests the RPM and Flatpak
- [x] #4 Dead src/models and tracked __pycache__ removed and ignored; AUR PKGBUILD depends on qt6-imageformats
- [x] #5 CI, debian/rules and the Flatpak build each package in one cargo pass; qsb skipped when the .qsb is newer; tray PNGs embedded once
- [x] #6 Flatpak has no KWin talk-name and skips the KWin capture exclusion; install-hfp-calls.sh keeps a root-owned backup and parses state without sourcing; KWin script and dumps use a 0700 runtime dir with create_new, dumps gated on dev_env; EventsView branding JPGs leave /tmp
- [x] #7 Every checkout uses persist-credentials false
- [x] #8 The AppImage type2-runtime 20251108 source is in the bundled-libraries source archive and BUNDLED-LIBRARIES.md
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Re-checked every item on origin/main (2026-12-03); all reproduced.

Done:
- H19: 393 harness timers (18.1k lines) moved verbatim to desktop/qml/HarnessTimers.qml (a list property; test-harness builds only; created by Main.qml with Qt.createComponent in its own context so ids/properties resolve as before). A timer moves only when its own running: is gated on a harness flag (directly, a root property set from one, testHarness(), or its own property read from one), plus id-only timers only those start. Production timers stay (Codex caught the call-end reset in the first cut: its running: reads backend.callTest; fixed). Two harness timers Main.qml refers to by id stay (roomsTest, headsetTest). Main.qml 24.5k -> 6.1k lines. SECURITY.md/docs say what remains.
- H20a-c, M11a-e, L1a/b/f, perf H-12 (CI one feature set; qsb skip; tray PNGs out of QRC), C-01, C-02, H-09 (KWin script, dev dumps; builds on TASK-0479's private_fs::runtime_dir), L-01, #159 runtime source, #179 pipewire feature (pipewire v0_3_53 like cpal; CI checks teams-cli feature combos).

Not changed / overlap:
- EventsView branding crops: TASK-0479 already moved them to the cache folder (capturePath); my change dropped on rebase.
- debian/rules and the Flatpak still build teams-cli in its own --features audio pass: unifying it with ost-desktop's features (video, screencast) would change the shipped teams-cli (its calls would offer video; openh264/vfx linked in) and its licence notices. Each package is still built once; only teams-cli's library compiles twice there. CI now builds both once.

Checks:
- testpc2: CI feature set built; tests teams-cli 1470, ost-desktop 130, ost-vfx 44 passed; cargo check of teams-cli with "", audio, video, screencast, video+screencast all compile.
- release.yml dry run on the branch (run 47102593372): all packages, the RPM (Fedora, openSUSE) and Flatpak smoke tests, the bundled-sources job with the runtime source and the licence checks passed.
- nix-shell (nixpkgs 25.11) in a nixos/nix container on linuxlt: cargo build -p ost-desktop and teams-cli --features audio OK.
- linuxlt, test-harness binary, OST_PROFILE=test3 offscreen: --nav-test logs NAV 0-4 and quits; a positional PNG path captures and quits; --calls-history-test logs 88 CALLS lines and writes its shots.
- install-hfp-calls.sh --uninstall with fake sudo; update-aur.sh check_release_sums with good/bad/non-release sources.

- Quit crash seen in harness shot runs (exit 139, SIGSEGV in QJSEngine::create from QtWebEngine didRunJavaScript after Qt.quit) is pre-existing: the same binary with main's QML (OST_QML_DIR) crashed in 2 of 3 runs, and this branch's QML in 0 of 4. It isn't caused by the extraction and isn't fixed here.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review batch Q10 (CI, build, docs, packaging), PR #185.

- H19: 393 harness-only timers moved verbatim from Main.qml (24.6k -> 6.2k lines) to HarnessTimers.qml. The file is compiled and created only in test-harness builds, in Main.qml's own context. SECURITY.md and docs/desktop.md are accurate again.
- CI:
  - one feature set per build-test job, so teams-cli and ost-desktop each compile once;
  - ost-vfx tests run;
  - docs/help edits are no longer skipped;
  - persist-credentials false on every checkout;
  - teams-cli feature combinations are checked (#179; the pipewire v0_3_53 fix itself landed on main first);
  - docs/desktop.md must list every debian/control Build-Depends package.
- Packaging:
  - build-deb.sh tar exclusion;
  - RPM (dnf/zypper) and Flatpak smoke tests in release.yml;
  - pinned AUR host key, and AUR sums checked against the attested SHA256SUMS;
  - qt6-imageformats in the AUR PKGBUILD;
  - AppImage type2-runtime 20251108 source (runtime, libfuse 3.15.0, squashfuse 0.5.2) in the bundled-libraries archive and BUNDLED-LIBRARIES.md, with LGPL-2.1 text and licence checks.
- Security:
  - the Flatpak loses the KWin grant and skips the KWin exclusion;
  - the KWin script and dev dumps go to an owner-only runtime folder, created new; dumps need OST_CALL_DUMPS in dev-hooks builds;
  - install-hfp-calls.sh keeps a root-owned backup and reads its state instead of sourcing it.
- Build: qsb is skipped when already baked; the tray PNGs are out of the QRC.
- Hygiene: dead src/models removed; tracked __pycache__ removed and ignored; shell.nix moved to nixpkgs 25.11 (builds ost-desktop).
- Not changed: debian/rules and the Flatpak keep teams-cli's own --features audio pass. Unifying it would change the shipped teams-cli and its notices.

Checks: build-box tests, feature checks, release.yml dry run 47102593372 (all packages, smoke tests, licence checks), nix build, and harness flags on linuxlt (--nav-test, positional shot, --calls-history-test).
<!-- SECTION:FINAL_SUMMARY:END -->
