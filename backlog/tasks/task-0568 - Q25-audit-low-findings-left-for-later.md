---
id: TASK-0568
title: 'Q25 audit: low findings left for later'
status: To Do
assignee: []
created_date: '2026-12-05T22:47:00Z'
updated_date: '2026-12-05T23:11:00Z'
labels:
  - security
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low-severity findings from the Q25 pre-0.5.0 security re-audit that weren't fixed in the audit's PRs (defence in depth, design reviews or repository settings). Each was checked by hand; see docs/security/audit-2026-12-05.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Token clients never carry Teams' own auth headers (X-Skypetoken, Authentication) across a redirect to another host (security #5)
- [ ] #2 The release and AUR secrets live in a protected GitHub environment limited to v* tags (security #9; a repository setting for Randy)
- [ ] #3 Other local users can't read a headset call's caller name through ModemManager's GetManagedObjects (security #10)
- [ ] #4 media_gate.js gates frames reached through window[n]/frames[n], and the Media permission opens the gate only in frames on the app's valid domains (security #13)
- [ ] #5 Card pictures decide SVG on the final address after redirects, and app and activity icons load through remote_image_file (security #16)
- [ ] #6 Calling, recording, middle-tier, AMS and zip-download token requests pass token_hosts::ensure as defence in depth (security #17)
- [ ] #7 OdspCopilotPane's subframes navigate only to https, about: and blob: (security #19)
- [ ] #8 The AUR ost package's source archive is checked against a release-attested sum (security #26)
- [ ] #9 The Flatpak's login1, NetworkManager, BlueZ, Downloads and PipeWire grants are reviewed and their manifest comments say what each allows (security #27)
- [ ] #10 VideoFilterHost keeps its socket address out of the page's globals and the loopback servers check Origin (security #29)
- [ ] #11 Custom emoji ids are validated before they reach a URL or HTML (security #30)
- [ ] #12 Launchpad .dsc fallbacks are signature-checked and the signer container's base image is pinned by digest (security #31)
- [ ] #13 Off-path DTLS datagrams from addresses other than the ICE peer are dropped (overall #11.1)
- [ ] #14 Trouter's session client uses the shared TLS 1.2 minimum (overall #35) and the ODSP console nonce comes from a CSPRNG (overall #17.2)
- [ ] #15 The remaining static caches (picture_cookie, ecs, chat_sync, link_unfurl entitlements) are keyed by or cleared with the sign-in (overall #3)
<!-- AC:END -->
