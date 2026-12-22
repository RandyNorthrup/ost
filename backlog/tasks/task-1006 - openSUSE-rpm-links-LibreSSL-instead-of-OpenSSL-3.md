---
id: TASK-1006
title: openSUSE rpm links LibreSSL instead of OpenSSL 3
status: To Do
assignee: []
created_date: '2026-12-22T17:08:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Tumbleweed .rpm of every release since the first (0.2.1 to 0.6.2) links LibreSSL (libssl.so.60, libcrypto.so.57, LIBRESSL symbol versions), not OpenSSL 3. Its log says 'TLS: LibreSSL 4.4.1; key exchange offered: ; post-quantum hybrid first: no'. Nobody chose it: the spec asks for pkgconfig(openssl), and in the release's opensuse/tumbleweed container zypper resolves that to libressl-devel. ost-desktop and teams-cli then do all their TLS through LibreSSL: HTTP (reqwest native-tls), WebSockets, and calls' DTLS-SRTP. Priority: high if calls or certificate checks are broken there (then the fix goes into 0.6.3), else medium.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Why the release container picks LibreSSL is recorded (which package provides pkgconfig(openssl), and why zypper chose it)
- [ ] #2 What LibreSSL costs openSUSE users is recorded: post-quantum key exchange, the empty list of offered groups, TLS minimum version, refusal of expired, self-signed, wrong-host and untrusted certificates, and calls (DTLS-SRTP loopback tests, then an echo call from the Tumbleweed rpm)
- [ ] #3 The build container and the spec's BuildRequires name OpenSSL 3's devel package on openSUSE, and the Tumbleweed rpm links libssl.so.3 and libcrypto.so.3
- [ ] #4 A release check fails when any package (deb, rpm, AppImage, tarball, Flatpak, AUR) links a TLS library other than the one expected for it
<!-- AC:END -->
