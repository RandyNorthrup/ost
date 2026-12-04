---
id: TASK-0527
title: 'OpenSSF silver: reproducible release builds, verified in CI'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:45:00Z'
updated_date: '2026-12-04T15:50:00Z'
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
- [ ] #1 Release builds set SOURCE_DATE_EPOCH from the tagged commit and pass --remap-path-prefix so no build path is embedded in Rust output
- [ ] #2 Qt rcc/qmlcachegen output and packaging archives (tar, zip, .deb, .rpm, AppImage) have deterministic ordering, owners and mtimes
- [ ] #3 A CI workflow (weekly and on release-workflow changes) builds the Linux release twice in different paths and compares the hashes, running diffoscope on a mismatch
- [ ] #4 docs/security/reproducible-builds.md says how to verify a release and documents any format that can't be made reproducible and how far it gets
- [ ] #5 docs/security/openssf-best-practices.md build_repeatable and build_reproducible rows updated with the evidence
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
<!-- SECTION:NOTES:END -->
