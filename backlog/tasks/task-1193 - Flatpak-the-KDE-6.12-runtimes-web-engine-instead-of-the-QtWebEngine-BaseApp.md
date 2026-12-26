---
id: TASK-1193
title: 'Flatpak: the KDE 6.12 runtime''s web engine instead of the QtWebEngine BaseApp'
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-26T05:15:00Z'
labels:
  - flatpak
  - packaging
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0983's comparison chose option (b): Flathub's org.kde.Platform 6.12 carries QtWebEngine 6.140.x itself, maintained by KDE's runtime team, and a runtime fix reaches users through flatpak update without a new OST release. The Flatpak bundle today copies io.qt.qtwebengine.BaseApp 6.11 into /app (QtWebEngine 6.11.3 with a Chromium resync, from one maintainer, on its last branch), so a web engine fix reaches users only with a new OST release. Move the Flatpak to the KDE 6.12 runtime and drop the BaseApp. It goes out only with a feature release, after the maintainer has agreed to TASK-0983's recommendation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Flatpak builds on org.kde.Platform and org.kde.Sdk 6.12 without io.qt.qtwebengine.BaseApp, and its QtWebEngine is the runtime's
- [ ] #2 release.yml's flatpak job writes the runtime's commit and its QtWebEngine version into the run's summary, in place of the BaseApp's
- [ ] #3 tools/ci/upstream-releases.sh watches the QtWebEngine version of KDE's 6.12 runtime against Qt's releases, in place of the BaseApp branch
- [ ] #4 The docs say where the Flatpak's web engine comes from (the licence note in the manifest, the notices, the Flatpak line of reproducible-builds.md)
- [ ] #5 The README or install docs and the changelog name the runtime the Flatpak then needs (org.kde.Platform 6.12)
- [ ] #6 Installing the bundle where only the 6.11 runtime is installed pulls 6.12 without a manual step
- [ ] #7 The bundle's file size and its installed size, before and after, are recorded
- [ ] #8 The new Flatpak passes the live checks: --check-web, H.264 and AAC, camera and screen share through PipeWire, a WebAuthn sign-in
<!-- AC:END -->
