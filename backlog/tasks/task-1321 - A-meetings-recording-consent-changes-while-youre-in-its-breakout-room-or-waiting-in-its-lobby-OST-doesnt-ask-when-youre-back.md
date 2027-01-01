---
id: TASK-1321
title: >-
  A meeting's recording consent changes while you're in its breakout room or
  waiting in its lobby: OST doesn't ask when you're back
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-27T16:43:00Z'
updated_date: '2027-01-01T04:45:00Z'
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
- [x] #1 A consent change of the held main meeting while you are in a breakout room is kept with that meeting: back in it, the microphone stays shut, camera and sharing stay off, and OST asks
- [x] #2 The same for a change that comes while you wait in the main meeting's lobby, coming from a room
- [x] #3 A change that takes the consent away again in that time is kept too: the newest one counts
- [x] #4 Each case has a test that is red without the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Every update of a call that isn't shown goes to that call (consent_elsewhere). 2. What comes while a call stands in no slot is kept and taken as it is stored (adopt_early_consent_placed). 3. Tests for each place, both ways, and a fault for each.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28: shipped in 0.6.11 (a8b0378f3 and bf40b94ad on its tag). The port to main is under way; nothing is ticked before it is there. The release also covers two cases that aren't in the criteria: a call you placed that is still ringing (a video call too), and a call being transferred.

How it was checked (2026-12-27, on 0.6.x's code, together with the fix for a consult call's consent): 29 tests passed, clippy clean, 15 of 15 drills red at their own assertions. The four source tests are red on the code before the fix.
- Tests and drills only, no live call.

2026-12-28: 0.6.12 is out. Since then a Yes to a recording counts only for the call it was given in; main has that since #1139.
- Limits of the tests above: the flag test's first call is an answered one. It checks that nothing holds the next click back and sets the flag itself. Hold together with a consent request was read, not tested.

On main with #1258 (2026-12-28), the port of 0.6.11's commits on top of #1139. A change of a call that isn't shown goes to that call (consent_elsewhere, desktop/src/backend.rs): the held main meeting, the one waiting in its lobby, one being moved out of, a preheated one and a consult. Its microphone is shut there with the change. What comes while a call stands in no slot is kept and taken as it is stored again (adopt_early_consent_placed), and the window is told then (tell_stored_consent).
- #1: tests a_consent_change_reaches_its_call_when_another_is_shown (held main meeting), a_call_put_in_the_slot_has_taken_its_kept_consent, a_late_update_that_asks_reaches_the_main_meeting_not_shown, and in the call engine back_from_a_room_the_meeting_whose_recording_asks_stays_shut (no sound goes out after the way back).
- #2: the first and the third of these hold it for the lobby too.
- A recording that starts asking while the call is on hold: consent_asked_on_hold_leaves_the_mic_and_camera_shut_after_the_resume (the call engine's half).
Run p1321d at 5331b6dbe, the same three commits before the rebase: clippy 3 ways without a warning, desktop 1730 and the engine's call tests 1753 passed, 0 failed; 22 faults in 8 builds, red as predicted. Among them the room and the lobby each cut off from their changes ("0: lost", "1: lost").
Built so far (#1258): #1 and #2 with their tests and faults. #3 is in the code (the newest change counts, taken by the same function as for the call shown), but no test takes the consent away again while the meeting is held or in its lobby: that test comes with the next of these PRs, and #4 with it. Not tried live on main: the way back from a breakout room while the main meeting's recording asks.

2027-01-01, the rest (run 1233b at 1233f0fad; 73 of the desktop's call tests passed, 0 failed): a_consent_change_reaches_its_call_when_another_is_shown now also takes the end of the recording for each call that isn't shown (the held main meeting, the one waiting in its lobby, one being moved out of, a preheated one, a consult), and an older change that comes after it asks nothing.
- #3: with a fault that keeps the older, stricter state, the test is red for the held main meeting ("0: still asked").
- #4: each case is red without its part: the room and the lobby (run p1321d above), the consult ("4: lost") and the end of a recording (run 1233b).
Not tried live on main: the way back from a breakout room while the main meeting's recording asks.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A change of a meeting's recording consent reaches the meeting also while it isn't shown: held while you are in a breakout room, waiting in its lobby, being moved out of, preheated, or a consult. The newest change counts, both ways. Back in the meeting the microphone, camera and sharing stay shut until you agreed. Shipped in 0.6.11, on main since #1258; tests and faults only, not tried live.
<!-- SECTION:FINAL_SUMMARY:END -->
