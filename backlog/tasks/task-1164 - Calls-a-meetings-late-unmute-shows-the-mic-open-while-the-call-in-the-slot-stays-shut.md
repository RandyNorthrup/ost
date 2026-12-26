---
id: TASK-1164
title: >-
  Calls: a meeting's late unmute shows the mic open while the call in the slot
  stays shut
status: In Progress
assignee:
  - '@calls'
created_date: '2026-12-25T17:40:00Z'
updated_date: '2026-12-26T05:36:00Z'
labels:
  - calls
dependencies: []
priority: low
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The meeting lifting its mute (the Unmute turn of the meeting's mute, in show_meeting_mute once TASK-1149 is in) shows the window unmuted on the Qt thread first; only then does its task check, under the slot's lock, that the call there is the one the roster was read on (the key TASK-1155 adds). During a breakout room move no call ends, so nothing drops the turn: if the room's own store ran first, the window says unmuted while the room's mic stays shut until the next click; if the turn runs before the room's store reads the window, the room's mic opens though the room never lifted a mute. The window is a few milliseconds during a move; nothing is heard that wasn't asked for. Main only, with the next feature release (not a hotfix). Built so far: TASK-1155's key check keeps the meeting's unmute off another call's mic and endpoint state; the window's part still runs before it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The meeting's unmute is decided under the slot's lock: the mic opens (set_muted(false)) and the window shows it unmuted only when the call in the slot is the one the roster was read on, the meeting's mute is still lifted, and no click came since (MUTE_TURNS unchanged); the window follows the mic, never the other way round
- [ ] #2 The unmuted state is published only when the mic was really opened
- [ ] #3 A late turn with another call in the slot leaves the window muted and that call's mic shut (a drill shows it)
- [ ] #4 A click on mute between the decision and its task keeps the mic shut and publishes nothing (a drill shows it)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The turn decided under the slot's lock (14ad26e85 on the answered-call mute stack), with its tests and drills (u1-u3, u5, k3) in the stack's J1c groups.
2. The stack's PR merged; #1-#4 ticked with the judged drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26: the code is on the answered-call mute stack (branch calls-1149-on-mb067, 14ad26e85 "Calls: the meeting's unmute shows the mic open only once it is"), not on main; its drills (u1-u3, u5, k3) run in the stack's J1c groups. Nothing is ticked until it is on main with its tests and drills judged. (The description's "Built so far" is TASK-1155's earlier key check, not this task's work.)
<!-- SECTION:NOTES:END -->
