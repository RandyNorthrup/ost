---
id: TASK-0845
title: 'Calls: the send-side estimate grows when we send less than it allows (probing)'
status: To Do
assignee: []
created_date: '2026-12-17T00:24:00Z'
updated_date: '2026-12-17T00:26:00Z'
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
