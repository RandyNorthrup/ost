---
id: TASK-0438
title: >-
  Licensing and attribution: full third-party notices in every release package,
  contributors line
status: Done
assignee:
  - '@claude-licensing'
created_date: '2026-12-02T04:58:00Z'
updated_date: '2026-12-02T06:48:00Z'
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
- [x] #1 README's Authors section ends with a contributors line linking to the GitHub contributors graph
- [x] #2 Full notices with licence texts (and Apache NOTICE files) are generated for every crate compiled into ost-desktop and teams-cli, and the in-app Third party notice still opens
- [x] #3 Every release artifact (the three .debs, both RPMs, AppImage, Flatpak, tarball, AUR ost and ost-bin, teams-cli packages) contains LICENSE and the third-party notices, checked in the real built packages
- [x] #4 Where Qt or other LGPL libraries are bundled, the LGPL-3 and GPL-3 texts ship with them, with where the source is and how to replace the library; Qt is dynamically linked
- [x] #5 Every font, icon, sound and image asset's licence is recorded in the notices; unclear or incompatible ones are listed in the notes
- [x] #6 CI fails when the generated notices are out of date with Cargo.lock
- [x] #7 The not-affiliated-with-Microsoft disclaimer appears in the README, the metainfo and the in-app About
- [x] #8 debian/copyright, the RPM spec, metainfo and AUR files credit the eisbaw/ost authors where they list copyright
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

- Release dry run 46817997257 on 0743f5fc (all jobs green): release.yml's new check-package-licenses.sh passed on all 12 packages; artifacts also downloaded and inspected locally.
  - .deb (Ubuntu 26.04, 26.10, Debian forky): ost-desktop: usr/share/doc/ost-desktop/{copyright, LICENSE, THIRD-PARTY-NOTICES.md (uncompressed), README.md}; teams-cli: usr/share/doc/teams-cli/{copyright, LICENSE, THIRD-PARTY-NOTICES.md}.
  - RPM (Fedora 45, Tumbleweed): usr/share/licenses/ost-desktop/{LICENSE, THIRD-PARTY-NOTICES.md}; usr/share/licenses/teams-cli/{LICENSE, THIRD-PARTY-NOTICES-teams-cli.md}.
  - AppImage: usr/share/doc/ost/{LICENSE, THIRD-PARTY-NOTICES.md, THIRD-PARTY-NOTICES-teams-cli.md, BUNDLED-LIBRARIES.md}; 247 bundled Ubuntu packages, each with usr/share/doc/<pkg>/copyright; usr/share/common-licenses/{Apache-2.0, Artistic, CC0-1.0, GFDL-1.2/1.3, GPL, GPL-1/2/3, LGPL, LGPL-2/2.1/3, MPL-1.1, MPL-2.0}. Only unmatched file: usr/libexec/qt.conf (written by linuxdeploy). ost-desktop NEEDs libQt6*.so.6 (dynamic).
  - Tarball: LICENSE, THIRD-PARTY-NOTICES.md, THIRD-PARTY-NOTICES-teams-cli.md, BUNDLED-LIBRARIES.md beside the AppImage.
  - Flatpak (installed from the bundle in CI): share/licenses/io.github.RandyNorthrup.ost/{LICENSE, THIRD-PARTY-NOTICES.md, THIRD-PARTY-NOTICES-teams-cli.md, LGPL-3.0.txt, GPL-3.0.txt}; the BaseApp adds share/licenses/io.qt.qtwebengine.BaseApp/{qt6-qtwebengine/LICENSE.Chromium, libevent, re2, snappy}.
  - AUR ost-bin: package() run on the dry-run AppImage installs /usr/share/licenses/ost-bin/{LICENSE, both notices, BUNDLED-LIBRARIES.md, bundled -> 253 doc dirs, common-licenses}. AUR ost: package() with stub binaries installs /usr/share/licenses/ost/{LICENSE, both notices}. (The AUR job only runs on a real release.)
  - Container images: release.yml builds none.
