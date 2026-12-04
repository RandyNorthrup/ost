---
id: TASK-0497
title: 'Perf: beat Teams on starting a 1:1 call (connect time) and call CPU'
status: In Progress
assignee:
  - '@perf-calls'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-04T23:10:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: call_connect 15.0 s to the echo bot (loaded), call_cpu_pct 31.5%. Teams desktop: 6.1 s, 26.4%; Teams web clean 9.3 s.

Evidence (teams_cli::calling=info, 12:03 UTC run): POST epconv 31.79 -> 201 at 32.52; the echo-bot invite POST is sent at 32.52; the callAcceptance event arrives through the push channel at 32.92; the invite's HTTP response (202 Accepted) comes only at 41.06, and only then does OST log 'call placed; waiting for the answer' and 'callee answered' 5 ms later. OST waits 8.1 s on the invite's HTTP response although the call was accepted 0.4 s after the invite: act on callAcceptance as it arrives. #178 TASK-0473 (call lifecycle) touches this path.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 call_connect median below Teams desktop's on the same day's scoreboard
- [ ] #2 Call setup goes on when callAcceptance arrives, without waiting for the invite's HTTP response
- [ ] #3 call_cpu_pct median at or below Teams desktop's
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Timeline a before run (teams_cli::calling=info) to find every serial wait between the call button and connected.
2. Echo invite: send it without awaiting; race its failure against callAcceptance; log a late answer.
3. Take the other serial steps off the path: acceptance ack alongside media start, mic and speaker opened together, ICE stops waiting once the best path answered, participants after connected, echo-chat lookup alongside the preparation.
4. Shared token-safe client for the calling code's plain reqwest clients (#223 review).
5. Same-day A/B on linuxlt (before and after alternating) against Teams desktop 26334 on testpc1; camera-less on both sides.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-04 before timeline (main 333457b6, release harness, linuxlt): button +0.17 s echo-chat GET, +0.41 epconv POST, +1.22 201 and invite POST, +1.78 callAcceptance through the push channel, +10.04 invite 202 (8.3 s idle), +10.05-10.40 acknowledgement POST, +10.40-10.51 mic then speaker opened, +10.61 ICE path answered, +11.21 ICE connected (flat 600 ms wait for a better path), +11.50 DTLS, +11.72 participants POST, +11.76 connected.
- Call CPU: OST's test call turns the camera on when there is one (as Teams' does); linuxlt has one, testpc1 has none. With the camera on OST measured 20.3%, camera-less 5.7% (one run each, load 5.8-6.8). Teams desktop today, camera-less: 13.5% median. Measured camera-less on both sides from now on (OST_CAMERA_DEVICE=/dev/video99).
- Teams desktop 26334 today (testpc1, 17-20% CPU before each run): call_connect 3.02-4.86 s, median 3.20 s (n=6); call_cpu_pct median 13.5% (n=5).
<!-- SECTION:NOTES:END -->
