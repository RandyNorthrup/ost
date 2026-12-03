---
id: TASK-0481
title: >-
  A second incoming call that rings out while in a meeting replaces the meeting
  window with Call ended
status: Done
assignee:
  - '@claude-a0478'
created_date: '2026-12-03T10:18:00Z'
updated_date: '2026-12-03T14:18:00Z'
labels:
  - calling
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-0469 (2026-12-03 10:05 UTC): OST Test 3 was in a scheduled meeting (OST in testpc1 WSLg) when OST Test 2 called it 1:1. The log says "second incoming call while busy; ignoring", then "call ended by the other side was_ringing=true was_active=false" when the caller hung up. The call window then showed "OST Test 2 | OST" with "Call ended" instead of the meeting, though the meeting went on in the background (roster updates kept coming): the meeting's controls (Take control, Share, Leave) were gone until OST was restarted. Teams keeps the meeting on screen and only shows the missed second call.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A second incoming call that rings and ends while in a call or meeting leaves the current call's window as it was
- [x] #2 The missed second call shows as Teams shows it (a missed-call notice), not as the current call ending
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce: OST Test 3 in a placed call or meeting on linuxlt, a second caller rings it from testpc1
2. Treat a placed call, a meeting join and every other call state as busy; remember the unanswered call and ignore its end
3. Unit test; live re-check against Teams' behaviour
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: the busy check for an incoming call only looked at slot.ringing and slot.active (answered calls). A meeting, or a call we placed, lives in slot.outgoing, so a second call during it took the call window (peer, meeting=false, state ringing); its end then ended the window ("Call ended") and dropped the meeting's call from the slot while its media and the meeting went on. Reproduced 2026-12-03: OST Test 3 in a placed call with Teams desktop (testpc2), ost-test1 called it from OST on testpc1: "incoming call", CALL-STATE ringing over the connected call (the harness then even answered it, and Teams on testpc2 was left on "Hold on" until it was left by hand).
- Fix (backend.rs): CallSlot::busy() also counts a placed call or meeting, a call being placed, a consult, a meeting being moved or held, a lobby return; a call that rings while busy is noted by its call id (the newest 16) and isn't shown; its end (by call id, or an untagged end while only a placed call or meeting is on, whose own events carry their tag) is logged and dropped. The missed call reaches Activity from the service, as Teams'.

- Live on the fix (2026-12-03): OST Test 3 (linuxlt) in a placed call with Teams desktop (testpc2); ost-test1 (OST under WSL on testpc1) called OST Test 3: "second incoming call while busy; ignoring", the call window stayed on the call (connected until it left 75 s later), the second call rang out to voicemail, and Activity got the missed call (activity push activitySubtype missedCall from OST Test 1). An ignored call isn't attached, so its end isn't even sent to us; the end check is for the case it is.
- Teams desktop measured the same way (ost-test1 on testpc1 in a call with OST Test 3, OST Test 2 calling it): Teams shows an incoming-call toast over the call (Accept / Decline), the call window stays, the call goes to voicemail, and Activity counts it. OST shows no toast yet: filed TASK-0502 (call waiting).

- Codex (PR #192): an invitation delivered again for the call ringing (or answered) must not be noted as another call, or that call's own end would be dropped later. Fixed: CallSlot::is_current_call; such a copy isn't noted, and an end of the ringing or answered call is never taken for an unanswered one. Unit test the_ringing_calls_own_invitation_again_is_not_a_second_call.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A second incoming call while OST is in a meeting or a placed call no longer takes over the call window.

Cause: the busy check only counted a ringing or answered call; a meeting or a placed call (slot.outgoing) didn't count, so the second call's invitation set the call window to ringing for its caller, and its end showed "Call ended" and dropped the meeting from the slot while it went on.

Changes (desktop/src/backend.rs): CallSlot::busy() counts placed calls, meetings, a call being placed, consults, meetings being moved, held or returned to; a call ringing while busy isn't shown and is remembered by call id (the newest 16); its end (by id, or untagged while only a placed call or meeting is on) is logged and dropped; a repeated invitation of the current call isn't another call (Codex). The end reason is applied only to ends that are ours.

Tests: unit tests a_call_ringing_while_busy_ends_without_ending_ours, the_ringing_calls_own_invitation_again_is_not_a_second_call. Live 2026-12-03: OST Test 3 in a call with Teams desktop, ost-test1 calling it from OST: ignored, the call window stayed, voicemail took the call, Activity got the missed call. Teams desktop also rings such a call with a toast (call waiting): TASK-0502.
<!-- SECTION:FINAL_SUMMARY:END -->
