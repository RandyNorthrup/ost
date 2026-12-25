---
id: TASK-1145
title: 'Calls: a breakout room''s thread type in the call title has a source or goes'
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-25T12:10:00Z'
updated_date: '2026-12-25T22:32:00Z'
labels:
  - calls
  - cleanup
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The call title's conversation kind treats a threadType of "breakoutroom" or "breakout" as a breakout room. Nothing captured and nothing in Teams' code shows that value: a breakout room's chat is a meeting thread (19:meeting_..., threadType meeting), and Teams knows a room by the meeting's scenario or its breakout room details, not by the thread type.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Either a capture (Teams Rooms or a breakout room) shows the server giving that thread type, named in the code, or the arm and its use in the call title are removed
- [ ] #2 The call title's tests cover the kept or the removed case
<!-- AC:END -->
