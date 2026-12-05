---
id: TASK-0563
title: >-
  Q25 audit: app host trust for meeting stage frames, joined teams, chat members
  and NAA trusted origins
status: To Do
assignee: []
created_date: '2026-12-05T22:46:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Hardening from the Q25 pre-0.5.0 security re-audit: pages framed in the meeting stage under Microsoft's Whiteboard and Excel app ids, and what a framed page gets from the app host.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The meeting stage frames a shared whiteboard, annotation or Excel Live page only from those services' own hosts; any other address isn't framed
- [ ] #2 joinedTeams and getChatMembers answer only a page on the app's own valid domains (or a Microsoft-owned launch's)
- [ ] #3 manageNAATrustedOrigins is honoured only for apps Teams offers deeply nested NAA to, and only from a trusted origin; requestedTrust counts only then
- [ ] #4 Tests cover each rule and fail without the change
<!-- AC:END -->
