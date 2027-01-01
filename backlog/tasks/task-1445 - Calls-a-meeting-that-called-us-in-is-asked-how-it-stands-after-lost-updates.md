---
id: TASK-1445
title: 'Calls: a meeting that called us in is asked how it stands after lost updates'
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-31T21:05:00Z'
labels:
  - rust
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a meeting calls you in and you answer (TASK-1238), OST takes over whether the meeting hides attendees' names, and later changes of it, from the call's updates. After lost updates TASK-1221 counts what was said before the loss as not known and asks the meeting again, but only for a call OST joined or placed (the slot's outgoing call: queue_after_loss, meeting_state and links_answered in desktop/src/backend.rs). An answered call lies in the slot's active one (ActiveCall in src/calling/incoming.rs) and has no such state: after a loss its word on hiding names stays as last known, and nobody asks. If the lost update was the one that turned name hiding on, the names stay visible until the next update that says so. Found by reading the code while TASK-1221 was rebased, not seen live. Main only: no release hides names yet. To be done after TASK-1221 is on main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After Lagged or MessageLoss during an answered meeting, its word on hiding names and your role count as in a joined one (AfterLoss): what allows names, said before the loss, waits for a word from after it, and without an answer the strict side is taken
- [ ] #2 The meeting is asked over the answered call's own conversation link, with the same waits and one question at a time as for a joined call; its answer, and that of any other request of the call to its conversation, is read for its state
- [ ] #3 An answered 1:1 or group call that isn't a meeting is not asked and shows names as before
- [ ] #4 Tests for a loss in an answered meeting after 'doesn't hide' and after 'you're presenter', each red in a drill
<!-- AC:END -->
