---
id: TASK-0411
title: Ubuntu 26.10 .deb package
status: Done
assignee:
  - '@t411'
created_date: '2026-12-01T06:50:00Z'
updated_date: '2026-12-01T07:46:00Z'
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
- [x] #2 Releases ship .deb packages for Ubuntu 26.10 (ost-desktop and teams-cli) built in the ubuntu:26.10 container, with the target in the asset name, in SHA256SUMS and with build-provenance attestations like the other assets
- [x] #3 CI builds the Ubuntu 26.10 .deb on every code change, installs it with apt in ubuntu:26.10, runs ost-desktop --version and teams-cli --version, and starts the desktop app headless (offscreen QPA) with no missing libraries
- [x] #4 Install docs, the README and the wiki-facing docs list which .deb to pick for Ubuntu 26.04, Ubuntu 26.10 and Debian testing
- [x] #5 CHANGELOG has an entry under Unreleased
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

Implementation (PR #130):
- release.yml: deb-only job is now a matrix `deb` (debian:testing, ubuntu:26.10); assets ost-desktop_<v>-1.ubuntu26.10_amd64.deb and teams-cli_<v>-1.ubuntu26.10_amd64.deb go through the release job's SHA256SUMS and attest-build-provenance (subject-path dist/*).
- desktop/packaging/test-deb-install.sh: apt install of both .debs, --version of both apps against Cargo.toml, ldd of both binaries and QtWebEngineProcess, ost-desktop offscreen for 30 s in a fresh home (must still be running; output must name no missing library, platform plugin or QML module). Run in all three release .deb jobs.
- ci.yml: new job "Ubuntu 26.10 package" (build-deb.sh in ubuntu:26.10 + the install test), counted in the docs-only skip check (7 jobs).
- README, docs/desktop.md, new CHANGELOG.md (Unreleased). Wiki Installation text is in the PR body for the wiki session (the wiki is its own repo; the live page describes 0.4.0, which has no 26.10 file yet).

Checks:
- CI "Ubuntu 26.10 package" on PR #130 passed: built 0.4.0~ci-1~ubuntu26.10, apt installed it in ubuntu:26.10, "ost-desktop 0.4.0" / "teams-cli 0.4.0", ldd clean, offscreen start exit 124 (still running after 30 s; QML loaded, QtWebEngine started, FFmpeg 8.1.2 picked up), no missing library/plugin/module lines.
- Release dry run 46594112310 on the branch: deb (ubuntu-26.10) and deb (debian) passed the same install test. The 26.10 ost-desktop Depends libssl4 (>= 4.0.0), qt6-declarative-private-abi (= 6.11.2), qt6-multimedia-private-abi (= 6.11.2); teams-cli Depends libssl4. So both packages differ from the 26.04 ones, not only ost-desktop.
- There is no `ost` command: the desktop app's binary is ost-desktop (`ost-desktop --version`).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Releases now ship an Ubuntu 26.10 .deb, because the Ubuntu 26.04 one doesn't install there.

Why a separate build: the 26.04 ost-desktop .deb depends on qt6-declarative-private-abi (= 6.10.2) and qt6-webengine-private-abi (= 6.10.2). Ubuntu 26.10 ships Qt 6.11.2, so apt refuses it ("none of the choices are installable"). The FFmpeg, PipeWire and webrtc-audio-processing sonames match. 26.10 builds against OpenSSL 4 (libssl4). The 26.10 build depends on Qt 6.11.2's private ABI and libssl4.

Changes:
- release.yml: the deb-only job is a matrix (debian:testing, ubuntu:26.10). The new assets are ost-desktop_<v>-1.ubuntu26.10_amd64.deb and teams-cli_<v>-1.ubuntu26.10_amd64.deb. They go into SHA256SUMS and get build-provenance attestations like every release file.
- desktop/packaging/test-deb-install.sh (new): installs both .debs with apt, checks both --version outputs, runs ldd, and starts ost-desktop offscreen for 30 s with no missing library, plugin or QML module. All three release .deb jobs run it.
- ci.yml: the new job "Ubuntu 26.10 package" builds the .deb in ubuntu:26.10 and runs the install test on every code change.
- README, docs/desktop.md and a new CHANGELOG.md (Unreleased) say which .deb to pick. The wiki Installation text is in PR #130 for the wiki session.

Tests: CI "Ubuntu 26.10 package" passed. Release dry run 46594112310 passed: 26.04, 26.10 and Debian packages all install-tested, and SHA256SUMS lists the ubuntu26.10 files. The v0.4.0 26.04 .deb was checked with apt in ubuntu:26.10.

Not verified: attestation of the 26.10 files on a real tag. It is the same dist/* step, and dry runs skip it.
<!-- SECTION:FINAL_SUMMARY:END -->
