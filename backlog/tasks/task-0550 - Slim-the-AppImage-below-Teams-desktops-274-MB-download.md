---
id: TASK-0550
title: Slim the AppImage below Teams desktop's 274 MB download
status: In Progress
assignee:
  - '@slim550'
created_date: '2026-12-05T06:32:00Z'
updated_date: '2026-12-05T07:33:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- What 0.4.2's AppImage held (277.2 MB, 769 MB unpacked): ost-desktop 174 MB, libQt6WebEngineCore 198 MB, ICU data 32 MB, the Chromium locales 40 MB, FFmpeg and its codec/filter libraries (Ubuntu's libavcodec/avformat/avfilter pull in x265, SVT-AV1, rav1e, aom, codec2, flite, librsvg and more; ost-desktop links libavfilter itself for clip editing, so they stay). Every ELF file was already stripped (linuxdeploy strips by default); nothing had debug info left.
- Removed (22.2 MB unpacked): QtTest + Qt Quick Test (pulled in only because the Qt plugin scans the harness QML in desktop/qml), Controls styles Material/Universal/Imagine (OST uses Basic; QtQuick.Controls falls back to Fusion on Linux), QML modules Particles, LocalStorage (+Qt SQL), XmlListModel, VectorImage (+3 libs), Shapes DesignHelpers, the NMEA position plugin (+Qt Serial Port), qtwebengine_devtools_resources.pak (release builds drop QTWEBENGINE_REMOTE_DEBUGGING). The build checks that no remaining ELF has a NEEDED entry for a removed library.
- Kept on purpose: the 53 Chromium locales (OST ships every Teams language), image-format plugins (chat images), ibus input context, wl-shell/ivi/fullscreen shell plugins (tiny).
- Compression: the type2 runtime 20251108 supports only zlib and zstd ("this version supports only zlib, zstd" for an xz image, which would have been 231 MB). zstd -Xcompression-level 22 with -b 1M via appimagetool --mksquashfs-opt: 255 MB on 0.4.2's files, against 276 MB at appimagetool's defaults. Reading the 5 biggest files through the mounted image: 1.0 s new vs 1.0 s old (3 runs each, linuxlt load 2-3).
- LTO tried and not adopted: fat LTO with codegen-units=1 kept one rustc at 9.8 GB RSS for 14 min of the final link on testpc2 WSL (12 GB), so it was stopped to protect the box. It would also lengthen every release-profile build (CI's release-harness-off job, reproducible.yml twice, release.yml, Flatpak, RPM, AUR ost). The target is met without it.
- Result (PR #249 reproducible-build run 47489666599, main + this branch, bit-for-bit reproducible across the two builds): AppImage 256674296 bytes = 244.8 MB (-32.4 MB), unpacked 752.9 MB; tarball 244.0 MB (was 276.4 MB); .deb unchanged by this task (45.4 MB, Installed-Size 179.0 MB on current main).
<!-- SECTION:NOTES:END -->
