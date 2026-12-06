---
id: TASK-0568
title: 'Q25 audit: low findings left for later'
status: To Do
assignee: []
created_date: '2026-12-05T22:47:00Z'
updated_date: '2026-12-06T02:17:00Z'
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
- [ ] #16 Tab, task-module and stage-view addresses outside an app's valid domains get no TeamsJS answers or NAA tokens beyond what Teams gives them (round-2 preview #1)
- [ ] #17 A call's media starts muted or held when asked, instead of being muted just after its send loop starts (preview #4)
- [ ] #18 The knowledge agent's files.read and the HLS proxy's playlists are read with a byte cap and a depth limit (preview #17, overall #10)
- [ ] #19 Pre-authorized downloads (plain_client) refuse a redirect to http (preview #20)
- [ ] #20 Wi-Fi names and BSSIDs aren't written to the log file at the default level (preview #23)
- [ ] #21 teams-cli logout removes the timelines and web storage the desktop's sign-out removes, and biometric exports are written owner-only (preview #24)
- [ ] #22 A page's own window.print() in a hosted app goes through the same gate as ostPrint (preview #19)
- [ ] #23 OST's local-path checks resolve paths before comparing them, and save_video_frame is test-harness only (preview #27)
- [ ] #24 Message HTML and Adaptive Card nesting and zip/gzip/MSZIP inflation have limits (preview #29)
- [ ] #25 The aur job's attestation check names the source ref and signer workflow, and fluid-loader.js has a recorded provenance (preview #30)
- [ ] #26 loop_page clamps a service's expires_in (preview #13)
- [ ] #27 Signing out of the default profile removes its outbox, drafts and chat requests as an added profile's removal does (round 2 #5)
- [ ] #28 vfxplayer refuses or crops packed subsampled formats (UYYVYY411) by their real bytes per pixel (round 2 #7)
- [ ] #29 Accepting screen control grants it only to the requester the alert showed (round 2 #12)
- [ ] #30 join_conversation_with_sdp checks its link with ensure_service_link (round 2 #17)
- [ ] #31 sized_lines reads font sizes only from formatting and clamps the line height (round 2 #21)
- [ ] #32 App catalog icons that aren't https aren't handed to QML (round 2 #9)
- [ ] #33 Redaction covers HLS decryption keys, code_verifier and device_code; DTLS 1.2 minimum; TURN responses checked for MESSAGE-INTEGRITY and source (round 2 #23, #24)
<!-- AC:END -->