- The in-app notice: the AppImage's ost-desktop has the new notices compiled in (include_str unchanged; it writes ~/.cache/ost/THIRD-PARTY-NOTICES.md and opens it).
- Flagged, not changed: (1) about 100 icons, illustrations, dialog pictures, sounds, the stickers catalogue and Teams-captured data are copied from Microsoft's Teams client/CDN with no open-source licence (NOTICE.md says so per row; ten illustrations had no recorded source and are marked as presumably Teams'); the generic icons/*.svg row covers ~970 icons whose Fluent origin isn't verified one by one. (2) Ubuntu's FFmpeg in the AppImage/tarball/ost-bin is a GPL build (--enable-gpl, libx264, libx265 bundled): that combination is GPL-2.0-or-later; notices now say so, plus a 3-year written source offer Randy has to honour. (3) OpenH264 is compiled from source, so Cisco's patent licence doesn't cover it. (4) Flatpak: Chromium's third-party notices beyond LICENSE.Chromium come only via the Qt WebEngine licensing URL in the notices. (5) RPM spec, metainfo and AUR files carry no copyright lines (only debian/copyright does; it now names Mark Ruvald Pedersen and the eisbaw/ost authors).

- AC #2 "still opens": checked by code and binary, not live: third_party_notices_url() is unchanged (include_str of desktop/THIRD-PARTY-NOTICES.md, written to ~/.cache/ost and opened), CI built and tested it, and the dry-run AppImage's ost-desktop has the new 0.55 MB notices compiled in.
- Wording follows what the built binaries NEED (readelf): ost-desktop links Qt, FFmpeg, webrtc-audio-processing, PipeWire, ALSA, OpenSSL; libopus and OpenH264 are compiled in from source.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's licensing and attribution are now complete in the repo and in every release package (PR #150).

Changes:
- desktop/third_party_notices.py (just notices) uses cargo-about 0.9.3 (about.toml = deny.toml's licences) to write full notices: every crate compiled into ost-desktop (desktop/THIRD-PARTY-NOTICES.md, still the in-app Third party notice) and teams-cli (new THIRD-PARTY-NOTICES-teams-cli.md), with each crate's licence file and copyright lines, licence/NOTICE files inside crates, the Loop host's npm licences (fluid-loader/THIRD-PARTY-LICENSES.md), the compiled-in model, the assets with Fluent MIT and OFL texts, a Qt/bundled-libraries section (dynamic linking, sources, 3-year written offer, how to replace a library, GPL FFmpeg note) and the LGPL-3.0/GPL-3.0 texts.
- CI: the Dependency audit job fails when the notices are stale; cargo deny now checks every workspace member (ksni's Unlicense allowed per crate).
- Packages: .debs (LICENSE + notices for both packages, uncompressed), RPMs (%license both), Flatpak (both + LGPL/GPL), AUR ost (both), AppImage (LICENSE, notices, BUNDLED-LIBRARIES.md, 247 bundled packages' copyright files, common-licenses), tarball and ost-bin take them from the AppImage; release.yml checks every package before publishing.
- NOTICE.md rows for every unrecorded asset; README contributors line; disclaimer in About, metainfo, RPM; debian/copyright names Mark Ruvald Pedersen and the eisbaw/ost authors.

Verified: release dry run 46817997257 green with the licence check on all 12 packages and the Flatpak bundle; artifacts downloaded and listed; AUR package() functions run locally; CI green.

Flagged for Randy: Microsoft-copied assets without an open-source licence; GPL FFmpeg (x264/x265) bundled in the AppImage family and the written offer it implies; OpenH264 patents; Chromium notices in the Flatpak rely on the BaseApp's LICENSE.Chromium and Qt's licensing page.
<!-- SECTION:FINAL_SUMMARY:END -->
