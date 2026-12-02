---
id: TASK-0438
title: >-
  Licensing and attribution: full third-party notices in every release package,
  contributors line
status: In Progress
assignee:
  - '@claude-licensing'
created_date: '2026-12-02T04:58:00Z'
updated_date: '2026-12-02T04:58:00Z'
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
