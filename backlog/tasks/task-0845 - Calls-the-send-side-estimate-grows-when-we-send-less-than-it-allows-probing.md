---
id: TASK-0845
title: 'Calls: the send-side estimate grows when we send less than it allows (probing)'
status: To Do
assignee: []
created_date: '2026-12-17T00:24:00Z'
updated_date: '2026-12-22T21:00:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live, a 1:1 call from OST to Teams on the web with transport-wide feedback (#640 with the #652 camera) kept the send-side estimate at 608 kbit/s for the whole call. Estimator::rate_control (send_bwe.rs) only raises the estimate up to 1.5 x the acked throughput + 10 kbit/s, and holds it when that cap is lower. A camera sending less than its target (simple content, or a size limited by CPU) never raises the throughput, so the estimate never grows. Video caps then follow the estimate down: the camera stayed at 640x360 and about 200 kbit/s. WebRTC avoids this by probing: an initial probe at about 3x the start rate, and probes while application-limited (ALR). Meetings use the same estimator.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When what we send stays under the estimate, the estimate still finds the uplink (probing at the start and while application-limited), as WebRTC does
- [ ] #2 Live: in a 1:1 call with transport-wide feedback on a fast link, the estimate passes 2.5 Mbit/s within 10 s, and a camera fed simple content is not held below its configured size by the estimate
- [ ] #3 Tests: an application-limited sender's estimate rises with probe feedback; probing stops at the configured maximum and on overuse
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live check 2026-12-22 20:30-20:53 UTC (testpc1 WSL OST test3 -> Teams web test1 in winpc Chrome :9563, transport-wide feedback; PipeWire ball pattern 1280x720; GitHub release test-harness builds: branch 4a41085d7 vs base main a321b77ee; results and logs in ~/.cache/ost-agents/calls/t0845live/out, est0845.py per leg):
- AC #2, fast link (F1 branch, F2 main): probe results reach 3.0-3.7 Mbit/s 3.3-3.5 s after media connects in both builds; the first estimate sample (the sampler starts at ~+9 s) is 3.59/3.73 Mbit/s, so past 2.5 Mbit/s inside 10 s on both. Main already does this.
- AC #2, size: the encoder stays 640x360 at 600 kbit/s from the first frame in every leg of both builds. The camera offers 1280x720 but its first frame is already 640x360, so that's the build's camera size cap, not the estimate: the estimate never held the size down, but 720p isn't exercised until the video agent's stack (#652 ...) is under this branch.
- 1000 kbit/s legs (L1/L4 branch, L2/L3 main): the estimate falls from ~3.7 to 1.2-1.4 Mbit/s within ~10 s of the cap, sits at 1.3-2.0 Mbit/s under it, and is back at ~3.6 within ~10 s of the cap's removal, the same in both builds. The sender is application-limited (~66 kbit/s received, 17.5 fps, unchanged by the cap), so only the probes meet the cap.
- The branch ignored 1 probe result while overusing in each of its legs (L1 +95.6 s 847 kbit/s; L4 +59.3 s 1013); the 0.13 Mbit/s single samples in L1/L4 are the call health reading between two probe results.
- Both builds briefly cut the video target 600 -> 52-84 kbit/s for 70-250 ms after a probe result under the cap (main L2 6 times, L3 1; branch L1 6, L4 4), then back to 600 with a keyframe: existing behaviour, not the branch's.

- Follow-up (coordinator 2026-12-22): the brief video target cut after a probe result under a cap is in both builds; it is a separate follow-up, not part of this task. The 720p check also stays open here until the video agent's stack is under this branch.
<!-- SECTION:NOTES:END -->
