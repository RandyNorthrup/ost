---
id: TASK-0795
title: >-
  Qt WebEngine built from source with proprietary codecs for the AppImage and
  the Flatpak
status: To Do
assignee: []
created_date: '2026-12-14T00:27:00Z'
updated_date: '2026-12-14T02:32:00Z'
labels:
  - packaging
  - qtwebengine
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt's prebuilt Qt WebEngine 6.140.0 (TASK-0654, #432) has no proprietary codecs: canPlayType answers no for H.264 and AAC, where Ubuntu's 6.10.2 (today's AppImage) and Flathub's io.qt.qtwebengine.BaseApp (today's Flatpak) play them. Meeting recordings play in a WebEngineView (RecapWindow), and web apps' H.264 video too. Randy chose to build Qt WebEngine ourselves, once per Qt release on a build box, cached and pinned by checksum (2026-12-14).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 build-qtwebengine.sh builds Qt WebEngine and Qt PDF from Qt's source with proprietary codecs, inside the freedesktop SDK the Flatpak uses, against fetch-qt.sh's Qt, and records its inputs (source and patch SHA-256s, SDK commit)
- [ ] #2 The artefact is stored outside CI (a GitHub release asset) and fetch-qt.sh downloads it and checks its pinned SHA-256; CI never rebuilds it
- [ ] #3 The AppImage (so the tarball and AUR ost-bin) and the Flatpak use it
- [ ] #4 ost-desktop --check-web reports canPlayType for H.264 and AAC, and the AppImage and Flatpak checks fail unless both play
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Open question (coordinator, 2026-12-14): the .rpm uses the distribution's Qt WebEngine. Release dry run 49190965183 showed Fedora 45's and openSUSE Tumbleweed's already at 6.140.0 (Chrome 140), and Fedora builds it without H.264 or AAC. Once our own build exists, list the options for the .rpm with trade-offs: depend on the distribution's build (as now), bundle ours, or recommend RPM Fusion's. Don't change the .rpm until Randy decides.
<!-- SECTION:NOTES:END -->
