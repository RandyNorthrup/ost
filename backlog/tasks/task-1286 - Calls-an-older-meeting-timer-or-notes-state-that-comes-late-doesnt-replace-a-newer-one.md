---
id: TASK-1286
title: >-
  Calls: an older meeting timer or notes state that comes late doesn't replace a
  newer one
status: To Do
assignee: []
created_date: '2026-12-27T06:01:00Z'
labels: []
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Each meeting state carries a sequenceNumber. Timers::from_state with OutgoingCall::apply_timer (src/calling/meeting_timer.rs, src/calling/outgoing.rs) and Notes::apply (src/calling/meeting_notes.rs) take a state whose number is only different from the one they have, so an older one that comes after a newer one wins: a timer that was stopped would run again, or the notes' older link would come back. OST handles a call's events one after the other, so this needs the service to send or repeat them out of order (or the join's answer to be older than an update). Not seen in a real meeting yet; found by reading while on_call_event's decisions were moved into tested functions (TASK-0943). The live event's phase has a seqNum too (src/calling/live_event.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams' web client does with a state whose sequenceNumber is lower than the one it has is read in its code for the timer, the notes and the live event's phase, and noted here
- [ ] #2 OST does the same for each of the three, with a unit test each: newer, same and older number, and a state without one
- [ ] #3 A meeting whose numbers start again (a new conversation of the same meeting) still takes its first states, unit-tested
<!-- AC:END -->
