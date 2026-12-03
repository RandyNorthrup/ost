---
id: TASK-0454
title: >-
  Calling: harden remote media input (SDP blob inflate, SRTP replay and
  rollover, TWCC, STUN responses)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T01:47:00Z'
updated_date: '2026-12-03T01:47:00Z'
labels:
  - calling
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An independent review (Gemini, verified by Claude against 7b54ab60; rows C1, C2 and H10) found that OST trusts media input from the network in several places:
- an incoming call's compressed SDP offer that is empty or truncated makes raw_inflate spin a core forever, and a small blob can inflate without limit;
- SRTP/SRTCP have no replay window, the rollover-counter estimate drops late packets from before a sequence wrap, MAC compares are not constant time, the crypto suite is not checked, and the 65th SSRC is never stored so it fails after its first wrap;
- TWCC arrival times are recorded before SRTP authentication and from any sender, with an unbounded map;
- any STUN Binding response (no transaction or integrity check) announces its sender as an ICE path, so a spoofer can block a call.

Built so far: none of this (checked rg and git log).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An empty, truncated or corrupt compressed SDP blob fails quickly instead of looping; output is capped near 256 KiB; the log preview never splits a UTF-8 character
- [ ] #2 Inbound SRTP and SRTCP reject replayed packets and packets older than a 64-packet window
- [ ] #3 Inbound SRTP estimates the rollover counter as RFC 3711 Appendix A, so late packets from before a sequence wrap still decrypt, and the stored index only moves forward
- [ ] #4 SRTP and SRTCP auth tags are compared in constant time
- [ ] #5 SDES crypto lines other than AES_CM_128_HMAC_SHA1_80 are refused
- [ ] #6 With 64 SSRCs stored, a new one evicts the least recently used instead of going unstored, so it keeps decrypting across its sequence wrap
- [ ] #7 TWCC arrivals are recorded only for packets that pass SRTP authentication from the selected peer; the arrivals map and sequence jumps are bounded
- [ ] #8 A STUN Binding response counts as an ICE path only when its transaction ID matches one of our checks and its MESSAGE-INTEGRITY verifies
- [ ] #9 Unit tests cover each of the above
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. sdp_compress: progress-checked inflate loop, 1 KiB+ start, 256 KiB cap, char-based preview.
2. srtp: per-context replay window (64-bit bitmap on the 48-bit SRTP / 31-bit SRTCP index), RFC 3711 App. A ROC estimate with full-index compare, constant-time tag check (Mac::verify_truncated_left), suite check in parse_crypto_line, LRU stream map.
3. twcc: drop backward jumps past a bound, restart on large forward jumps, cap the arrivals map.
4. webrtc_audio recv_loop: record TWCC after unprotect, only from the selected peer; STUN responses need a pending transaction id and valid MESSAGE-INTEGRITY (remote ice-pwd).
5. Unit tests per fix; cargo test via ghbuild/wslbuild; PR, CI, Codex.
<!-- SECTION:PLAN:END -->
