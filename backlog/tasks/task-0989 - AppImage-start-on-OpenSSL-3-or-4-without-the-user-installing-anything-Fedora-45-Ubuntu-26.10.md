---
id: TASK-0989
title: >-
  AppImage: start on OpenSSL 3 or 4 without the user installing anything (Fedora
  45, Ubuntu 26.10)
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-22T12:47:00Z'
updated_date: '2026-12-25T20:03:00Z'
labels:
  - packaging
  - appimage
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The AppImage, tarball and AUR ost-bin take OpenSSL from the system (build-appimage.sh EXCLUDES libssl.so*/libcrypto.so*), and ost-desktop links libssl.so.3/libcrypto.so.3 at load time through openssl-sys (reqwest native-tls, the openssl crate for DTLS-SRTP, the WebSockets' TLS). Fedora 45 and Ubuntu 26.10 moved to OpenSSL 4: their standard desktops (Fedora's workstation-product and kde-desktop environments, ubuntu-desktop and kubuntu-desktop; resolved in containers 2026-12-22) have only libssl.so.4, so OST doesn't start there until the user installs openssl3-libs / libssl3t64 (0.6.2's notes; #875 makes AppRun say so). Tumbleweed and Ubuntu 26.04 still ship OpenSSL 3. Options: (a) bundle OpenSSL 3 in the AppImage: works everywhere, but then OST ships OpenSSL's security fixes itself (each OpenSSL advisory means a new OST release, and the bundle's certificate paths must stay the system's); (b) load whichever of libssl.so.3 or .so.4 the host has, if Qt's TLS backend (Qt's OpenSSL plugin; check how it loads libssl) and our crates can use OpenSSL 4's ABI: openssl-sys built against 3 and resolved at runtime, or a build against each with a launcher choosing; (c) move our crates to rustls where they can (the Cargo.toml comment notes an ICU issue with it). (b) is preferred (coordinator): the system keeps patching OpenSSL.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The AppImage starts and signs in on Fedora 45 Workstation and Ubuntu 26.10 as installed (OpenSSL 4 only), and on Ubuntu 26.04 and Tumbleweed (OpenSSL 3), with no package installed by the user
- [ ] #2 OpenSSL's security fixes keep coming from the system, or, if OpenSSL is bundled, its updates are tracked by the daily upstream check and ship as OST releases (the cost written down in the PR)
- [x] #3 TLS (HTTPS, WebSockets, DTLS-SRTP call media) and Qt WebEngine pages work on both OpenSSL versions, tested in containers of each distribution
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 (ci, whole-list check): In Progress, not To Do: the AppImage and tarball carry their own OpenSSL 3 since 0.6.3 (#883, bce892d71 on main; AppRun maps it only where the system has no OpenSSL 3). #3 ticked: #883 Tests table (2026-12-22, fresh containers): Fedora 45 (OpenSSL 4 only), Fedora 45 + openssl3-libs, Ubuntu 26.10, Ubuntu 26.04 and Tumbleweed each ok for --check-web (Qt WebEngine), the Qt TLS plugin and FFmpeg https; DTLS-SRTP on OpenSSL 4 live (Fedora 45 teams-cli answered a Teams web video call, DTLS-SRTP established) and in CI (tools/ci/dtls-openssl4.sh in the Ubuntu 26.10 job and every release run); the push WebSocket ran on the copy for a whole real-account call (Fedora 45, 19:57 UTC). Not yet: #1, a sign-in is proven only on Fedora 45 (teams-cli, token refresh); Ubuntu 26.10, 26.04 and Tumbleweed were start and --check-web only. #2: the copy is bundled, and the daily upstream check (advisories.yml -> tools/ci/upstream-releases.sh) covers Qt, QtWebEngine, FFmpeg and the Flatpak BaseApp but not libssl3t64; OpenSSL fixes are followed only by the CI agent's local openssl-fix-watch timer (CVE-2026-95690: not fixed in resolute-updates/-security as of 2026-12-25 17:20 UTC). Left: libssl3t64 in upstream-releases.sh (or an OSV check of the bundled version), and a sign-in on 26.10/26.04/Tumbleweed.
<!-- SECTION:NOTES:END -->
