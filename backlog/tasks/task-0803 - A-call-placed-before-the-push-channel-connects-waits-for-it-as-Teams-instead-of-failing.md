---
id: TASK-0803
title: >-
  A call placed before the push channel connects waits for it, as Teams, instead
  of failing
status: To Do
assignee: []
created_date: '2026-12-14T03:43:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call placed in the first seconds after OST starts, before the Trouter push channel has connected, ends at once with "group call ended: Push channel is not connected" (found by the TASK-0492 agent). Teams lets you call straight away. OST should wait for the push channel (the window showing Calling… / connecting) or connect it on demand, then place the call, and never fail it outright.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A call (1:1 or group) placed before Trouter has connected waits for the push channel and is then placed, with the call window showing its calling state meanwhile
- [ ] #2 If the push channel cannot connect within a bounded wait, the call fails with a clear message, not at once
- [ ] #3 A test places a call before Trouter connects and shows it goes through once the endpoint appears; answering an incoming call and the live roster use the same wait
- [ ] #4 Live check: OST starts and places a call at once, as Teams does
<!-- AC:END -->
