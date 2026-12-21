---
id: TASK-0921
title: >-
  Calls: retransmit lost video packets (NACK + RTX) as Teams does, instead of a
  keyframe per loss
status: Done
assignee:
  - '@claude'
created_date: '2026-12-20T17:06:00Z'
updated_date: '2026-12-21T10:02:00Z'
labels:
  - calls
  - video
  - network
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/pull/652
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST answers a peer video line with rtcp-fb nack pli and ccm fir only: no generic nack and no RTX payload type, although Teams offers rtcp-fb * nack and an RTX payload type for each video format (Teams desktop 26334's 1:1 offer: 99 apt=107 for H.264, 100/125/115 for its others). So a receiver that loses a packet of our camera or shared screen cannot ask for it again; it asks for a keyframe instead. And our senders burst: a frame's packets go out back to back (no packet pacer), and the encoder adds a keyframe of its own every 2 s (its intra period, there so a receiver that lost packets recovers: a stand-in for retransmission).

Measured 2026-12-20 (the PLI bisect for #652, Teams desktop 26334.1703 on testpc2 Wi-Fi receiving OST on testpc1, ~2.5 min legs): at 960x540 30 fps (#652 round 1) Teams asked for 22-25 keyframes, every 4.47 s, each 0.24-1.1 s after one of our own 2 s keyframes (median 0.43 s; 41 of 47 within 0.6 s); at 640x360 15 fps (main) 5-6, about every 10 s, 0.4-1.9 s after one (median 1.0-1.6 s), so not tied to them. Teams seems to ask at most every ~4 s: 4.47 s is two of our keyframe intervals plus that 0.45 s. So the big keyframe bursts are what gets lost on the Wi-Fi link, and with no retransmission each loss costs a keyframe. Inbound loss on the same link was 7-62 lost units per leg; a loss-free run got 4 requests; Teams web on a wired PC got 0.

WebRTC answers both: a pacer spreads each frame's packets at a multiple of the target rate (libwebrtc: 2.5x), and NACKs are answered from a history of sent packets on RTX (RFC 4585 generic NACK, RFC 4588 RTX), retransmissions going first. Once both are in, the 2 s keyframe interval could go as WebRTC's does (keyframes only when asked); that is a separate decision, not this task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OST offers and answers generic NACK (a=rtcp-fb:<pt> nack) and an RTX payload type (rtpmap rtx/90000, fmtp apt=<pt>, its SSRC in the FID group) for the camera and the shared screen, as Teams does; a peer without RTX still gets a working line
- [x] #2 The senders keep a bounded history of sent packets (about 1 s, with a size cap) and answer a NACK by resending those packets on RTX (the original sequence number in the payload), not what is too old; tests cover the history bound, a NACK for kept and for dropped packets, and the RTX packet format
- [x] #3 Received NACKs and retransmissions are counted (debug log and Call health), and retransmission stays within a share of the send rate so a burst of loss cannot double the bitrate
- [x] #4 Live, Teams desktop 1:1 on a lossy link (testpc2 Wi-Fi, or netem loss of 1-2 percent): keyframe requests for our camera drop from every ~4.5 s to rare, with NACKs answered by RTX in the log; no regression on a clean wired link (Teams web 720p30)
- [x] #5 The camera and share senders pace their packets instead of sending each frame back to back: spread at a multiple of the send rate (libwebrtc paces at 2.5x the target), retransmissions ahead of new media; tests cover a keyframe-sized frame going out spread, a small frame going out at once, and the pacer never falling behind the stream
- [x] #6 Red drill, live: with RTX and pacing turned off (a runtime switch in the same build), the same lossy leg gets its keyframe requests right after our own keyframes again
- [x] #7 #652 merges after: #652 with this task against today's main on the same testpc2 link, two legs each, gets keyframe requests at or below main's with inbound loss in the same range
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Pacing first, its own PR on main: a packet pacer (packet_pacer.rs) in forward_video, at 2.5x the line's target bitrate (RtpLine carries the target the sender sets), 5 ms burst, nothing waiting over 250 ms, probes only when nothing is queued; OST_VIDEO_PACING=0 turns it off. Tests: unit tests with explicit instants, and forward_video spreading a keyframe-sized frame (red drill: unpaced, it bursts).
2. NACK + RTX second, a PR on top: generic NACK parsing, a 1 s send history per line with a quarter-of-the-rate budget, RTX packets (OSN first) through the pacer ahead of media, SDP offers and answers with rtx/apt, generic nack, the RTX SSRC in the range and FID group; OST_VIDEO_RTX=0 turns it off.
3. Test-harness override of the camera's send size and rate for the size-or-rate A/B.
4. Live on testpc2 Wi-Fi (slot from the coordinator): red drill with both off, the A/B, then #652 with this against main.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#807): pacing. The camera and the shared screen pace their packets at 2.5x the encoder's target bitrate (packet_pacer.rs; 5 ms burst, nothing waits over 250 ms, probes only when nothing is queued), OST_VIDEO_PACING=0 turns it off. AC #5's tests and red drill are in #807. Still to come: NACK and RTX (ACs #1-#3) in the next PR, and the live checks (ACs #4, #6-#8) after it.

AC #5 stays open until the RTX PR: its retransmissions-first lane in the pacer comes with RTX.

Burst allowance (#807, 2026-12-21): spreading every keyframe cost receivers ~34 ms of jitter buffer on a clean link (Chrome 42 ms against main's 8), so the pacer sends up to 40 ms ahead at its rate, never less than 20 kB, as libwebrtc's burst interval does; ordinary frames and 640x360 keyframes go out whole, only what a larger keyframe has beyond 20 kB is spread. Gate added by the coordinator: on a clean link #807's receiver jitter buffer must be within a few ms of main's.

Built so far (#818): NACK and RTX on top of #807. Each sending line keeps a second of its packets once RTX is negotiated and answers a generic NACK on its RTX stream (rtx.rs), within a quarter of the line's rate, through the pacer ahead of media (AC #5's retransmission lane); SDP offers and answers RTX with generic NACK, the RTX SSRC in the range and an FID group; OST_VIDEO_RTX=0 turns it off; OST_TEST_VIDEO_SEND=WxH@FPS in test builds. ACs #1-#3 and #5 done with tests and red drills.

AC #3 as built: NACKed, resent, missing and held packets are logged every 10 s ("video packets retransmitted (10 s)"); Call health counts retransmitted packets in the send bitrate and packet count, as WebRTC's bytesSent does. Teams' pane has no NACK row of its own, so none was added.

Live, 2026-12-21 06:13-06:51 UTC (testpc1 egress netem loss 1% rate 6Mbit limit 12, 1.5 % of OST's packets dropped; Teams desktop on testpc2 calling OST; main 0ec2a6587 for every build): keyframe requests per ~3.5 min leg, main 141/139/131, main+#807 137/134/141, main+#652+TASK-0921 1/1 (the start request only; NACKs 108/108 and 101/101 answered on RTX, none missing or held), the same build with OST_VIDEO_RTX=0 OST_VIDEO_PACING=0 97/90 (AC #6's red drill). #652's gate met: 2 requests against main's 411, inbound loss in the same range. The size-or-rate comparison (the former AC #7) moved to the keyframe-interval task's live check, as the coordinator decided. AC #4: requests drop to rare with NACKs answered by RTX (done under controlled loss); its clean-link part is the 07:00 UTC Teams web run.

AC #4 clean-link part, 2026-12-21 09:30 UTC (OST calling Teams web on winpc, wired, 2 legs each): main 640x360@15, main+#652+TASK-0921 1280x720@30 with RTX and pacing on, and the same with both off; 0 freezes, 0 keyframe requests, 0 lost, PLIs or NACKs, and an 8 ms jitter-buffer mean in every leg. No regression on a clean link.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now repairs a lost video packet the way Teams does, instead of a keyframe per loss, and spreads large keyframes so Wi-Fi drops them less.

- Pacing (#807): the camera and the shared screen pace their packets at 2.5x the target bitrate, as libwebrtc does, with its burst allowance (40 ms ahead, at least 20 kB): ordinary frames and 640x360 keyframes go out whole, only what a larger keyframe has beyond 20 kB is spread. Each keyframe's queueing delay is logged. OST_VIDEO_PACING=0 turns it off.
- NACK + RTX (#818): each sending line keeps about a second of its packets once RTX is negotiated and answers generic NACKs on its RTX stream (RFC 4588), within a quarter of its rate, ahead of new media. SDP offers and answers RTX with generic NACK, the RTX SSRC in x-ssrc-range and an FID group, reconciled on every re-offer. OST_VIDEO_RTX=0 turns it off.

Live (2026-12-21, Teams desktop and Teams web, one main snapshot): under 1.5 % egress loss, keyframe requests per 3.5 min leg fell from ~137 (main) to 1 (the start request), every NACK answered by RTX; with RTX and pacing off the same build got 97/90 again. On a clean wired link, no change in freezes, requests or jitter buffer (8 ms) against main.

Follow-ups: the size-or-rate comparison moved to the keyframe-interval task; receiver reports have a task of their own.
<!-- SECTION:FINAL_SUMMARY:END -->
