---
id: TASK-1410
title: The echo canceller is lost after Leave room and after a move between meetings
status: To Do
assignee: []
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
- [ ] #1 After Leave room the main meeting's microphone goes through the echo canceller, noise suppression and gain again
- [ ] #2 After a move to another meeting or room, and after being let in from the main meeting's lobby, the meeting you are in now keeps them
- [ ] #3 The last call that ends still stops them
- [ ] #4 Seen in a running call: after Leave room OST's log says the audio processing is on, or the others hear no echo
<!-- AC:END -->
