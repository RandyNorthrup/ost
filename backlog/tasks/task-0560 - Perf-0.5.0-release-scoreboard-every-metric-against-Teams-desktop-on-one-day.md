---
id: TASK-0560
title: 'Perf: 0.5.0 release scoreboard, every metric against Teams desktop on one day'
status: Done
assignee:
  - '@scoreboard'
created_date: '2026-12-05T18:04:00Z'
updated_date: '2026-12-06T04:30:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy's 0.5.0 gate: every metric in docs/perf/benchmarks.md's Scoreboard measured again on one day, OST (main, release + test-harness, linuxlt) against Teams desktop 26334 (testpc1), at load-checked medians. RAM reported as working set and committed memory side by side (and OST's PSS). Any speed metric OST loses gets its own fix PR and a rerun.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every Scoreboard metric has an OST and a Teams desktop cell from the same day, with date, n, median, p90, load and build commit
- [x] #2 RAM rows give working set, private working set and committed memory for both clients, and OST's PSS, each with its unit
- [x] #3 Download size gives the .deb and the AppImage against Teams' installer
- [x] #4 Raw runs in docs/perf/results/2026-12-05-release/
- [x] #5 Where OST wins and Where OST loses and why are updated from the new table
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Release + test-harness build of main on testpc2 (off the timing machines); Teams desktop WebView2 debugging on testpc1
2. Hold bench.lock only while timing; check load before every run
3. Teams startup cold/warm, OST warm, Teams ram20, OST cold suite, Teams metrics, joins on the same meeting, OST send/ram20, Teams call CPU, idle (both), receive (3 shared sessions), sizes from the reproducible-build run
4. Any speed loss: profile, fix in its own PR, A/B, rerun on main after merge
5. release_table.py and the doc section; raw runs in docs/perf/results/2026-12-05-release/
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Runs 18:18-22:02 UTC on 2026-12-05 (bench.lock 18:18-18:43 and 18:47-22:02). OST main 6685bdc4 (release + test-harness, built on testpc2), profile spatest; Teams desktop 26334.1702.5446.5646 on testpc1. linuxlt load <= 0.39, testpc1 CPU <= 7.0% for every scoreboard run.
- Saturday: both clients' work week is Mon-Fri, so "OST perf meeting" for calendar_week was put on Fri 4 Dec 20:00 UTC (two Saturday copies the harness made were deleted). Teams' join needs a meeting that is on now (search card Join), so both clients joined a second one, 19:37-22:09 UTC.
- One speed loss: open_thread 527 vs 398 ms. Fixed by #260 (TASK-0561), merged 21:45 UTC; main 42cf9547: 221 ms.
- receive_latency: OST faster on 15 of 18 pings (median 162 ms); the laptop-linuxlt clock offset moved 95-232 ms within sessions (morning: 2 ms), half of which is each session's error bound; every OST win exceeds it.
- RAM (Randy: report, doesn't block): idle OST loses on working set (652/549 MB vs 398/264 MB), wins on committed (382 vs 1694 MB); after 20 chats OST wins in every unit. RAM after 20 chats rose from 584 MB (morning) to 818 MB PSS; noted on TASK-0492.
- Harness: ost_bench.py records rss/private/committed/pss on RAM lines; teams_desktop.sh records Teams' working set; release_table.py makes the table with load ranges and the RAM units table.
- Cleanup: 18 pings deleted as OST Test 2; send_delivered test messages deleted by the harness; the meetings, the OST perf 300 folder and the virtual mic are removed at the end (see final summary).

- Codex (#261): Anonymous + Swap is touched memory, not committed; Windows' private bytes include committed pages never touched. ost_bench.py now records committed as the size of accountable mappings (VmFlags ac) and anonymous separately; README and mem_breakdown.py corrected. Memory batch on main 42cf9547, 22:20-23:29 UTC, load 0.00-0.25, n=5 each: idle committed 624 MB (380 touched) vs Teams 1694 MB; after 20 chats 884 MB vs 1879 MB; PSS matches the first batch (564/826 vs 565/818). The first batch's field was renamed from committed to anon in its raw files.

- Codex (#261, second finding): MAP_NORESERVE mappings aren't accountable, so their touched pages were missing from the accountable size. ost_bench.py's committed is now accountable mappings + touched pages of non-accountable private mappings, with accountable recorded separately. The memory batch (taken before) recorded accountable only, renamed in its raw files; the doc gives committed as bounds: idle 624-1004 MB, after 20 chats 884-1526 MB, both under Teams' 1694 / 1879 MB at the upper bound.

- Follow-up (2026-12-06, coordinator): committed memory as point figures. ost_bench.py's final count on main f3636a19, 02:35-04:03 UTC, linuxlt load 0.00-0.36, n=5 each: idle committed 655 MB (654-661; accountable 624, touched MAP_NORESERVE ~31 MB), after 20 chats 916 MB (896-943). Teams' figures unchanged (1694 / 1879 MB private bytes). Raw: ost-mem2-*.jsonl.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The 0.5.0 release scoreboard: every metric measured again on 2026-12-05, OST (main 6685bdc4, release + test-harness, linuxlt) against Teams desktop 26334 (testpc1), on quiet machines (linuxlt load <= 0.39, testpc1 CPU <= 7.0%).

Result:
- OST wins every speed metric. open_thread was the only loss (527 vs 398 ms); #260 (TASK-0561) fixed it and main 42cf9547 measures 221 ms.
- RAM, in every unit: at idle OST loses on working set (652 MB resident / 549 MB private against Teams' trimmed 398 / 264 MB) and wins on committed memory (624-1004 vs 1694 MB: accountable mappings, plus at most all touched anonymous memory, after Codex's findings); after 20 chats it wins in every unit.
- Sizes: .deb 46 MB download / 179 MB installed, AppImage 245 MB, against Teams' 274 MB installer and 372 MB installed.

Changes:
- docs/perf/benchmarks.md: "Release scoreboard (0.5.0)" with the full table, the RAM units table, per-ping receive results and the open_thread fix; "Where OST wins" and "Where OST loses and why" rewritten from it.
- docs/perf/results/2026-12-05-release/: every raw run, tagged with its build.
- tools/perf: ost_bench.py records rss/private/committed/pss on RAM lines, teams_desktop.sh records Teams' working set, release_table.py builds the table; README.
- LoopCard.qml: a comment no longer claims an unverified Teams behaviour.

Cleanup: pings and send tests deleted; both OST perf meetings deleted and their chats hidden; the OST perf 300 folder deleted and purged; Teams' DevTools port removed; the virtual mic unloaded.
<!-- SECTION:FINAL_SUMMARY:END -->
