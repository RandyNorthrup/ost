---
id: TASK-1258
title: Agree to a meeting's recording before joining, as Teams' pre-join does
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T03:09:00Z'
labels:
  - calling
  - feature
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a meeting needs everyone's agreement to its recording or transcript, Teams' pre-join screen lets you agree before you join, so you join with your mic and camera ready. OST's pre-join has no way to agree yet: you agree only after joining, when you unmute, turn on your camera or share. Measured 2026-12-26: a person waiting in a meeting's lobby while a transcript ran already had the meeting's consent details in OST (consent enabled and required in every read over 4 minutes), and OST showed nothing until they were let in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's pre-join offers the agreement when the meeting needs it, worded and placed as Teams' pre-join, and joining with it agreed opens the mic and camera as chosen
- [ ] #2 Joining without agreeing keeps the mic, camera and sharing off until the agreement, as now
- [ ] #3 A test covers both ways; the pre-join is compared with Teams' on a meeting that needs agreement
<!-- AC:END -->
