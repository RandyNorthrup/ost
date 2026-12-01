---
id: TASK-0411
title: Ubuntu 26.10 .deb package
status: In Progress
assignee:
  - '@t411'
created_date: '2026-12-01T06:50:00Z'
updated_date: '2026-12-01T06:52:00Z'
labels:
  - packaging
  - release
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A user on Ubuntu 26.10 asked for a package. Releases ship .deb packages built for Ubuntu 26.04 and Debian testing only. Ubuntu 26.10 users need a .deb that installs and runs on their release, a CI check so it keeps working, and install docs that say which .deb to pick.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Evidence on whether the Ubuntu 26.04 .deb installs and runs on Ubuntu 26.10 (dependencies, Qt and library sonames) is recorded in this task, with the decision it leads to
- [ ] #2 Releases ship .deb packages for Ubuntu 26.10 (ost-desktop and teams-cli) built in the ubuntu:26.10 container, with the target in the asset name, in SHA256SUMS and with build-provenance attestations like the other assets
- [ ] #3 CI builds the Ubuntu 26.10 .deb on every code change, installs it with apt in ubuntu:26.10, runs ost-desktop --version and teams-cli --version, and starts the desktop app headless (offscreen QPA) with no missing libraries
- [ ] #4 Install docs, the README and the wiki-facing docs list which .deb to pick for Ubuntu 26.04, Ubuntu 26.10 and Debian testing
- [ ] #5 CHANGELOG has an entry under Unreleased
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Check whether the v0.4.0 Ubuntu 26.04 .deb installs on Ubuntu 26.10: compare its Depends with the 26.10 (stonking) archive and try apt in ubuntu:26.10.
2. Based on that, add an Ubuntu 26.10 build to release.yml: the deb-only job becomes a matrix (debian:testing, ubuntu:26.10); the release job already puts every file in SHA256SUMS and attests it.
3. Add desktop/packaging/test-deb-install.sh (apt install, --version for both apps, ldd for missing libraries, a headless offscreen start), run it in the release deb jobs and in a new CI job that builds the 26.10 .deb in ubuntu:26.10 on every code change.
4. Update README, docs/desktop.md, SECURITY.md where they list packages, add CHANGELOG.md with an Unreleased entry, and give the wiki session the Installation page text.
5. Open the PR, get CI green and Codex clean, resolve threads, mark Done.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: nothing for 26.10 (no "26.10"/"stonking" in the code, history or backlog). Releases build .deb for Ubuntu 26.04 (ubuntu job) and Debian testing (debian job); build-deb.sh names packages <v>-1~<ID><VERSION_ID>, so a build in ubuntu:26.10 is named ...ubuntu26.10... with no script change.

Evidence (2026-11-30), v0.4.0 ost-desktop_0.4.0-1.ubuntu26.04_amd64.deb against the Ubuntu 26.10 (stonking + -updates + -security) archive:
- Qt: 26.04 has 6.10.2, 26.10 has 6.11.2. ost-desktop Depends on qt6-declarative-private-abi (= 6.10.2) and qt6-webengine-private-abi (= 6.10.2) (QtQuick and QtWebEngine private API, pinned by dh_shlibdeps); 26.10 only Provides (= 6.11.2).
- apt in ubuntu:26.10 refuses it: "ost-desktop Depends qt6-declarative-private-abi (= 6.10.2) but none of the choices are installable".
- Same sonames otherwise: libavcodec62/libavformat62/libavfilter11/libavutil60/libswscale9 (FFmpeg 8.0.1 -> 8.1.2), libpipewire-0.3-0t64, libwebrtc-audio-processing-1-3, libqt6*6, libc6 2.43 -> 2.44.
- OpenSSL: 26.10 still ships libssl3t64 3.5.5 at run time, but libssl-dev is OpenSSL 4.0.3 (libssl4), so a 26.10 build links libssl4 (openssl-sys 0.9.118 supports 4.x). The 26.04 teams-cli alone does install on 26.10.
- All Build-Depends exist on 26.10 (rustc/cargo 1.97, Qt 6.11.2 dev packages, FFmpeg 8.1 dev).

Decision: the 26.04 .deb does not work on 26.10 (Qt private ABI pin), so releases get a separate Ubuntu 26.10 build.
<!-- SECTION:NOTES:END -->
