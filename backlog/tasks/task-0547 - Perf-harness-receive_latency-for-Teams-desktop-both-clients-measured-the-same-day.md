---
id: TASK-0547
title: >-
  Perf harness: receive_latency for Teams desktop, both clients measured the
  same day
status: Done
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:25:00Z'
updated_date: '2026-12-05T09:24:00Z'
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
- [x] #1 teams_cdp.mjs times when each pinged message is shown in Teams desktop's open chat, corrected for the sender's clock offset
- [x] #2 OST's receive step times the message to its first presented frame, without parsing the whole chat every 10 ms
- [x] #3 tools/perf/README.md and benchmarks.md say how to run both sides and how the offset is measured
- [x] #4 OST receive_latency measured before and after TASK-0546 (pushed messages shown from the push)
- [x] #5 OST and Teams desktop receive_latency measured the same day (5+ pings each, load recorded), in benchmarks.md's 2026-12-05 rerun table
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. teams_cdp.mjs receive: open the group chat, time each ping's message node + one frame, put the page's and the sender's clocks on the laptop's by round trips.
2. PerfTest receive: one parse per timeline change, timed to the next presented frame; only the pings in receive_ids.
3. One sender (ping.sh on linuxlt as OST Test 2) for OST on linuxlt and Teams desktop on testpc1 at once.
4. Measure OST before and after TASK-0546 with Teams alongside; document.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- teams_cdp.mjs `receive` (teams_desktop.sh `receive [secs]`): watches the open chat's message nodes for "OST perf ping <ms>", timed when one appears and after the next frame. The page's clock and the sender's (an ssh session on linuxlt printing its epoch ms) are put on the laptop's clock with 15 round trips before and after (shortest sample). On 2026-12-05 the round trips were 2-3 ms, the drift at most 2 ms, and testpc1's clock was 1.16 s behind.
- PerfTest `receive`: checks on each messagesJson change instead of parsing every 10 ms, and logs the latency at the next presented frame (`model` = in the timeline). `receive_ids` now lists only the pings, not every message in the chat; the old list would have deleted others' messages if passed to --delete-test-messages.
- Measured (docs/perf/results/2026-12-05): OST before 1.96 s (n=18); OST after (#252) 1.51 s (n=12); Teams desktop 1.56 s on the same 12 pings (1.61 s over 18). Same pings: before, OST slower on 6/6 (median +0.52 s); after, OST faster on 10/12 (median -268 ms). After the service stored a message: OST 0.13 s, Teams 0.41 s, OST before 1.11 s.
- Load: linuxlt 0.00-0.45. testpc1 stayed at 17.5-22% CPU all day: two sshd processes each used a whole thread for days. They weren't ours, so the Teams runs were forced (†).

- A sixth session with #252's final commit (16a8007d), at linuxlt load 1.44: OST faster on 5 of 6 pings. The after column now pools its 3 sessions (18 pings) against Teams' same 18 pings: OST 1.25 s, Teams 1.44 s, OST faster on 15 of 18 (median -268 ms). Teams' 6 pings from the before session are in their own file, so summarize.py compares the same pings.

- Codex review (b64c0bb0), fixed in f82ee994: no receive number when no frame was presented; the sender's clock session fails a request when it ends or after 10 s instead of hanging.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Both clients' receive_latency is now measured on the same messages at once, and OST wins after TASK-0546.

Changes:
- tools/perf/teams_cdp.mjs `receive` and teams_desktop.sh `receive`: Teams desktop's side. The page's clock and the sender's are corrected to one clock by measured offsets, with the error and drift in each result's note.
- PerfTest.qml `receive`: timed to the first frame that shows the ping, with one parse per timeline change; `receive_ids` lists only the pings.
- README and benchmarks.md: how to run both receivers with one sender, the metric's definition, the 2026-12-05 rerun and the analysis ("now won").

Results (2026-12-05, docs/perf/results/2026-12-05):
- OST before #252: 1.96 s (n=18). On the 6 pings Teams shared, OST was slower on all 6.
- OST after #252: 1.25 s, against Teams desktop's 1.44 s on the same 18 pings. OST was faster on 15 of them, by a median 268 ms.
- After the service stored a message: OST 0.15 s, Teams 0.41 s.
- Teams' cells are loaded (†): testpc1 was at 17–22% CPU from two stray sshd processes.
<!-- SECTION:FINAL_SUMMARY:END -->
