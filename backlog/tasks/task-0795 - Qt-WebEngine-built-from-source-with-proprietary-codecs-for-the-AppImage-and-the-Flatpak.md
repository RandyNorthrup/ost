---
id: TASK-0795
title: >-
  Qt WebEngine built from source with proprietary codecs for the AppImage and
  the Flatpak
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-14T00:27:00Z'
updated_date: '2026-12-25T22:15:00Z'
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
- [x] #2 The artefact is stored outside CI (a GitHub release asset) and fetch-qt.sh downloads it and checks its pinned SHA-256; CI never rebuilds it
- [ ] #3 The AppImage (so the tarball and AUR ost-bin) and the Flatpak use it
- [ ] #4 ost-desktop --check-web reports canPlayType for H.264 and AAC, and the AppImage and Flatpak checks fail unless both play
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Open question (coordinator, 2026-12-14): the .rpm uses the distribution's Qt WebEngine. Release dry run 49190965183 showed Fedora 45's and openSUSE Tumbleweed's already at 6.140.0 (Chrome 140), and Fedora builds it without H.264 or AAC. Once our own build exists, list the options for the .rpm with trade-offs: depend on the distribution's build (as now), bundle ours, or recommend RPM Fusion's. Don't change the .rpm until Randy decides.

- 2026-12-14 run 1 (passkey agent, linuxlt, flatpak-builder in the freedesktop 25.08 SDK, -j6): failed after 1 h 39 min at ninja step 14118/24972, compiling device/bluetooth/bluez/bluetooth_adapter_bluez.cc: chromeos/constants/chromeos_features.h is missing (Qt's Chromium ships chromeos/constants without sources). Peak use about 14.5 GB of 31 GB; no OOM.
- Cause: the hybrid patch turns on use_bluez; three Linux-built files include that header without using it. A scan of device/bluetooth and device/fido for includes of headers the tarball lacks found no others in Linux-built files (the ash/ and nearby ones are already under IS_CHROMEOS; device/bluetooth/chromeos/, cast/ and device/fido/cros/ aren't built here).
- desktop/packaging/qtwebengine/: build-qtwebengine.sh (flatpak-builder with ccache, -j as given, nice/ionice; writes the tarball, its SHA-256 and inputs.txt), qtwebengine-build.yml (the qt module runs fetch-qt.sh itself, with network, so the archive list stays in one place), patches/0001 (the WebAuthn hybrid transport, reviewed) and 0002 (drops the three unused includes).

- 2026-12-17 (#432): fetch-qt.sh installs build 1 (RandyNorthrup/ost-deps qtwebengine-6.140.0-1, runtime asset SHA-256 30fdf1c4…, pinned; a mismatch is refused and the file deleted) in place of Qt's prebuilt QtWebEngine and QtPdf, with its BUILD-INFO (Qt's source release, built-by OST's recipe) so BUNDLED-LIBRARIES, the SBOM and the source archive (which now also carries desktop/packaging/qtwebengine/) describe it; FETCH_QT_WEBENGINE=qt keeps Qt's prebuilt ones for the recipe's own build. --check-web reports H.264 and AAC, and build-appimage.sh fails unless both are 'probably'. Checked on testpc2: both modes, a wrong pin refused, h264/aac 'probably' and PublicKeyCredential in a page from the resulting prefix. The Flatpak (AC #3) is still the BaseApp's; the second independent build of build 1 is pending (MacBook, 2026-12-17).

- 2026-12-19: build 2 published as RandyNorthrup/ost-deps qtwebengine-6.140.0-2 (runtime 08ef85a7…, debug a4fabfad…) and pinned in fetch-qt.sh. Reproducibility: two clean, uninterrupted builds on different hosts (C: MacBook VM -j5; D: linuxlt -j6) gave byte-identical outputs (d2e87261… for the build's tarball) and identical link order (Qt6WebEngineCore.debug's 12,819 FILE symbols). Getting there: build 1 (published 12-16, resumed twice outside flatpak-builder) lost its Qt-side debug info on the way and no clean build reproduces it, so it's superseded; two clean builds (A MacBook, B linuxlt) still differed in the order of 14 moc objects in libQt6WebEngineCore, because Qt WebEngine's tools/scripts/gn_find_mocables.py prints the moc inputs from a Python set (random hash seed per process); the recipe now sets PYTHONHASHSEED=0 (upstream report drafted: ~/.local/share/ost-remaining/testinfra/qwe-repro/qt-bug-gn-find-mocables-draft.md, for Randy's Qt account). Also learned: Chromium's own ninja takes its job count only from NINJAFLAGS at configure (nproc+2 otherwise; that OOM'd a 20 GB VM), and a stopped build is rebuilt from scratch, never resumed. Build 2's runtime verified on the MacBook VM (H.264/AAC/VP9/Opus probably, page loads, PublicKeyCredential, QtWebEngineProcess).
<!-- SECTION:NOTES:END -->
