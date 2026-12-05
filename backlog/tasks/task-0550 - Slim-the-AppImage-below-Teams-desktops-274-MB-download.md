---
id: TASK-0550
title: Slim the AppImage below Teams desktop's 274 MB download
status: In Progress
assignee:
  - '@slim550'
created_date: '2026-12-05T06:32:00Z'
updated_date: '2026-12-05T06:32:00Z'
labels:
  - packaging
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy (2026-12-05): release 0.5.0 needs OST's self-contained AppImage smaller than Teams desktop's installer (MSTeams-x64.msix, 274.2 MB). OST 0.4.2's AppImage is 277.2 MB. Find what is in it, drop what OST never loads, strip, and use the strongest compression the AppImage runtime supports, keeping every feature working.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The release AppImage is smaller than Teams desktop's 274.2 MB download
- [ ] #2 Nothing OST uses is removed: the build fails if a removed library is still linked, and the slimmed AppImage passes a live smoke test (start, sign-in, chat, calendar, call window, camera preview, Loop page) on linuxlt and testpc2's WSL
- [ ] #3 docs/perf/benchmarks.md's download_mb and install_mb rows give the .deb and the AppImage, measured
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure what the 0.4.2 AppImage holds (extract, du, readelf, NEEDED graph).
2. Remove what the Qt plugin deploys but OST never loads; fail the build if anything still links a removed library.
3. Compression: the type2 runtime supports only zlib and zstd; use zstd level 22 with 1 MiB blocks via appimagetool --mksquashfs-opt.
4. Release profile: try LTO/codegen-units to shrink ost-desktop; keep only if build time and behaviour are acceptable.
5. Build the AppImage on a build box, smoke test live on linuxlt and testpc2 WSL, compare startup with 0.4.2.
6. Measure download and installed sizes of the .deb and the AppImage; update docs/perf/benchmarks.md and results.
<!-- SECTION:PLAN:END -->
