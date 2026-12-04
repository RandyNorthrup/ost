---
id: TASK-0527
title: 'OpenSSF silver: reproducible release builds, verified in CI'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:45:00Z'
updated_date: '2026-12-04T18:48:00Z'
labels:
  - security
  - ci
  - packaging
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OpenSSF Best Practices silver `build_repeatable` (MUST; gold `build_reproducible`) is unmet: packages set SOURCE_DATE_EPOCH and build --locked, but nobody has rebuilt a release and compared it bit for bit, and Rust/Qt/packaging may embed build paths and timestamps.

Built so far: SOURCE_DATE_EPOCH from the commit time in release.yml for the .deb/.rpm and the SBOM; fetch-bundled-sources.sh uses tar --sort=name --mtime.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Release builds set SOURCE_DATE_EPOCH from the tagged commit and pass --remap-path-prefix so no build path is embedded in Rust output
- [x] #2 Qt rcc/qmlcachegen output and packaging archives (tar, zip, .deb, .rpm, AppImage) have deterministic ordering, owners and mtimes
- [x] #3 A CI workflow (weekly and on release-workflow changes) builds the Linux release twice in different paths and compares the hashes, running diffoscope on a mismatch
- [x] #4 docs/security/reproducible-builds.md says how to verify a release and documents any format that can't be made reproducible and how far it gets
- [x] #5 docs/security/openssf-best-practices.md build_repeatable and build_reproducible rows updated with the evidence
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find what varies: SOURCE_DATE_EPOCH, build paths, rcc file times, link order, archive order and times.
2. reproducible.sh sourced by every package script; release.yml passes the commit time.
3. reproducible.yml: two builds, different paths and file times, compare and diffoscope.
4. docs/security/reproducible-builds.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Found: release.yml's distribution containers check out without git, so `SOURCE_DATE_EPOCH=$(git log ... || date +%s)` fell back to the build time in every package job. Now the version job reads the commit time once and every package job gets it as SOURCE_DATE_EPOCH.
- desktop/packaging/reproducible.sh (sourced by build-deb.sh, build-rpm.sh's spec, build-appimage.sh, build-tarball.sh): SOURCE_DATE_EPOCH, rustc --remap-path-prefix and GCC -ffile-prefix-map for the source, target and CARGO_HOME folders (DEB_CFLAGS_APPEND/DEB_CXXFLAGS_APPEND for dpkg-buildpackage), QT_RCC_SOURCE_DATE_OVERRIDE, LC_ALL=C.UTF-8, TZ=UTC, umask 022.
- Tarball: tar --sort=name --mtime=@SDE --owner=0 --group=0 --numeric-owner --format=gnu, normalized modes, gzip -9n. AppImage: AppDir modes normalized; mksquashfs takes times from SOURCE_DATE_EPOCH. rpm: use_source_date_epoch_as_buildtime, clamp_mtime_to_source_date_epoch, _buildhost reproducible.
- .github/workflows/reproducible.yml: two builds (runners, folders ost vs elsewhere/a-longer/path-to/the-source, second with every file touched to 2001), no cache, the release's steps (deb, install the debs, AppImage, tarball); compare job runs desktop/packaging/compare-builds.sh and diffoscope on a mismatch. Weekly (Monday 03:41 UTC), on PR changes to the release scripts, and workflow_dispatch.
- The first run failed in the AppImage step: the release installs the .debs (test-deb-install.sh) before the AppImage, which brings the Qt plugins it bundles (libqsvgicon.so). The workflow now does the same.
- The build boxes were all busy (wslbuild waited on testpc1, testpc2 and the MacBook), so the proof is the PR's own Reproducible build run.

- Second PR run (two runners): teams-cli .deb bit-for-bit the same; ost-desktop not. diffoscope: (1) rcc resource tree times (cxx-qt-build's qt-build-utils runs rcc with env_clear(), so SOURCE_DATE_EPOCH and QT_RCC_SOURCE_DATE_OVERRIDE never reach it) -> CXX_QT_AUTORCC_OPTIONS=--format-version:1 (no times; Qt then dates resources by the executable, so the QML disk cache still notices upgrades); (2) NEEDED/symbol-version order (cxx-qt-build keeps Qt modules in a HashSet) -> desktop/build.rs names the Qt libraries again after builder.build(), since rustc keeps a library's last -l (checked with --print link-args: the order is then fixed); (3) README.md mtime from the checkout -> build copy and AppDir touched to SOURCE_DATE_EPOCH.
- Two release builds on linuxlt (same file system, different folders): with (1)-(3) the stripped binaries differed only in the 20-byte GNU build ID, a hash over the whole linked file including local symbol names (ThinLTO `.llvm.<hash>` suffixes differ between build folders) -> CARGO_PROFILE_RELEASE_STRIP=symbols in package builds.
- Across runners, openh264-sys2 0.9.9's build script walks its C sources with WalkDir unsorted (ext4 hash order with a per-file-system seed) -> CARGO_HOME on tmpfs (creation order = .crate archive order) in release.yml's ubuntu job and reproducible.yml; the cache keeps only registry/cache and index. Upstream fix would be a sort in its glob_import (not filed: no contact with outside projects).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OpenSSF silver `build_repeatable` (and gold `build_reproducible`) is met: the Ubuntu 26.04 release files build bit-for-bit the same, and CI proves it every week.

Proof: reproducible.yml run 47392527942 on the PR built both .debs, the AppImage and the tarball on two runners, in `ost` and `elsewhere/a-longer/path-to/the-source`, the second with every file dated 2001, with no cache: "all 4 files are bit-for-bit the same".

Changes:
- desktop/packaging/reproducible.sh, sourced by every package script:
  - SOURCE_DATE_EPOCH;
  - --remap-path-prefix and -ffile-prefix-map for the source, target and CARGO_HOME folders;
  - rcc resource format 1 (CXX_QT_AUTORCC_OPTIONS; cxx-qt-build clears rcc's environment);
  - symbols stripped at link time;
  - LC_ALL, TZ and umask.
- release.yml reads the commit time once (the containers have no git, so it used to fall back to the build time). The Ubuntu job unpacks the crates on tmpfs, because openh264-sys2 compiles its C files in directory order.
- desktop/build.rs names the Qt libraries after cxx-qt-build in a fixed order (cxx-qt-build's HashSet randomised the NEEDED order).
- Archive handling:
  - the tarball is sorted, with fixed times, owners and modes, and gzip -n;
  - the AppDir and the .deb build copy are dated SOURCE_DATE_EPOCH;
  - rpm takes its build time and file times from SOURCE_DATE_EPOCH and uses a fixed build host.
- .github/workflows/reproducible.yml runs weekly, on changes to the release scripts, and by hand; compare-builds.sh runs diffoscope on any mismatch.
- docs/security/reproducible-builds.md covers how it works, how to rebuild a release with Ubuntu's snapshot archive and compare it, and what isn't verified and why: the Flatpak bundle's OSTree commit time, the Debian testing, 26.10, Fedora and Tumbleweed packages, attestations and SBOMs. OST has no signed installers.

Follow-up: openh264-sys2's unsorted WalkDir should be sorted upstream; until then CARGO_HOME must be on tmpfs (documented).
<!-- SECTION:FINAL_SUMMARY:END -->
