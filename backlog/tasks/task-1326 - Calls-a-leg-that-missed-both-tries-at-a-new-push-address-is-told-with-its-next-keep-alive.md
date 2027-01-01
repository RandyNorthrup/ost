---
id: TASK-1326
title: >-
  Calls: a leg that missed both tries at a new push address is told with its
  next keep-alive
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-27T17:12:00Z'
updated_date: '2026-12-28T08:41:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When OST's push address changes, a call's leg is told with one request and one retry 3 s later (TASK-1042). If both fail, the leg keeps sending the call's own updates (its end, a hold, a re-offer) to the old address until the address changes again: its keep-alive is empty. Teams 26334 does the same. OST can do better at no cost: while the leg hasn't taken the newest address, its keep-alive carries the callbacks there instead of nothing. (A conversation's keep-alive is the whole request already, so it makes up for a missed move by itself, TASK-1043; but who joined or left in between isn't read again then, as it is after a move that worked: the list stays wrong for them until their next change. 0.6.9 has no such keep-alive: there the pushes stay away after a missed move.) Found while reading TASK-1042's code; how often it happens isn't measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 While a leg hasn't taken the newest push address it was asked for, its next keep-alive sends the callbacks at that address; once that is answered, the keep-alives are empty again
- [x] #2 An address that changed again meanwhile is never sent, and nothing goes once the call ended
- [x] #3 Tests on a paused clock and against the mock server, each red in its drill
- [x] #4 After a conversation's keep-alive made good a missed move, the participant list is read once, as after a move that worked
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The leg remembers the address it was last asked for and the one it took; its keep-alive's body is worked out as it goes: empty, or the callbacks at the missed address.
2. The answer to that keep-alive counts as the move. An address OST has left, or a call that ended, sends nothing.
3. A conversation's keep-alive that made good a missed move is told to the app, which reads the participants and the recorder's state for the call shown.
4. Tests on a paused clock and against the test server, a fault for each rule.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
src/calling/call_links.rs: while a leg hasn't taken the newest address and OST is still there (is_live: the same session and endpoint id), its keep-alive names the callbacks there; Teams 26334 sends an empty one. A conversation's keep-alive was the whole request already; made_good() now tells the app when it was the first the service answered at that address (LinksUpdate::first_answered), and the call shown catches up as after a move that worked. A held call only takes the state in: its list is read when it is taken back.
Evidence, 2026-12-28 (cloud machine, on main a08a08e36): the engine's 1757 calling tests, the desktop's 1756, the links' tests five times over.
- #1: a_leg_that_missed_a_new_address_is_told_with_its_keep_alive, the_next_leg_is_told_what_the_last_one_missed.
- #2: a_missed_address_that_changed_again_is_never_named: no push channel, another session, another endpoint id, and the call's end.
- #3: ten faults for this task, in three builds: exactly the tests named for them beforehand were red, at the assertion named.
- #4: the_conversations_keep_alive_is_the_whole_request (told once), the_call_shown_catches_up_once_its_conversation_moved, the_app_follows_moves_and_those_made_good (by the source: the app's start can't run in a test).
Not seen live, and how often both tries fail isn't measured.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A leg that missed both tries at a new push address is told it with its next keep-alive, and a conversation whose keep-alive made good a missed move has its participants read once.
<!-- SECTION:FINAL_SUMMARY:END -->
