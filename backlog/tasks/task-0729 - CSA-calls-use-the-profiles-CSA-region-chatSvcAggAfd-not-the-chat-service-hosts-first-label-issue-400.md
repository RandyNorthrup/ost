---
id: TASK-0729
title: >-
  CSA calls use the profile's CSA region (chatSvcAggAfd), not the chat service
  host's first label (issue #400)
status: To Do
assignee: []
created_date: '2026-12-12T03:39:00Z'
labels:
  - desktop
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #400 (an outside reporter): the sidebar's teams list gets 401. OST builds Teams' CSA base as `https://teams.microsoft.com/api/csa/{region}`, taking the region from the first label of the chat service host. On the reporter's tenant the chat service is `se.…`, so OST calls `/api/csa/se`, but the profile advertises `/api/csa/emea` (region_gtms `chatSvcAggAfd`).

The same derivation is copied six times:
- teams.rs: list_teams_csa, team_tags and csa();
- folders.rs and discover.rs: base;
- chat.rs: call_history_service.

Fix: one CSA base helper that uses region_endpoint("chatSvcAggAfd") when the profile has it and falls back to today's derivation, with all six copies replaced.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every CSA call (teams list, tags, CSA base, folders, Discover, call history) uses one CSA base: the profile's chatSvcAggAfd when it has one, else the region from the chat service host as before
- [ ] #2 A test where the two differ (chat service se, chatSvcAggAfd emea) shows the CSA calls going to /api/csa/emea
<!-- AC:END -->
