---
id: TASK-0817
title: 'Chat list: OST lists archived channels in the left rail; Teams 26334 doesn''t'
status: To Do
assignee: []
created_date: '2026-12-15T04:57:00Z'
updated_date: '2026-12-26T05:37:00Z'
labels:
  - desktop
  - chat
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live, 2026-12-15 (testpc2, OST Test 2): 'OST archived fixture' in OST Test Team, an archived channel shown for OST Test 2, isn't in Teams desktop 26334's left rail even after a Teams restart (OST Test Team lists General and the shared fixture only). OST lists it, with the Archive icon (#532). Find Teams' rule (its bundles: the left rail's channel query or hierarchy filter) and match it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An archived channel in a team that isn't archived is left out of OST's list where Teams leaves it out, by Teams' own rule named in the code
- [ ] #2 Checked live against Teams 26334 with the OST archived fixture channel
- [ ] #3 A test covers an archived and an ordinary channel
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: nothing yet. This PR files the task from the 2026-12-15 live check; the rule and the fix come in their own PR.

Backlog collection 2026-12-25 (status checked against origin/main 5a02ebc4d): stays To Do: main has only the task's own note (f533f232a), no code.

State check 2026-12-26 (shell, against origin/main babc5d5f7): no code on main yet (the line above says so: "nothing yet"); To Do stays, nothing ticked. Missing: Teams' rule, the fix, its test and the live check.
<!-- SECTION:NOTES:END -->
