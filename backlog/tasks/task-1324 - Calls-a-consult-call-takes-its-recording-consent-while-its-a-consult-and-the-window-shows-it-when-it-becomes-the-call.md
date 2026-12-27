---
id: TASK-1324
title: >-
  Calls: a consult call takes its recording consent while it's a consult, and
  the window shows it when it becomes the call
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-27T16:57:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While a call is a consult (a second call placed to ask someone before a transfer), OST drops every event of that call before its recording consent is read: on_call_event in desktop/src/backend.rs returns for the consult's tag before consent_event. A recording that asks for consent and starts during the consult is then unknown to the call. Once the consult is merged, or takes over because the held call ended, the gate for the microphone, the camera and sharing stays open until that call's next update, and the window doesn't show that consent is wanted. The behaviour is older than #1139, which gives every other answered or joined call its consent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While a call is a consult, the recording consent in its conversation and roster updates is applied to that call, the gate included: its microphone, camera and share stay shut if a recording asks during the consult. A test, red on the old code
- [ ] #2 When the consult call becomes the shown call (merged, or because the held call ended), the window is told that call's own consent in the same step. A test for both ways, red on the old code
<!-- AC:END -->
