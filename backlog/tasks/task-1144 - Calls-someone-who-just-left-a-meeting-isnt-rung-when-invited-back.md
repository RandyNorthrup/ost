---
id: TASK-1144
title: 'Calls: someone who just left a meeting isn''t rung when invited back'
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-25T12:08:00Z'
updated_date: '2026-12-25T22:32:00Z'
labels:
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while testing on 2026-12-25 (test accounts): in a meeting OST was in, the other person left, and OST invited them back three times about 75 s apart. Each invitation was accepted by the service, but Teams desktop on their side never rang: its own log shows no incoming call, and about 58 s after each invitation it ends the call it had left (the same call id) again. In an earlier run the same day, with the same OST and the same Teams version, the invitation back did ring. So the receiving Teams ties the invitation to the call it just left; what decides that is not known yet.

To check live: the same with Teams desktop inviting Teams desktop, then OST inviting, in the same meeting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Live, same meeting and accounts: whether Teams desktop inviting someone who left ~30 s earlier rings them, three times, read from their Teams log
- [ ] #2 If Teams rings them and OST doesn't, the difference in the invitation is found and fixed, with a net test; if neither rings, that is written down in the call window spec as Teams' behaviour
<!-- AC:END -->
