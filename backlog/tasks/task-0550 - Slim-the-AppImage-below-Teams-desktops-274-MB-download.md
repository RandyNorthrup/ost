---
id: TASK-0550
title: Slim the AppImage below Teams desktop's 274 MB download
status: Done
assignee:
  - '@slim550'
created_date: '2026-12-05T06:32:00Z'
updated_date: '2026-12-05T07:51:00Z'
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
- [x] #1 The release AppImage is smaller than Teams desktop's 274.2 MB download
- [x] #2 Nothing OST uses is removed: the build fails if a removed library is still linked, and the slimmed AppImage passes a live smoke test (start, sign-in, chat, calendar, call window, camera preview, Loop page) on linuxlt and testpc2's WSL
- [x] #3 docs/perf/benchmarks.md's download_mb and install_mb rows give the .deb and the AppImage, measured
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

- Live smoke tests of PR #249's AppImage (OST-0.4.2-repro-x86_64.AppImage, sha256 f851d6c4…, built from main + this branch), 2026-12-04/05 PST, both under Xvfb with throwaway XDG dirs, OST_NO_KEYRING=1, BROWSER=/bin/true, no-op mimeapps and a virtual mic (pactl confirmed nothing recorded from alsa_input.*):
  - linuxlt (OST Test 3): started (window in ~2.6-4 s; no missing plugin or library), signed in on Microsoft's page inside OST (typed with xdotool, password from creds.md via stdin), chat "OST perf chat 18", Calendar (events=7), Meet now alone (joined, 12 s, left), camera preview with a v4l2loopback test pattern pinned by OST_CAMERA_DEVICE, Loop page in a chat's Notes (LOOPHOST loop-page-container rendered, connected). Old 0.4.2 AppImage gives the same stderr warnings and the same sign-in.
  - testpc2 WSL (OST Test 2): WSLg couldn't show windows (msrdc in session 0; 0.4.2 fails the same way), so Xvfb inside WSL; FUSE worked. Started, signed in, chat, Calendar, Meet now alone (OST recorded from ost_slim2_mic), Settings ▸ Devices (WSL has no cameras: empty list, black preview, no crash, as 0.4.2), Loop page in "OST group test" ▸ Notes rendered. Ran 9.5 min without a crash.
  - Same in 0.4.2 and the new build, so not from this task: Loop opened from More apps stays blank (filed as TASK-0551); icon ticket-diagonal-20-filled fails to load.
  - Incident (linuxlt): on the first visit to Settings ▸ Devices OST opened the real integrated camera through PipeWire; one screenshot taken then showed only a dark 35 px strip. It was blanked and then deleted unviewed; the camera was pinned to the virtual one (or a nonexistent device) after that.
  - Startup to window (linuxlt, load ~0.3-1): new 2.6 s against 0.4.2's 18-20 s, but that gap comes from code merged since 0.4.2 (TASK-0492 and others), not from the packaging. The packaging alone reads back as fast (above).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The AppImage is now 245 MB (256,674,296 bytes), down from 0.4.2's 277 MB, so it is smaller than Teams desktop's 274 MB installer. The tarball shrinks the same way (244 MB, was 276 MB).

Changes (desktop/packaging/build-appimage.sh):
- Leaves out what the Qt plugin deploys but OST never loads (22 MB unpacked):
  - QtTest and Qt Quick Test, which only the harness QML imports;
  - the Material, Universal and Imagine Controls styles;
  - the QML modules Particles, LocalStorage (with Qt SQL), XmlListModel, VectorImage and Shapes' DesignHelpers;
  - the NMEA position plugin (with Qt Serial Port);
  - Chromium's DevTools front end, which release builds can't open.
  The build fails if anything left still links a removed library.
- Compression: zstd level 22 with 1 MiB blocks, the strongest the type2 runtime reads (only zlib and zstd; xz is refused). appimagetool's defaults were level 15 with 128 KiB blocks. Reads back as fast as before. The reproducible-build workflow still gets bit-for-bit identical results.
- Every ELF file was already stripped (linuxdeploy). Fat LTO was tried for ost-desktop and dropped: the final link needed about 10 GB of RAM, and the target is met without it.

Docs: benchmarks.md's download_mb and install_mb rows give the .deb and the AppImage separately:
- .deb: 45 MB download, 179 MB installed. With all its dependencies on a bare Ubuntu 26.04 it is 312 MB and 1069 MB, which is stated.
- AppImage: 245 MB download; it runs in place, and takes 753 MB unpacked.
- Raw numbers are in docs/perf/results/2026-12-05/sizes.jsonl. CHANGELOG has the entry.

Live: smoke tests passed on linuxlt and on testpc2 WSL, both under Xvfb because WSLg was down on testpc2: start, sign-in, chat, calendar, a Meet now call window, camera preview (virtual camera on linuxlt; no camera in WSL) and a Loop page in a chat's Notes.

Follow-up: the Loop app (More apps ▸ Loop) stays blank, and 0.4.2 does the same. Filed as TASK-0551.
<!-- SECTION:FINAL_SUMMARY:END -->
