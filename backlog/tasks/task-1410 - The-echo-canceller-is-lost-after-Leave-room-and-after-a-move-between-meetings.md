---
id: TASK-1410
title: The echo canceller is lost after Leave room and after a move between meetings
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-28T13:25:00Z'
labels:
  - calls
  - meetings
  - audio
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call's microphone goes through the echo canceller, which also does the noise suppression and the automatic gain. There is one for all calls. Every call that starts puts a fresh one in place, and every call that ends stops it, whichever call it belongs to by then.

With two calls at once the one that ends takes it from the one that goes on:

- Leave room and Resume: the main meeting was held while you were in the breakout room. The room's call ends, the main meeting comes back without the canceller.
- A move from one meeting or room to the next, and being let in from the main meeting's lobby while still in the room: the next meeting has started already when the last one is left.

From then on the others can hear themselves through your speakers, and your room's noise, until the call ends. Only calls answered over another call (call waiting) looked after it.

Seen in the code, not in a running call. The releases since 0.6.9 at least have it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After Leave room the main meeting's microphone goes through the echo canceller, noise suppression and gain again
- [x] #2 After a move to another meeting or room, and after being let in from the main meeting's lobby, the meeting you are in now keeps them
- [x] #3 The last call that ends still stops them
- [ ] #4 Seen in a running call: after Leave room OST's log says the audio processing is on, or the others hear no echo
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Count the media sessions that run beside the shared processor (apm.rs); each session holds a share, the last one that ends stops it.
2. Tests: after Leave room, after a move, and the last one stopping it, with drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Each media session holds a share of the processing (apm::InUse). A new call still starts it afresh; the last share given back stops it. #1 to #3 are covered by tests against stand-in meetings: back_from_a_room_the_echo_canceller_runs, moved_to_another_meeting_the_echo_canceller_runs and the_last_session_that_ends_takes_the_processor. Being let in from the main meeting's lobby has no test of its own: there too the next session starts before the last one ends, and the count doesn't ask which one goes first.

#4 is open: nobody has listened to a real meeting yet. The line to look for in OST's log is "a call's media ended: audio processing", with how many sessions still run and whether it is on.

Known limit, not changed here: a breakout room or a second call that starts in TTY mode takes the processing from the call held behind it too. After a second call the held call starts it again if TTY mode is off by then (bring_back in call_waiting.rs); Leave room doesn't, so the main meeting goes on without it.
<!-- SECTION:NOTES:END -->
