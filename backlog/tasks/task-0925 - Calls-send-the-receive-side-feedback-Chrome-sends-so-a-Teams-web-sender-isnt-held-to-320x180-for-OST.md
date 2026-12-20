---
id: TASK-0925
title: >-
  Calls: send the receive-side feedback Chrome sends, so a Teams web sender
  isn't held to 320x180 for OST
status: To Do
assignee: []
created_date: '2026-12-20T18:51:00Z'
labels:
  - calls
  - video
  - network
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured 2026-12-20 18:33-18:49 UTC (the TASK-0492 agent's linuxlt runs, logs ost0867-slot50c): the same sender, Teams web on winpc (Chrome, OpenH264), sent OST 320x180 at 20 fps with qualityLimitationReason "bandwidth", and sent Teams web on linuxlt 960x540 at 20 fps on the same link in the same slot. So the sender's bandwidth estimate for OST stays low, which points at the feedback OST sends back.

A first reading of the code: OST's RTCP on a WebRTC call carries no report blocks on what it receives (the sender reports forward_video and the audio path send are built with an empty RtpRecvStats; rtcp::build_receiver_report is used only by the call test), so the sender gets no fraction lost, jitter or LSR/DLSR from OST. Transport-wide feedback is answered in a 1:1 call only when the offer's extension id is 1-14 (take_offered_twcc). OST sends no REMB and writes no b=AS or b=TIAS. Chrome as the receiver sends report blocks, transport-wide feedback and (in some setups) REMB; which of these the sender's estimate is missing for OST is the first thing to establish.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Chrome (Teams web on linuxlt) sends back to a Teams web sender is compared with what OST sends to the same sender on the same link: RTCP packet types and rates (sender and receiver report blocks, transport-wide feedback, REMB, NACK, PLI) and the answer's b= lines, extmap and rtcp-fb; the findings go in this task's notes
- [ ] #2 OST sends what the comparison shows the sender's estimate needs: at least report blocks for each stream it receives (fraction and cumulative lost, highest sequence number, jitter, LSR and DLSR) about once a second as WebRTC does, and transport-wide feedback on received video whenever it is negotiated; tests cover the report blocks' values for a stream with known loss and jitter
- [ ] #3 Live, in one slot on one link: Teams web on winpc sends OST the same resolution and frame rate (within one step) as it sends Teams web on linuxlt, and its qualityLimitationReason for OST is not "bandwidth"
<!-- AC:END -->
