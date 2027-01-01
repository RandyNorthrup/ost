---
id: TASK-1428
title: >-
  Calls: the log's "call audio" line says the same for an answered call as for a
  placed one
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-31T09:08:00Z'
labels:
  - desktop
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST writes a line "call audio" to its log every few seconds of a call (desktop/src/backend.rs). For a call you placed or a meeting you joined it has the packets sent and received, whether you're muted, the bytes of sound sent, the microphone's level and the loudest sound played. For a call you answered it has only the packets and whether you're muted.

So a log from an answered call can't tell "OST sent silence" from "OST sent sound": packets go out in both cases. Whoever looks into "they couldn't hear me" has to ask for a second log from a call placed the other way round, and our own tests of answered calls have to record the other side to know.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The line of an answered call has the same fields as that of a placed one, the bytes of sound sent among them
- [ ] #2 One function writes both, so a field added later is in both
- [ ] #3 Read in a real answered call: while muted the bytes per packet are those of silence, unmuted and speaking they are higher
<!-- AC:END -->
