---
id: TASK-1321
title: >-
  A meeting's recording consent changes while you're in its breakout room or
  waiting in its lobby: OST doesn't ask when you're back
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-27T16:43:00Z'
updated_date: '2026-12-28T09:53:00Z'
labels:
  - calling
  - meetings
  - privacy
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code on 2026-12-27, on main (5f06a6dae) and in 0.6.9; not run. Two places take some of the main meeting's updates while you are away from it, but not a change of its recording consent (on_call_event, desktop/src/backend.rs):

- Breakout room: the main meeting is held while you are in one of its rooms. OST takes its end and its rooms then, on main also its capability and its compliance recorders (the block "The held main meeting's events", main line 14418, 0.6.9 line 11780).
- Lobby: going back from a room, you can be held in the main meeting's lobby. The call that waits there takes its links, its end and the admission, on main also a recorder (the block "The main meeting we're going back to, held in its lobby", main line 14344, 0.6.9 line 11712).

If the recording starts asking for consent in that time, OST doesn't know it when you are back, and your microphone can be on without your agreement.

Beside this: the recording consent of answered calls is #1139. The consent events of a consult call are a follow-up of their own, not part of this.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A consent change of the held main meeting while you are in a breakout room is kept with that meeting: back in it, the microphone stays shut, camera and sharing stay off, and OST asks
- [ ] #2 The same for a change that comes while you wait in the main meeting's lobby, coming from a room
- [ ] #3 A change that takes the consent away again in that time is kept too: the newest one counts
- [ ] #4 Each case has a test that is red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28: shipped in 0.6.11 (a8b0378f3 and bf40b94ad on its tag). The port to main is under way; nothing is ticked before it is there. The release also covers two cases that aren't in the criteria: a call you placed that is still ringing (a video call too), and a call being transferred.

How it was checked (2026-12-27, on 0.6.x's code, together with the fix for a consult call's consent): 29 tests passed, clippy clean, 15 of 15 drills red at their own assertions. The four source tests are red on the code before the fix.
- Tests and drills only, no live call.

2026-12-28: 0.6.12 is out. Since then a Yes to a recording counts only for the call it was given in; main has that since #1139.
- Limits of the tests above: the flag test's first call is an answered one. It checks that nothing holds the next click back and sets the flag itself. Hold together with a consent request was read, not tested.
<!-- SECTION:NOTES:END -->
