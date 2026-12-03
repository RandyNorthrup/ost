---
id: TASK-0478
title: >-
  1:1 call with Teams desktop on the LAN connects without audio (DTLS timeout),
  no Share, and Leave fails
status: In Progress
assignee:
  - '@claude-a0478'
created_date: '2026-12-03T09:20:00Z'
updated_date: '2026-12-03T13:01:00Z'
labels:
  - calling
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-0469 (remote control certification, 2026-12-03): OST Test 3 in OST (testpc1 WSLg, mirrored networking) called OST Test 2 (Teams desktop on testpc2, same LAN). Teams answered; ICE connected to 10.10.11.205:50006, then "WebRTC audio failed: DTLS handshake timed out". The call showed "Connected without audio", Share was unavailable (can_share=false), so remote control in a 1:1 call couldn't be tried, and Leave logged "hang up failed: No way to end this call" (the window kept the call until it ended from the other side). Evidence: docs/qa/remote-control/w17-1to1.log.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A 1:1 call between OST and Teams desktop on the same LAN connects with audio (DTLS completes)
- [x] #2 Leave ends a 1:1 call whose media failed
- [x] #3 Screen sharing and give/take control work in a 1:1 call with Teams desktop, or the reason they can't is documented
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce: OST on linuxlt and under WSL (testpc1) calling Teams desktop (testpc2), with DTLS/ICE diagnostics
2. Find the root cause against the candidates (#161, #170, #167, WSL mirrored networking, DTLS role)
3. Fix it in outgoing.rs; make Leave end a call whose media failed
4. Unit test reproducing it; live re-check; 1:1 share and control rows of the certification
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Reproduced 2026-12-03 on current main (with #178), OST Test 3 under WSL on testpc1 calling OST Test 2 in Teams desktop on testpc2, with Teams set to accept 28 s after it rings: "early media answer; waiting for the acceptance" (2 s after the call is placed), "no acceptance after the early answer; taking it" (20 s later), ICE connected to 10.10.11.205, then "DTLS handshake timed out (as the client, 0 datagrams from the peer, 4 sent)", connected with has_audio=false can_share=false, and Leave: "hang up failed: No way to end this call". The callAcceptance came 8 s later and went nowhere.
- Accepting within 20 s, the same call connects with audio and DTLS on linuxlt and under WSL (Teams answers setup:passive, OST is the DTLS client; its first flight is 750 bytes). Leave works (callLeg 202).
- Root cause: outgoing.rs took Teams desktop's early mediaAnswer (sent as soon as it rings) as the answer after EARLY_ANSWER_GRACE (20 s). Teams runs no DTLS before its user accepts, and the call's links (callLeg, end, mediaRenegotiation) only come in the callAcceptance. So: no audio, no Share, no way to end the call. In the certification run the UIA helper accepted more than 20 s after the ring.
- Not the cause: #161 and #170 merged after the 05:07 UTC failure (07:18 and 06:42 UTC); #167 only filters link hosts (the links were absent, not refused); WSL mirrored networking works (Teams' own LAN checks don't reach OST under WSL, but ours do and the relay path answers); no DTLS role or fingerprint problem; Teams' checks are signed (answered after #178).

- Fix (outgoing.rs): an early answer never answers the call; the call rings until the callAcceptance (or RING_TIMEOUT, as before), which answers it (with the early answer's SDP if it carries none: read_answer now takes an acceptance without its own blob). EARLY_ANSWER_GRACE is gone. hang_up: callLeg, then the end link, then (new) leaving the call's conversation (links.leave from the call request, as a withdrawn call does), so a call without a leg or end link still ends for both sides. Diagnostics: the DTLS timeout says its role and how many datagrams came and went; the first DTLS datagram, each path that answered ICE, and a check not signed with our password are logged. Unit test an_early_answer_never_answers_the_call (the 2026-12-03 sequence).
- Live on the fix (2026-12-03): Teams accepting 28 s after it rings, OST on linuxlt and under WSL on testpc1: rings until the accept, then ICE, DTLS (OST client, Teams' first flight 751 bytes), audio, and Leave ends the call (callLeg 202). Evidence docs/qa/remote-control/w17-1to1-fixed.log.
- AC3: in the 1:1 call both shares work (Teams to OST and OST to Teams desktop). Control isn't available: Teams disables Give control and offers no Request control, because its data line (m=x-data, rtp sctp) is turned down by OST in 1:1 calls. Filed TASK-0503. Evidence w17-1to1-share-control.txt; certification rows W17 and O9.
<!-- SECTION:NOTES:END -->
