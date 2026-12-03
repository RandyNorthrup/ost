---
id: TASK-0473
title: Call lifecycle and media robustness (review Q6)
status: Done
assignee:
  - '@claude-q6'
created_date: '2026-12-03T07:22:00Z'
updated_date: '2026-12-03T10:43:00Z'
labels:
  - calling
  - review
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Verified review findings (overall batch 9, perf B4/M-2/C-9/B2, #161 leftovers): portal sessions leak when a share ends off the runtime; call tasks outlive failed starts; a failed resume leaves the call stuck on hold; a moved media session forgets a peer hold; ICE has two readers on one socket and answers unverified checks; STUN MESSAGE-INTEGRITY compared with ==; legacy media loops treat any STUN response as theirs; SDES lines may turn SRTCP encryption off; DTLS reads spin on a closed channel; the DTLS queue is unbounded; 2 KiB receive buffers truncate; FU-A reassembly is unbounded; TURN and ICE mishandle IPv6; WAV rate 0 hangs the resampler; avatar lip-sync inference runs in the mic callback; system sound shares an Rc across threads and keeps dead links; PipeWire queries can block forever.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ending a screen share closes the portal session even when the capture is dropped off the tokio runtime
- [x] #2 Call tasks spawned for a call are aborted when the start fails or the handle is dropped
- [x] #3 A failed resume leaves the resume link in place so resume can be retried; a moved media session applies the offer's hold
- [x] #4 ICE uses one socket reader that routes responses by transaction id, verifies MESSAGE-INTEGRITY in constant time on requests and responses
- [x] #5 Legacy media loops never treat an unsolicited STUN response as valid; SDES lines with UNENCRYPTED_SRTCP/SRTP or UNAUTHENTICATED_SRTP are refused; evicted-stream ROC behaviour documented
- [x] #6 DTLS read reports a closed channel as an error, the DTLS queue is bounded, receive buffers hold a full datagram, FU-A reassembly is capped
- [x] #7 TURN binds the server's address family; ICE candidates with IPv6 addresses parse
- [x] #8 A WAV voice profile with an invalid sample rate is refused
- [x] #9 Avatar viseme inference runs on its own thread; system sound uses atomics and drops stale links; PipeWire queries end on a timer or an error
- [x] #10 Unit tests cover each guard; a live 1:1 test call covers hold/resume and share start/stop/start
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check every item on origin/main (all still present except as noted).
2. task_guard (AbortOnDrop, TaskSet) for call tasks; ScreenCapture keeps its runtime Handle; resume_with keeps the link until success; moved session applies offer_holds.
3. ICE: one reader (check_candidate answers signed peer checks, PendingChecks by txn id + integrity), constant-time MI, incoming checks verified in webrtc recv_loop and media.rs; media loops drop unsolicited STUN.
4. SRTP: refuse UNENCRYPTED_SRTCP/SRTP, UNAUTHENTICATED_SRTP; document eviction ROC safety.
5. M8: DtlsIo Disconnected -> error, bounded DTLS queue, 64 KiB receive buffer, FU-A cap, TURN family + lookup, IPv6 candidate SocketAddr::new, WAV rate check. M8 d/g (vfx/src/lib.rs, Q9-owned) -> TASK-0474.
6. Perf: avatar feed on its own thread; system_sound atomics + stale links; PipeWire loops bounded by timer and error.
7. Unit tests per guard; live 1:1 call on linuxlt (hold/resume, share start/stop/start with portal sessions checked).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked every item on main (ccfd737f): all still present.
- M8 letters follow the overall report's location order: d (fitted cache keyed by a pointer) and g (fit_cover) are in vfx/src/lib.rs, owned by the native batch (Q9), so they went to TASK-0474. f, h, i, j, l, m and n are fixed here.
- ICE: IceAgent's STUN responder task removed; check_candidate is the socket's only reader (it answers signed peer checks and takes responses by transaction id with integrity). PendingChecks moved from webrtc_audio to ice.
- SRTP eviction: documented as safe at MAX_EVICTED (only authenticated packets store or evict streams; a stream returning with ROC > 0 fails authentication).
- Tests on linuxlt: calling:: 521 passed; ost-vfx avatar/voice_isolation 8 passed.
- Live on linuxlt (OST Test 2 calling OST Test 3, virtual mics): ICE/DTLS OST to OST on the direct path and to a Teams relay; hold and resume; share, stop, share (restore token), stop, with no portal session of the caller left while it still ran.
- Found: sharing after a hold/resume ends the call (OfferContentTypeNotConsistent; our re-offers keep OFFER_CONTENT_TYPE after the music-on-hold mixer's sdp-ngc offer). Pre-existing: TASK-0480.
- Harness --share-cycle added (docs/desktop.md).
- PR #178.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Call lifecycle and media robustness from the review (Q6): overall batch 9, perf B4/M-2/C-9/B2 and the #161 leftovers. PR #178.

Changes:
- calling::task_guard (AbortOnDrop, TaskSet): a WebRTC session's tasks, its ICE check loop and the media starts that run during accept are aborted with their owner.
- ScreenCapture keeps its runtime Handle and closes the portal session there, also when dropped off the runtime.
- resume_with keeps the resume link until the resume succeeds (incoming and outgoing); a media session moved by a re-offer takes the offer's hold.
- ICE: one reader (check_candidate answers signed peer checks, takes responses by transaction id with integrity), no responder task; MESSAGE-INTEGRITY compared in constant time; incoming checks answered only when signed with our password; legacy media loops drop unsolicited STUN; IPv6 candidates via SocketAddr::new (legacy media picks IPv4 only, its socket is IPv4).
- SRTP: SDES lines with UNENCRYPTED_SRTCP, UNENCRYPTED_SRTP or UNAUTHENTICATED_SRTP refused; an evicted stream returning at ROC 0 documented as safe.
- DtlsIo reports a closed channel as an error; DTLS queue bounded; 64 KiB receive buffer; FU-A capped at 4 MiB; TURN binds the server's family, resolves IPv6 literals, takes answers only from the server; WAV profiles with impossible rates refused.
- Avatar lip-sync inference on its own thread; system sound atomics and stale-link cleanup; PipeWire queries bounded by a timer and core errors.
- Harness --share-cycle.

Tests: unit tests for every guard; calling:: 521 passed and ost-vfx avatar/voice_isolation 8 passed on linuxlt; CI green. Live on linuxlt: OST Test 2 calling OST Test 3 with virtual mics: ICE/DTLS direct and to a Teams relay, hold/resume, share/stop/share (restore token)/stop with no portal session left.

Follow-ups: TASK-0474 (M8 d/g in vfx/src/lib.rs, owned by Q9), TASK-0480 (sharing after hold/resume ends the call; pre-existing).
<!-- SECTION:FINAL_SUMMARY:END -->
