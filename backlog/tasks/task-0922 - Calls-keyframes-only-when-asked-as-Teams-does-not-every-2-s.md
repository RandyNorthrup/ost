---
id: TASK-0922
title: 'Calls: keyframes only when asked, as Teams does, not every 2 s'
status: In Progress
assignee: []
created_date: '2026-12-20T17:19:00Z'
updated_date: '2026-12-21T16:56:23Z'
labels:
  - calls
  - video
dependencies:
  - TASK-0921
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's camera and screen encoders make a keyframe every 2 s on their own (the intra period, fps * 2 frames, in webrtc_video's send loop; codec.rs says it is there so a receiver that lost packets recovers). Teams desktop makes them only when asked. Measured 2026-12-20 from OST's receive stats of Teams desktop 26334.1703's camera in 9 logged 1:1 legs (the #652 PLI bisect and its re-runs): across about 940 s of loss-free stretches, at most 12 keyframes came that didn't follow a loss in the same or the previous 5 s interval, and each of those may still be a late answer to our keyframe request; a loss-free 81 s call got none after its first 4. Every other Teams keyframe answered a loss (OST asks with a PLI when its decoder needs one). OST sent 56-70 keyframes of its own per 2.5 min leg.

Why it matters: at a fixed bitrate a keyframe costs several P-frames' bits, so a 2 s interval takes picture quality from the frames around each one, and makes a burst of packets every 2 s. On testpc2's Wi-Fi those bursts were what got lost: Teams asked for a keyframe about 0.4 s after every second one of ours (TASK-0921's analysis). With TASK-0921's pacing and retransmission in, the interval's job (recovering a receiver that lost packets) is done the way WebRTC and Teams do it: NACK and RTX first, a keyframe on request (PLI or FIR, answered in 10-35 ms today) after that.

Cases that must keep working without the interval: a meeting's new viewer (the media processor asks for a keyframe for a new subscriber, through vdclc or controlVideoStreaming), a shared screen that doesn't change (the send loop's repeat of the last picture), a peer that loses more than retransmission can repair, and any peer that never asks (if one exists: a long safety interval, chosen from measurement, not 2 s).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The camera and screen encoders make keyframes at the start, on a request (PLI, FIR, a meeting's keyframe request) and on a new encoder (size or rate change), and otherwise at most at a long safety interval chosen from measurement; tests cover no keyframe over a long stretch without a request, a request still giving one at once, and the screen's still-picture repeat
- [ ] #2 Meetings: a new viewer still gets a picture at once (the processor's keyframe request answered), checked live in a Teams meeting with a second participant joining after our camera is on
- [ ] #3 Live, Teams desktop 1:1 on testpc2 Wi-Fi: OST's keyframes per leg come down to about the requests (as Teams'), no freeze longer than with the 2 s interval, and the encoder's picture quality at the same bitrate (QP or PSNR) better than with it
- [ ] #4 Size or rate (from TASK-0921): on a lossy link with RTX and pacing off, 960x540 at 15 fps against 640x360 at 30 fps, two legs each (OST_TEST_VIDEO_SEND), shows which one drives the loss
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. First step, for 1:1 lines with RTX (TASK-0921): the encoder's own keyframe interval is 10 s instead of 2 s; meetings and lines without RTX keep 2 s.\n2. Answer a burst of keyframe requests (Teams sends about five, 200 ms apart) with one keyframe on a 1:1 line; a meeting answers every request.\n3. Tests for both; live checks (AC #2-#4) after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AC #1 done for 1:1 lines with RTX: RtpLine knows whether it resends (set when RTX is negotiated); send_loop picks the period and answers requests through KeyframeGate.
- A meeting keeps 2 s and answers every request: its processor asks once for each new viewer.
- The period is set when an encoder is made; a line that gets RTX through a later re-offer changes it at the next new encoder.
- Not done: AC #2 (live, meeting), #3 (live, Wi-Fi), #4 (size against rate); and a longer interval for meetings and lines without RTX.
<!-- SECTION:NOTES:END -->
