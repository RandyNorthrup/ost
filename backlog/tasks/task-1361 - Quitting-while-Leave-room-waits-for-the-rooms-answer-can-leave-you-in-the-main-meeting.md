---
id: TASK-1361
title: >-
  Quitting while Leave room waits for the room's answer can leave you in the
  main meeting
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T23:49:00Z'
labels:
  - calls
  - meetings
dependencies:
  - TASK-1153
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of TASK-1360, which makes Leave meeting from a breakout room leave the room and the held main meeting at once. The way back has the same gap. Leave room and Resume (CallBackend::leave_room with resume) take the main meeting out of the call slot first, hang up the room's call and wait for the answer, and only then put the main meeting back as the call shown.

While that answer is out, the main meeting is in no slot. If OST quits then, the exit (TASK-1153) waits at most three seconds for calls still being left. When the room takes longer, the main meeting's leave is never sent and you stay in the meeting for the others.

Leaving it in slot.held_main until the room has answered would let the exit find it. Other code sees it there too, so each reader of held_main needs a look first, among them: the main meeting's own end and its other events (tagged_call_logic.rs), a second click on Leave (hang_up and leave_held_meeting take it), CallSlot::busy and call waiting, a move to another room, and a transfer.

Seen in the code, not in a running call. To be started once TASK-1153's exit (#1170) is on main: the test needs it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Quitting while the room's hang-up is unanswered on the way back sends the main meeting's leave too, within the exit's limit
- [x] #2 Every reader of held_main was looked at for the time the room is being left, and the main meeting's own end, a second click on Leave and a transfer meanwhile are tested
- [x] #3 Leave room and Resume still leave the room first and come back to the main meeting with the mute and audio the window shows
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read everything that looks at held_main for the time the room is being left.
2. Leave room keeps the main meeting in held_main, marked as on its way back, until the room has answered; the steps go into call_handover_logic.rs, where tests reach them.
3. Tests for the exit, the main meeting's own end, a second click and a transfer meanwhile, each with a drill.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
CallSlot.way_back names the main meeting that comes back. leave_from_room takes the room's call and leaves the main meeting in held_main; comes_back takes it out once the room has answered, unless it ended or another call is shown by then. CallBackend::leave_room uses both.

Readers of held_main looked at: the exit (takes every call), hang_up and leave_held_meeting (Leave takes it), joining another meeting and a failed join, busy, the switch and call waiting, a consent asked elsewhere, the main meeting's own end and events, compliance, its links and new address, the calls that are ours, a transfer. Three behave differently now: a second click on Leave room does nothing; the main meeting ending meanwhile ends the window; a transfer or an answered call meanwhile keeps the window, with the main meeting on hold.

Tested on a cloud build of 0f74f5779d: 1898 desktop tests pass, clippy and fmt clean, the new exit test ten times in a row. Six drills, each red only where expected; the old order (the main meeting out of the slot first) turns seven tests red, the exit test among them. The mute and the audio on the way back are set as before; that part is unchanged. Not tried in a live meeting.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Leave room keeps the main meeting in the call slot, on hold, until the room has answered. Quitting OST meanwhile leaves the main meeting too, a second click on Leave room no longer ends the window, and a main meeting that ended meanwhile no longer comes back.
<!-- SECTION:FINAL_SUMMARY:END -->
