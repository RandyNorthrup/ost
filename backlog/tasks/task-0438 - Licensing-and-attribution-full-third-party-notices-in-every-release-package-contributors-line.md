---
id: TASK-0438
title: >-
  Licensing and attribution: full third-party notices in every release package,
  contributors line
status: In Progress
assignee:
  - '@claude-licensing'
created_date: '2026-12-02T04:58:00Z'
updated_date: '2026-12-02T05:22:00Z'
labels:
  - packaging
  - legal
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make OST's licensing and attribution compliant in the repo and in every release artifact (Randy asked for this directly).

Built so far: LICENSE keeps upstream eisbaw/ost's "Copyright (c) 2026" and adds Randy's line; README has an Authors section crediting Mark Ruvald Pedersen's eisbaw/ost and a trademark disclaimer; desktop/THIRD-PARTY-NOTICES.md (just notices) lists Qt and the Rust crates by licence name only and is shown in Settings > About > Third party notice; the RPM, Flatpak, AUR ost and .deb (debian/rules) install it; the tarball ships LICENSE only; the AppImage ships no licence files of its own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 README's Authors section ends with a contributors line linking to the GitHub contributors graph
- [ ] #2 Full notices with licence texts (and Apache NOTICE files) are generated for every crate compiled into ost-desktop and teams-cli, and the in-app Third party notice still opens
- [ ] #3 Every release artifact (the three .debs, both RPMs, AppImage, Flatpak, tarball, AUR ost and ost-bin, teams-cli packages) contains LICENSE and the third-party notices, checked in the real built packages
- [ ] #4 Where Qt or other LGPL libraries are bundled, the LGPL-3 and GPL-3 texts ship with them, with where the source is and how to replace the library; Qt is dynamically linked
- [ ] #5 Every font, icon, sound and image asset's licence is recorded in the notices; unclear or incompatible ones are listed in the notes
- [ ] #6 CI fails when the generated notices are out of date with Cargo.lock
- [ ] #7 The not-affiliated-with-Microsoft disclaimer appears in the README, the metainfo and the in-app About
- [ ] #8 debian/copyright, the RPM spec, metainfo and AUR files credit the eisbaw/ost authors where they list copyright
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Audit release.yml artifacts and every packaging script for LICENSE and notices
2. Generate full notices with licence texts via cargo-about (desktop and teams-cli), plus npm licences for fluid-loader, model, assets, Qt/LGPL section and GPL/LGPL texts
3. Install them in every package; AppImage gets bundled-library copyright files, list and common-licenses; tarball and ost-bin take them from the AppImage
4. CI --check for stale notices; release.yml checks every package
5. Asset audit against NOTICE.md; record missing rows; flag non-open-source items
6. Disclaimer in README/metainfo/About; eisbaw credit in debian/copyright
7. Release dry run on the branch, inspect real packages; PR, CI, Codex
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Audit before changes: .deb installed THIRD-PARTY-NOTICES.md (debian/rules) but dh_compress made it .md.gz, so debian/copyright's path was wrong; teams-cli .deb/.rpm had no notices; tarball had LICENSE only; AppImage (and ost-bin) had no OST licence files and no LGPL notice for bundled Qt; Flatpak/RPM/AUR ost had LICENSE + desktop notices (names-only table).
- cargo deny ran on the root package only, so ost-desktop's graph was never licence-checked: ksni (tray) is Unlicense. CI now runs cargo deny --workspace; ksni allowed as a per-crate exception.
- cargo-about 0.9.3 (prebuilt, SHA-256 pinned) with about.toml = deny.toml's accepted list; run --frozen for reproducible output. 16 crates ship no licence file (anymap3, cookie-factory, cxx-qt*, dasp_sample, libm, nom-language, openh264, rquickjs-core, ryu, sync_wrapper, tract-extra, tract-transformers, v4l2-sys-mit): standard text + Cargo.toml authors named. No crate ships a top-level Apache NOTICE file; nested licence files included (openh264-sys2 upstream, opusic-sys opus/COPYING, rquickjs-sys quickjs/LICENSE + wasi-libc NOTICE, regex-syntax Unicode, tracing-core spin).
- Qt is linked dynamically (cxx-qt; NEEDED libQt6*.so.6), checked on the built AppImage by check-package-licenses.sh.
- PR #150.
<!-- SECTION:NOTES:END -->
