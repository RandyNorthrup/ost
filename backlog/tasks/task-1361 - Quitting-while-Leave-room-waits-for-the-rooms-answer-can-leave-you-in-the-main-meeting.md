---
id: TASK-1361
title: >-
  Quitting while Leave room waits for the room's answer can leave you in the
  main meeting
status: To Do
assignee: []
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
- [ ] #1 Quitting while the room's hang-up is unanswered on the way back sends the main meeting's leave too, within the exit's limit
- [ ] #2 Every reader of held_main was looked at for the time the room is being left, and the main meeting's own end, a second click on Leave and a transfer meanwhile are tested
- [ ] #3 Leave room and Resume still leave the room first and come back to the main meeting with the mute and audio the window shows
<!-- AC:END -->
