---
id: TASK-0907
title: 'The open chat doesn''t poll read horizons: read receipts come from the push'
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-19T09:58:00Z'
updated_date: '2026-12-19T09:59:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - desktop/qml/Main.qml
  - desktop/src/backend_chat.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's AC run (2026-12-19 09:25 UTC, OST Test 2 on testpc2, main 827168e43 with #740 and #764): in ten idle minutes with a chat open OST read GET /v1/threads/{id}/consumptionhorizons 30 times, one every 20 s; Teams 26334 made no request at all. Main.qml re-checks the open chat's read horizons every 20 s while your newest message there is unseen (and in your own notes chat it never is). Since #726 the open chat applies read receipts from the push (MemberConsumptionHorizonUpdate) without reading them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With a chat open and nothing happening, OST sends no read-horizon request; Seen still changes when the other person reads (from the push)
- [x] #2 Nothing can read the open chat's read horizons on a timer: the 20 s refresh and its invokable are gone (the open's read and the push only)
<!-- AC:END -->
