---
id: TASK-0925
title: >-
  Calls: send the receive-side feedback Chrome sends, so a Teams web sender
  isn't held to 320x180 for OST
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-20T18:51:00Z'
updated_date: '2026-12-25T22:30:00Z'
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

No receiver reports also means a sender can't see the loss OST sees. That may explain part of the inbound loss TASK-0921's bisect measured (7-62 lost units per 2.5 min leg from Teams desktop on testpc2's Wi-Fi): a sender that hears of no loss doesn't back off for it. The live check here should compare that loss before and after.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Chrome (Teams web on linuxlt) sends back to a Teams web sender is compared with what OST sends to the same sender on the same link: RTCP packet types and rates (sender and receiver report blocks, transport-wide feedback, REMB, NACK, PLI) and the answer's b= lines, extmap and rtcp-fb; the findings go in this task's notes
- [ ] #2 OST sends what the comparison shows the sender's estimate needs: at least report blocks for each stream it receives (fraction and cumulative lost, highest sequence number, jitter, LSR and DLSR) about once a second as WebRTC does, and transport-wide feedback on received video whenever it is negotiated; tests cover the report blocks' values for a stream with known loss and jitter
- [ ] #3 Live, in one slot on one link: each sender sends OST the same resolution and frame rate (within one step) as it sends a Chrome receiver, and its quality isn't held back for bandwidth: Teams web on winpc (to OST and to Teams web on linuxlt), and Teams desktop on testpc2's Wi-Fi as in the 2026-12-20 bisect (to OST and to Teams web), since most of whom OST talks to use Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
AC #2 (approved by the coordinator 2026-12-25):
1. src/calling/recv_report.rs: one Source per received SSRC (at most srtp::MAX_STREAMS = 64, an SSRC SRTP drops goes too), counted as libwebrtc's receive statistics count, fed after SRTP at the demux points with the arrival instant taken as the packet left the socket.
2. Report blocks in our SR on a line we send (audio every 5 s, video each second), else in an RR from a reporter task (one of the call's tasks), every interval spread over 0.5-1.5 of it; at most 31 a packet, rotating; a stream silent 8 s drops out; SRTCP as before.
3. Transport-wide feedback: no change until AC #1 shows an offer with an id of 15 or more (twcc::sequence_number reads both header forms; take_offered_twcc declines 15+ because our send side writes only the one-byte form).
4. Tests (recv_report_tests.rs, rtcp_tests.rs, an end-to-end call, a source check) and red drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
WebRTC (libwebrtc main 798c0a59f68c, 2026-12-25), what the blocks follow:
- modules/rtp_rtcp/source/receive_statistics_impl.cc: every packet counts as received, duplicates and late ones lowering the loss (UpdateCounters :121-157); a jump over kDefaultMaxReorderingThreshold (50, rtp_rtcp_config.h:16; video too when it doesn't NACK, video/rtp_video_stream_receiver2.cc:1257-1259) waits for its follower, two in a row are a restart without loss (UpdateOutOfOrder :72-119); jitter only on a new RTP timestamp, jumps of 5 s of 90 kHz ignored (:149-178); no block after 8 s of silence (kStatisticsTimeout :39, :247); fraction 255*lost/expected since the last report, cumulative loss clamped to 0..0x7FFFFF (:255-283); the block order rotates (RtcpReportBlocks :403-418).
- modules/rtp_rtcp/source/rtcp_sender.cc: 5 s audio, 1 s video, randomised 0.5-1.5 (ComputeTimeUntilNextReport :624-660); LSR/DLSR from the last SR (CreateReportBlocks :694-713); at most 31 blocks (kMaxNumberOfReportBlocks, rtcp_packet/receiver_report.h:29).
<!-- SECTION:NOTES:END -->
