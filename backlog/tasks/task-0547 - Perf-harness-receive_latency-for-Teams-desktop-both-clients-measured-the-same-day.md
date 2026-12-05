---
id: TASK-0547
title: >-
  Perf harness: receive_latency for Teams desktop, both clients measured the
  same day
status: In Progress
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:25:00Z'
updated_date: '2026-12-05T07:12:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The scoreboard's receive_latency row has one loaded OST sample and no Teams desktop number. Add a Teams desktop receive measurement to tools/perf (teams_cdp.mjs against Teams desktop 26334 on testpc1, ost-test1), with the same sender (tools/perf/ping.sh as OST Test 2) and clock-offset correction, and time OST's side to the frame that shows the message, as Teams' is.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 teams_cdp.mjs times when each pinged message is shown in Teams desktop's open chat, corrected for the sender's clock offset
- [ ] #2 OST's receive step times the message to its first presented frame, without parsing the whole chat every 10 ms
- [ ] #3 tools/perf/README.md and benchmarks.md say how to run both sides and how the offset is measured
- [ ] #4 OST and Teams desktop receive_latency measured the same day (5+ pings each, load recorded) and the scoreboard row filled
- [ ] #5 OST receive_latency measured before and after TASK-0546 (pushed messages shown from the push)
<!-- AC:END -->
