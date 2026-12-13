---
id: TASK-0794
title: >-
  The AppImage bundles Qt WebEngine's helper process again; every package proves
  a page loads
status: To Do
assignee: []
created_date: '2026-12-13T23:16:00Z'
labels:
  - packaging
  - bug
  - qtwebengine
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since 4ebd49da5 (TASK-0492, #339: Qt WebEngine loaded when a web page is first shown) ost-desktop no longer links libQt6WebEngineCore. linuxdeploy-plugin-qt deploys QtWebEngineProcess, its .pak resources, icudtl.dat and the locales only for a binary that links WebEngineCore, and build-appimage.sh's EXTRA_QT_MODULES named webenginequick but never webenginecore. So every AppImage built from main since then (and the tarball and AUR ost-bin made from it) aborts at its first web page (sign-in, the silent renewal, web apps, Immersive Reader): "could not find Qt WebEngine Process". v0.5.0 (2026-12-07) predates it. Found by the PR B web-app A/B on linuxlt (2026-12-13).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 build-appimage.sh deploys Qt WebEngine's helper, resources and locales (EXTRA_QT_MODULES has webenginecore)
- [ ] #2 build-appimage.sh fails unless the AppDir has QtWebEngineProcess, every resource Qt WebEngine installs (but the dev tools' .pak) and the locales
- [ ] #3 ost-desktop --check-web loads a local page in Qt WebEngine offscreen, runs script in it and exits 0, or exits non-zero on a failure, an abort or a timeout
- [ ] #4 The built AppImage, the installed .deb and .rpm and the Flatpak each pass --check-web in CI
<!-- AC:END -->
