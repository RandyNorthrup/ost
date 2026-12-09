---
id: TASK-0650
title: >-
  AppImage build fails since packed relocations: linuxdeploy's strip can't read
  .relr.dyn
status: Done
assignee:
  - '@openssf-badge'
created_date: '2026-12-09T03:55:00Z'
updated_date: '2026-12-09T06:14:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since 7bd7f6b8 (TASK-0492) ost-desktop is linked with -z pack-relative-relocs. linuxdeploy strips what it deploys with the strip inside its own AppImage, which doesn't know the .relr.dyn section ('unknown type [0x13] section .relr.dyn'), so build-appimage.sh exits 1: release.yml's ubuntu job (AppImage, tarball) and reproducible.yml fail on main. Found by the release dry run 48218857692 and reproducible.yml on PR #325. Nothing caught it on the PR because reproducible.yml only ran on packaging-script changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 build-appimage.sh builds the AppImage from binaries linked with packed relocations
- [x] #2 Every ELF file in the AppImage is stripped (no .symtab or .debug_* sections), checked by the build, and the AppImage is no larger than it was with linuxdeploy's strip
- [x] #3 The .deb, .rpm, Flatpak and tarball paths are checked to handle .relr.dyn
- [x] #4 reproducible.yml also runs on pull requests that change how the binaries are compiled or linked (Cargo.toml profiles, build.rs, .cargo)
- [x] #5 A release dry run on the branch is green
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- NO_STRIP=1 for linuxdeploy; after deployment the system strip (Ubuntu 26.04 binutils) strips every ELF in AppDir (usr/lib, plugins, qml, bin, libexec), the same set linuxdeploy stripped (340 files in main's 2026-12-07 reproducible run: 264 usr/lib, 39 qml, 34 plugins, 2 bin, 1 libexec), plus a check that fails on any .symtab/.debug_* left.
- Checked locally on a RELR test binary and library: stripped, still runs; the check flags an unstripped binary.
- Other formats in dry run 48218857692 (main + release gates): deb 26.10 and opensuse rpm and flatpak green; they use the distribution's binutils / flatpak-builder.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The AppImage builds again on main. Since TASK-0492 linked the binaries with packed relocations, linuxdeploy's bundled strip failed on .relr.dyn and build-appimage.sh exited 1 (release.yml ubuntu job, reproducible.yml).

- build-appimage.sh: NO_STRIP=1 for linuxdeploy; the system strip strips every ELF file in the AppDir (as linuxdeploy did); the build fails if any keeps .symtab or .debug_* sections.
- reproducible.yml also runs on PRs that change Cargo.toml files, build.rs or .cargo/.

Checks: release dry run 48224600060 green (every package and the release job); reproducible.yml compare passed; AppImage 256,502,264 bytes vs 257,038,840 in the last linuxdeploy-stripped build (2026-12-07) and 257,239,544 for v0.5.0; .deb, .rpm and Flatpak already handled .relr.dyn (green in dry run 48218857692 too); agy clean.
<!-- SECTION:FINAL_SUMMARY:END -->
