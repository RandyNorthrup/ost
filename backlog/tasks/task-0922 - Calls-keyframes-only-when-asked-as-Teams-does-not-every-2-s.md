---
id: TASK-0922
title: 'Calls: keyframes only when asked, as Teams does, not every 2 s'
status: To Do
assignee: []
created_date: '2026-12-20T17:19:00Z'
updated_date: '2027-01-01T06:37:00Z'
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
- [x] #4 Size or rate (from TASK-0921): on a lossy link with RTX and pacing off, 960x540 at 15 fps against 640x360 at 30 fps, two legs each (OST_TEST_VIDEO_SEND), shows which one drives the loss
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2027-01-01, #4, measured with the real program against ost-mock-services (cloud run meet1459, main d1c55af455 with the test-only stand-in for calls on top): two OSTs in a 1:1 call, a made-up picture as the camera, retransmission and pacing off on both sides, and a made-up link that only drops packets (1 % by chance, 6 Mbit/s with room for 12 packets, as TASK-0921 had it from netem).
  - 960x540 at 15 fps, twice, 150 s each: 29386 and 29387 packets sent, 1.12 % and 1.13 % lost by chance, 7.52 % and 7.08 % for want of room. The other side never had one picture: every keyframe lost a part.
  - 640x360 at 30 fps, twice, 150 s each: 24467 and 24510 packets, 1.22 % lost by chance both times, 0.28 % and 0.29 % for want of room; 19.5 and 20.3 pictures a second.
  - So the size drives the loss, not the rate: a large picture's packets leave in one burst, which the link has no room for.
  - The run's own log calls the two 960x540 legs INVALID. That guard was wrong: it took "no picture" for "the camera isn't on". The camera's picture was encoded and sent (15.0 fps in OST's log) and the packets were counted, so the legs count.
  - Limits: a made-up link without delay, and OST on both sides. A call with Teams was not part of this.
<!-- SECTION:NOTES:END -->
