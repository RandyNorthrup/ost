---
id: TASK-0497
title: 'Perf: beat Teams on starting a 1:1 call (connect time) and call CPU'
status: In Progress
assignee:
  - '@perf-calls'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-04T22:00:00Z'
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
