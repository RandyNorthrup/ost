---
id: TASK-0654
title: >-
  Ship a QtWebEngine and Qt with current security fixes in the AppImage and
  Flatpak
status: To Do
assignee: []
created_date: '2026-12-09T15:02:00Z'
updated_date: '2026-12-09T15:10:00Z'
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
- [ ] #1 The AppImage and tarball bundle a Qt whose QtWebEngine carries Chromium security fixes no older than the latest Qt patch release
- [ ] #2 The Flatpak builds against the newest BaseApp 6.11 (or later) QtWebEngine at release time, and the release notes state its Chromium security level
- [ ] #3 docs/security/vex/ost.openvex.json is refreshed for the new versions
<!-- AC:END -->
