---
id: TASK-0489
title: >-
  Review fixes Q16: GUI-thread call_slot (no block_on on the Qt thread), shorter
  lock scopes, callTag parsed once
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T11:50:00Z'
labels:
  - perf
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review findings perf B2 and L4 (C-1) plus Q5's leftover. B2: the GUI thread took the global call_slot() tokio Mutex with runtime().block_on at 11 sites (backend.rs, content_share.rs, other_device.rs), freezing the UI while an in-flight HTTP request held the lock. L4: background tasks hold call_slot() across network awaits at ~50 scopes. Q5 (#176): on_call_event parses callTag six times.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No GUI-thread code path takes call_slot(): call ids, thread and preheat/ringing facts the QML needs are mirrored on BackendRust via qt.queue
- [ ] #2 Taking call_slot() on the Qt thread logs a warning (harness check), with a unit test
- [ ] #3 Lock scopes no longer await work that doesn't need the call (CallAuth::load, TeamsClient::new, chat creation, consult/kept hang-ups); the rest is listed in a follow-up task
- [ ] #4 on_call_event parses callTag once
- [ ] #5 Live 1:1 call and test meeting on linuxlt: share start/stop, hold/resume, roster, lobby, other-device banner; GUI stall measured before/after
<!-- AC:END -->
