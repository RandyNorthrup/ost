---
id: TASK-0571
title: 'Q25 audit: engine and desktop low findings, second batch'
status: To Do
assignee: []
created_date: '2026-12-06T02:25:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low findings from the Q25 re-audit's round 2 and its preview, and plausible ones to verify, in the Rust engine and the desktop backend (C++ included). docs/security/audit-2026-12-05.md lists each with its first verdict; TASK-0568 is the full list. Each item: fix it if confirmed, or record why it is rejected after checking.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Signing out of the default profile removes its outbox, drafts and chat requests (round 2 #5)
- [ ] #2 vfxplayer handles packed subsampled formats (UYYVYY411) by their real bytes per pixel or refuses them, and every error path releases the frame (round 2 #7)
- [ ] #3 Accepting screen control grants it only to the requester the alert showed (round 2 #12)
- [ ] #4 join_conversation_with_sdp checks its link with ensure_service_link (round 2 #17)
- [ ] #5 sized_lines reads font sizes only from formatting and clamps the line height; message HTML nesting has a depth limit (round 2 #21)
- [ ] #6 Off-path DTLS datagrams (not from the ICE peer once known) are dropped; DTLS 1.2 minimum; TURN responses checked for source and MESSAGE-INTEGRITY (overall #11, round 2 #10, #23)
- [ ] #7 Card pictures decide SVG on the final address after redirects; non-https catalog icons aren't handed to QML (round 1 #16, round 2 #9, #14)
- [ ] #8 Redaction covers HLS decryption keys, code_verifier and device_code (round 2 #24)
- [ ] #9 The remaining static caches (picture_cookie, ecs, chat_sync, link_unfurl) are keyed by or cleared with the sign-in (overall #3)
- [ ] #10 Each plausible engine/desktop item in TASK-0568 is verified: fixed if confirmed, or recorded as rejected with the reason (token headers on redirects, caller name over GetManagedObjects, calling-link ensure, media starting muted/held, KA files.read cap, HLS recursion, plain_client http, SSID logging, teams-cli logout cleanup, path containment, decompression caps, loop expires_in, trouter TLS minimum, shutdown RTL)
<!-- AC:END -->
