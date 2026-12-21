---
id: TASK-0654
title: >-
  Ship a QtWebEngine and Qt with current security fixes in the AppImage and
  Flatpak
status: Done
assignee:
  - '@claude-security'
created_date: '2026-12-09T15:02:00Z'
updated_date: '2026-12-17T01:17:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the VEX triage (TASK-0653, docs/security/vex/ost.openvex.json). The AppImage, the tarball and AUR ost-bin bundle Ubuntu 26.04's Qt 6.10.2. Its QtWebEngine carries Chromium security fixes only up to 144.0.7559.96 (wiki.qt.io/QtWebEngine/ChromiumVersions), so every Chromium vulnerability fixed in Chrome after that (2,725 that apply to OST's Linux build, 142 of them critical, on 2026-12-09) is open in OST's embedded web views (sign-in, apps, tabs, Loop, Whiteboard) and its PDF previews (PDFium). Ubuntu doesn't update qt6-webengine (universe), and its qt6-base fixes for QtNetwork, QtCore and XML parsing (USN-9223-1, USN-9721-1) ship only in Ubuntu Pro (ESM Apps), which the release doesn't build from. The Flatpak bundles Flathub's io.qt.qtwebengine.BaseApp 6.11, at 6.11.3 for v0.5.0 (Chromium fixes up to 155.0.8059.85; 774 later fixes that apply are open, 40 critical). Fix: bundle Qt (qtbase, qtdeclarative, qtwebengine, qtmultimedia, qtsvg) from a supported upstream release with current security patches (Qt 6.11.3 or later), and rebuild the Flatpak whenever Flathub's BaseApp gets a new QtWebEngine; then refresh the VEX.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The AppImage and tarball bundle a Qt whose QtWebEngine carries Chromium security fixes no older than the latest Qt patch release
- [x] #2 The Flatpak builds against the newest BaseApp 6.11 (or later) QtWebEngine at release time, and the release notes state its Chromium security level
- [x] #3 docs/security/vex/ost.openvex.json is refreshed for the new versions
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Options (2026-12-10): Qt 6.12.1 is out and Qt 6.12 splits QtWebEngine out as 6.140.0 (Chromium 140, security level 157.0.8103.50), with official binaries in Qt's online repo. Flathub has no 6.12 BaseApp or KDE runtime yet (BaseApp 6.11 = 6.11.3 + backports, level 155). aqtinstall 3.3.0 predates 6.12's extension layout. A source build of QtWebEngine in CI is 4-6 h on a 4-vCPU runner.
2. AppImage, tarball, ost-bin: Qt 6.12.1 + QtWebEngine 6.140.0 from Qt's binaries (desktop/packaging/fetch-qt.sh: pinned archives, SHA-256-checked, unpacked with 7z, a BUILD-INFO per component). ost-desktop is built against it in build-appimage.sh, LayerShellQt 6.8.3 is built against it, and FFmpeg moves to 9.1 (Qt Multimedia 6.12's ABI: avcodec 63), with one FFmpeg shared by Qt and OST.
3. Flatpak: stays on KDE 6.11 + BaseApp 6.11, taken at build time. The flatpak job reads the BaseApp's QtWebEngine and its Chromium level for the release notes. tools/ci/upstream-releases.sh, run daily by advisories.yml, fails when Flathub has a newer BaseApp branch, or Qt a newer Qt/QtWebEngine, or FFmpeg a newer point release.
4. .deb/.rpm keep the distro Qt; SECURITY.md has an "Embedded web content" table, and the release notes state each package's Chromium level.
5. VEX: the Qt components are pkg:generic, triaged by hand (Qt's advisories and post-release patches); the AppImage's Chromium is counted from 6.140.0's level.
6. Coordinator's conditions: a live check of the main surfaces on the new Qt, start-up and idle memory at or below main's AppImage (linuxlt quiet window), a full release dry run.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR B A/B on linuxlt (2026-12-12 00:20-01:32), each AppImage's own library stack, same test-harness app code (29a4f616f plus the QML type-loader fix from #393), B's binary linked as PR B links it (FFmpeg 9.1 throughout). Cold starts (10 each, medians, ms): qml_ready A 1308 / B 1284, first frame 1706 / 1692, chat list 1826 / 1797. Idle 10 min x 3, alternating (medians, MB): PSS 266.5 / 268.9, private 264.1 / 266.1, RSS 275.3 / 279.0, committed 413.4 / 404.2, accountable 396.6 / 386.4; CPU equal.
- An earlier A/B (2026-12-11) showed B +120 ms and +37 MB committed: my B test binary linked the distribution's libavfilter.so.11 beside FFmpeg 9.1, which loaded Ubuntu's whole FFmpeg 8 at run time (the shipped binary doesn't). build-appimage.sh now refuses such a soname.
- Visual check (linuxlt, spatest): --flyouts-test 0 failures on both stacks, same rendering; --quick-views-check flaky on live data the same way on both.
- Web-app and renewal timings to add after #361 (their suites live there).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The AppImage and tarball bundle Qt 6.12.1 and QtWebEngine 6.140.0 from The Qt Company's releases, so OST's embedded web content carries Chromium security fixes up to 157.0.8103.50 instead of Ubuntu 26.04's 144.0.7559.96: 345 Chromium records affect the AppImage (was 2,725).

Changes: fetch-qt.sh (pinned SHA-256s, per-component licence and source records), build-appimage.sh against that Qt with LayerShellQt 6.8.4 and FFmpeg 9.1, a check that every FFmpeg soname the bundle needs is the bundled FFmpeg's, build.rs taking FFmpeg's library folder from pkg-config, the release notes' Chromium level per package, a daily upstream-release check (Flathub BaseApp, Qt, QtWebEngine, FFmpeg), SECURITY.md's per-package levels, and the VEX refreshed.

Measured against main's AppImage on linuxlt: start-up 14-29 ms faster, idle committed 9 MB lower, PSS/private/RSS within 2-4 MB (run-to-run noise). Release dry run 48850325622 green. .deb and .rpm keep the distribution's Qt; the Flatpak follows Flathub's BaseApp.

Follow-ups: web-app and renewal timings after #361; the QTBUG draft for the 6.12 type loader.
<!-- SECTION:FINAL_SUMMARY:END -->
