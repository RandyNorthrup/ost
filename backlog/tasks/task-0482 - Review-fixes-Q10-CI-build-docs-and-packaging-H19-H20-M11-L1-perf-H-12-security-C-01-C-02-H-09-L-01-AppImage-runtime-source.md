---
id: TASK-0482
title: >-
  Review fixes Q10: CI, build, docs and packaging (H19, H20, M11, L1, perf H-12,
  security C-01/C-02/H-09/L-01, AppImage runtime source)
status: In Progress
assignee:
  - '@claude-q10'
created_date: '2026-12-03T11:24:00Z'
updated_date: '2026-12-03T11:24:00Z'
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
- [ ] #1 Harness timers live in a harness-only QML file loaded only in test-harness builds; harness flags still work; SECURITY.md describes it accurately
- [ ] #2 CI and the Justfile run the ost-vfx tests; docs/help changes are not skipped; build-deb.sh's tar excludes its work dir
- [ ] #3 docs/desktop.md deps match debian/control; CONTRIBUTING link works; shell.nix can build ost-desktop; update-aur.sh pins the AUR host key and checks SHA256SUMS; release.yml smoke-tests the RPM and Flatpak
- [ ] #4 Dead src/models and tracked __pycache__ removed and ignored; AUR PKGBUILD depends on qt6-imageformats
- [ ] #5 CI, debian/rules and the Flatpak build each package in one cargo pass; qsb skipped when the .qsb is newer; tray PNGs embedded once
- [ ] #6 Flatpak has no KWin talk-name and skips the KWin capture exclusion; install-hfp-calls.sh keeps a root-owned backup and parses state without sourcing; KWin script and dumps use a 0700 runtime dir with create_new, dumps gated on dev_env; EventsView branding JPGs leave /tmp
- [ ] #7 Every checkout uses persist-credentials false
- [ ] #8 The AppImage type2-runtime 20251108 source is in the bundled-libraries source archive and BUNDLED-LIBRARIES.md
<!-- AC:END -->
