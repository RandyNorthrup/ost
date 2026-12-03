---
id: TASK-0454
title: >-
  Calling: harden remote media input (SDP blob inflate, SRTP replay and
  rollover, TWCC, STUN responses)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T01:47:00Z'
updated_date: '2026-12-03T06:41:00Z'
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
- [x] #1 An empty, truncated or corrupt compressed SDP blob fails quickly instead of looping; output is capped near 256 KiB; the log preview never splits a UTF-8 character
- [x] #2 Inbound SRTP and SRTCP reject replayed packets and packets older than a 64-packet window
- [x] #3 Inbound SRTP estimates the rollover counter as RFC 3711 Appendix A, so late packets from before a sequence wrap still decrypt, and the stored index only moves forward
- [x] #4 SRTP and SRTCP auth tags are compared in constant time
- [x] #5 SDES crypto lines other than AES_CM_128_HMAC_SHA1_80 are refused
- [x] #6 With 64 SSRCs stored, a new one evicts the least recently used instead of going unstored, so it keeps decrypting across its sequence wrap
- [x] #7 TWCC arrivals are recorded only for packets that pass SRTP authentication from the selected peer; the arrivals map and sequence jumps are bounded
- [x] #8 A STUN Binding response counts as an ICE path only when its transaction ID matches one of our checks and its MESSAGE-INTEGRITY verifies
- [x] #9 Unit tests cover each of the above
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. sdp_compress: progress-checked inflate loop, 1 KiB+ start, 256 KiB cap, char-based preview.
2. srtp: per-context replay window (64-bit bitmap on the 48-bit SRTP / 31-bit SRTCP index), RFC 3711 App. A ROC estimate with full-index compare, constant-time tag check (Mac::verify_truncated_left), suite check in parse_crypto_line, LRU stream map.
3. twcc: drop backward jumps past a bound, restart on large forward jumps, cap the arrivals map.
4. webrtc_audio recv_loop: record TWCC after unprotect, only from the selected peer; STUN responses need a pending transaction id and valid MESSAGE-INTEGRITY (remote ice-pwd).
5. Unit tests per fix; cargo test via ghbuild/wslbuild; PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Implemented all of C1a/b/c, C2.1-C2.4c, H10.1-H10.3 (commit a735247f); PR #161.
- cargo test --lib --features video,audio,screencast on testpc2 (calling::srtp, sdp_compress, twcc, webrtc_audio, ice, sdp): 76 passed.
- Constant-time compare uses digest's Mac::verify_truncated_left (no new dependency).
- Not live-checked (no live calls in this batch). Assumes Teams signs Binding responses with MESSAGE-INTEGRITY (RFC 8445); if not, the peer's own checks still name the path.

- Codex P2 (evicted streams lose counters) fixed; CodeQL hard-coded-key alerts on test literals fixed by generating test keys at run time; rebased on main after #163, preview uses crate::text::truncate_utf8. testpc2: 55 affected tests pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hardened OST against hostile media input from the network (review rows C1, C2, H10). PR #161.

Changes:
- sdp_compress: raw_inflate fails when an iteration makes no progress (an empty or truncated offer blob from a caller used to spin a core forever), starts at 4 KiB and caps output at 256 KiB. The not-SDP log preview uses crate::text::truncate_utf8.
- srtp:
  - A 64-entry replay window on the 48-bit SRTP and 31-bit SRTCP index, checked before the MAC and updated only after authentication.
  - The ROC estimate follows RFC 3711 Appendix A, so late packets from before a wrap decrypt, and only the full index moves the state forward.
  - Tags are compared in constant time (Mac::verify_truncated_left).
  - Only AES_CM_128_HMAC_SHA1_80 crypto lines are accepted.
  - Inbound, a 65th SSRC evicts the least recently used one. The evicted stream's highest indices are kept (up to 1024 streams), so a returning SSRC keeps its ROC and its old packets stay replays.
  - Outbound streams are never evicted, because a restarted one would reuse the keystream.
- twcc: arrivals are recorded only after SRTP authentication and from the ICE-selected peer. A jump of more than 4096 forward restarts the report, one more than 4096 back is dropped, and the map is capped at 8192.
- ICE: a Binding response names a path only when it answers one of our checks' transaction IDs (the last 512) and its MESSAGE-INTEGRITY verifies with the peer's ice-pwd.

Tests: unit tests for each fix (empty, truncated and oversized blobs; the preview; a wrap with late packets; the Appendix A table; SRTP and SRTCP replay; the 65th SSRC across a wrap, plus an evicted stream returning; outbound never evicted; suite refusal; whole-tag checks; TWCC bounds; a spoofed STUN response). cargo test on testpc2: 55 passed (calling::srtp, sdp_compress, twcc, webrtc_audio). CI Build and test and Clippy passed at 79c47977.

Not live-checked (no live calls in this batch). This assumes Teams signs its Binding responses (RFC 8445). If it didn't, the peer's own checks would still name the path.
<!-- SECTION:FINAL_SUMMARY:END -->
