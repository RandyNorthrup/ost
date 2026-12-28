---
id: TASK-1286
title: >-
  Calls: an older meeting timer or notes state that comes late doesn't replace a
  newer one
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T06:01:00Z'
updated_date: '2026-12-28T01:27:00Z'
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
- [x] #1 What Teams' web client does with a state whose sequenceNumber is lower than the one it has is read in its code for the timer, the notes and the live event's phase, and noted here
- [x] #2 OST does the same for each of the three, with a unit test each: newer, same and older number, and a state without one
- [x] #3 A meeting whose numbers start again (a new conversation of the same meeting) still takes its first states, unit-tested
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27 (finisher), #1 read in Teams' web client 26334: a conversation update carries its own sequenceNumber (none counts as -1), and one lower than the newest the call has had is left out whole: links, meeting details with the live event's phase and the notes, the meeting states with the timer. The answer to the start or join goes through the same rule and is the first of the row. The numbers inside the states (the timer's, the notes', the live event's seqNum) are never compared; Teams only sends them back with its own change. The newest number belongs to the call object, so a meeting joined again starts anew.
- #2, #3: src/calling/update_order.rs keeps the newest number per call; on_call_event asks it before anything reads the event (tagged_call_logic::is_late_update), for the call shown, a held one, the main meeting during a breakout room, the one gone back to and the pre-join's. Newer, same, older and no number are tested for each of the three states, and each kind of call for itself.
- An untagged update is judged only for an answered call without a tag of its own and with nothing held beside it: else it isn't certain whose it is.
- What it also covers, as in Teams: the lock and the attendees' rights, the unmute link, recording consent, phone audio and the interpreter come in the same updates.
- Cloud run on Ubuntu 26.04, 27 December 2026, on main b27a89d8f with this branch and two others that touch other files: 1605 desktop, 156 ost-vfx, 5051 engine and 10 command line tests passed; clippy both ways, the QML lint and the keyboard check clean. QML tests: 252 of 254 files; the two red ones (tst_nested_taps_joins, tst_nested_taps_touch_and_list) went red on main as well when the date turned to 28 December.
- The order does get mixed up in real meetings: in the test accounts' recorded joins (OST's own logs, 22 to 27 December) number 3 came 1 to 84 ms after number 4 in 7 of 44. OST was still waiting to be let in then and reads no update before the call is up, so nothing went wrong. All 147 updates whose number the logs still show had one, so the rule for none isn't met in practice.
- An update that came before the call was up doesn't count as the newest: nothing had read it.
- Not seen in a real meeting: an older one arriving after the call was up.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An older conversation update that arrives after a newer one is left out whole, as in Teams' web client: OST keeps the newest sequence number per call (src/calling/update_order.rs) and asks it before anything reads the update, for the call shown, a held one, the main meeting during a breakout room and the pre-join's. Unit tests for the timer, the notes and the live event's phase with a newer, the same, an older and no number, and for a meeting joined again. Not seen live: an older update while the call is up.
<!-- SECTION:FINAL_SUMMARY:END -->
