---
id: TASK-0521
title: >-
  Call media crypto: document what Teams negotiates for DTLS-SRTP and SDES, use
  the strongest it accepts
status: In Progress
assignee:
  - '@claude-pqc'
created_date: '2026-12-04T03:13:00Z'
updated_date: '2026-12-04T04:44:00Z'
labels:
  - security
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DTLS and SRTP parameters are dictated by Teams interop. Test live against Teams desktop which SRTP profiles (AES_256_CM, AEAD_AES_256_GCM) and DTLS certificate key types (P-384) Teams accepts, document it, and adopt stronger options only when calls keep working. Built so far: DTLS 1.2 with a P-256 self-signed cert, SRTP_AES128_CM_SHA1_80, SDES AES_CM_128_HMAC_SHA1_80 (src/calling/webrtc_audio.rs, sdp.rs, srtp.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What Teams offers and accepts for DTLS (version, groups, certificate key) and SRTP/SDES suites is measured live against Teams desktop on testpc1 and documented
- [x] #2 OST uses the strongest options Teams accepts without breaking any call path, or the reason it keeps the current ones is documented
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Log DTLS-SRTP parameters (version, group, cipher, both cert keys, SRTP profile) after every handshake
2. Test-harness probes OST_DTLS_SRTP_PROFILES and OST_DTLS_CERT_CURVE
3. Live 1:1 calls OST Test 2 (linuxlt) -> ost-test1 (Teams desktop, testpc1): baseline, GCM profiles offered, P-384 certificate
4. Read Teams' SDP for SDES suites
5. Adopt stronger options only if Teams accepts them without breaking calls; document
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Live 2026-12-03 (OST Test 2 on linuxlt -> ost-test1, Teams desktop testpc1, Accept via UIA): baseline DTLSv1.2 x25519 ECDHE-ECDSA-AES256-GCM-SHA384, Teams cert ECDSA P-384 (CN=Skypert Self-Signed, ecdsa-with-SHA256, ~26 h), OST cert P-256, SRTP_AES128_CM_SHA1_80.
- Probe (OST_DTLS_SRTP_PROFILES=GCM256:GCM128:CM, OST_DTLS_CERT_CURVE=P-384): Teams desktop accepted OST's P-384 cert and picked SRTP_AEAD_AES_256_GCM. Echo test call (media server 52.115.x): same (P-384 cert both ways, AEAD_AES_256_GCM).
- Teams' SDES offers (media server dumps on linuxlt) list AES_CM_128_HMAC_SHA1_32/80 and AEAD_AES_256_GCM.
- Implemented AEAD_AES_256_GCM (RFC 7714) in srtp.rs (OpenSSL AES-256-GCM), checked against libsrtp output (pylibsrtp 1.1.0); offered first in use_srtp; P-384/SHA-384 DTLS cert; P-384 ECDHE first.

- After (defaults): Teams desktop 1:1 DTLSv1.2 secp384r1 ECDHE-ECDSA-AES256-GCM-SHA384, P-384 both, SRTP_AEAD_AES_256_GCM, 1002 packets sent in 20 s (testpc1 has no mic so Teams sends none). Echo test call: same, received 1261 packets / 0 undecryptable, played peaks 30-66 (levels only, speakers stay muted). Voicemail server: RSA-2048 cert, ECDHE-RSA, P-384, AEAD_AES_256_GCM.
- The Echo test-call harness turned linuxlt's camera on and wrote screenshots; they were deleted unviewed.
- SDES path (sdp.rs answers used by incoming.rs, call_test.rs) left on AES_CM_128_HMAC_SHA1_80: incoming.rs belongs to another agent; follow-up.
<!-- SECTION:NOTES:END -->
