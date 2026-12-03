---
id: TASK-0473
title: Call lifecycle and media robustness (review Q6)
status: In Progress
assignee:
  - '@claude-q6'
created_date: '2026-12-03T07:22:00Z'
updated_date: '2026-12-03T07:35:00Z'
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
- [ ] #1 Ending a screen share closes the portal session even when the capture is dropped off the tokio runtime
- [ ] #2 Call tasks spawned for a call are aborted when the start fails or the handle is dropped
- [ ] #3 A failed resume leaves the resume link in place so resume can be retried; a moved media session applies the offer's hold
- [ ] #4 ICE uses one socket reader that routes responses by transaction id, verifies MESSAGE-INTEGRITY in constant time on requests and responses
- [ ] #5 Legacy media loops never treat an unsolicited STUN response as valid; SDES lines with UNENCRYPTED_SRTCP/SRTP or UNAUTHENTICATED_SRTP are refused; evicted-stream ROC behaviour documented
- [ ] #6 DTLS read reports a closed channel as an error, the DTLS queue is bounded, receive buffers hold a full datagram, FU-A reassembly is capped
- [ ] #7 TURN binds the server's address family; ICE candidates with IPv6 addresses parse
- [ ] #8 A WAV voice profile with an invalid sample rate is refused
- [ ] #9 Avatar viseme inference runs on its own thread; system sound uses atomics and drops stale links; PipeWire queries end on a timer or an error
- [ ] #10 Unit tests cover each guard; a live 1:1 test call covers hold/resume and share start/stop/start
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
