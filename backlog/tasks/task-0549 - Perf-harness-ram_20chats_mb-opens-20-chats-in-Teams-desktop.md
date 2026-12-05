---
id: TASK-0549
title: 'Perf harness: ram_20chats_mb opens 20 chats in Teams desktop'
status: Done
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:26:00Z'
updated_date: '2026-12-05T09:24:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop's open20 (tools/perf/teams_cdp.mjs) found only 18 chats that showed messages for ost-test1, so ram_20chats_mb wasn't re-measured for Teams (TASK-0492 compares against the baseline's number). Make the script open 20 chats, giving ost-test1 enough chats if needed, created only between test accounts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 ost-test1 has at least 20 chats with messages, every new one only between test accounts
- [x] #2 teams_cdp.mjs open20 opens 20 chats that show their messages on Teams desktop, and OST's chats20 opens the same number
- [x] #3 ram_20chats_mb measured for Teams desktop and OST the same day (load recorded) and the scoreboard updated
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find why open20 stopped at 18: scan every chat row in Teams desktop for messages shown.
2. Make chats with messages between test accounts only (PerfTest seedchats).
3. Both clients open the same 20 chats by id (targets.json chats20).
4. Measure both, fresh launches; document.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams desktop showed 46 chat rows for ost-test1 after See more. Only 10 of them showed message nodes within 10 s; most are meeting chats with no messages.
- New PerfTest step `seedchats` (be.createGroupChat) made `OST perf chat 1`..`18`: group chats with OST Test 2 and OST Test 3, one message each.
- targets.json `chats20`: the 1:1 with OST Test 2, OST group test and the 18 perf chats, by id. Not the 1:1 with OST Test 3, which is Teams' neutral chat and already open before the first. open20 finds each row by its `title-chat-list-item_<id>`; PerfTest chats20 takes `--perf-chats20`. Teams opened 20 of 20, OST 20 of 20.
- teams_desktop.sh ram20 `FRESH=1` restarts Teams before each pass (90 s to settle), as each OST run is a launch.
- Measured 2026-12-05: OST 584 MB PSS (n=5, load 0.00-0.08); Teams desktop 1579 MB private working set (n=5 fresh; private bytes 1767-1942 MB; forced at 17.7% CPU). Passes repeated in one long-running Teams session gave 1423-1707 MB, growing.

- Codex review (b64c0bb0), fixed in f82ee994: open20 scrolls the virtualized chat list to each configured id (`__ost.findChatId`) before skipping it; checked live (21 rows rendered at first, 20 of 20 opened).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
ram_20chats_mb now opens the same 20 chats on both clients, and Teams desktop opens all 20.

- Cause: ost-test1's list has 46 chats, but most are meeting chats with no messages, so Teams' open20 found too few that showed messages.
- Fix: 18 group chats between test accounts only (`OST perf chat 1`..`18`: ost-test1, OST Test 2, OST Test 3), made by the new PerfTest step `seedchats`. targets.json `chats20` lists the 20 chat ids both clients open (teams_cdp.mjs open20 by row id, PerfTest `--perf-chats20`). teams_desktop.sh ram20 gained `FRESH=1`.
- 2026-12-05: OST 584 MB against Teams desktop 1579 MB (fresh start each, n=5 †).
<!-- SECTION:FINAL_SUMMARY:END -->
