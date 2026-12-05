---
id: TASK-0549
title: 'Perf harness: ram_20chats_mb opens 20 chats in Teams desktop'
status: In Progress
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:26:00Z'
updated_date: '2026-12-05T06:26:00Z'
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
- [ ] #1 ost-test1 has at least 20 chats with messages, every new one only between test accounts
- [ ] #2 teams_cdp.mjs open20 opens 20 chats that show their messages on Teams desktop, and OST's chats20 opens the same number
- [ ] #3 ram_20chats_mb measured for Teams desktop and OST the same day (load recorded) and the scoreboard updated
<!-- AC:END -->
