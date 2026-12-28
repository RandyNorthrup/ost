---
id: TASK-1155
title: 'Calls: an unmute asked in one meeting opens the next one''s mic'
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-25T14:40:00Z'
updated_date: '2026-12-26T23:41:00Z'
labels:
  - calls
dependencies: []
priority: high
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An unmute asked of a meeting that has muted us stays pending (CallRust::unmute_pending) until the next mute click, recording consent, a failed ask or the meeting's lift. It is never tied to the call it was asked on, and never cleared when that call ends or another comes. Leave before the lift comes, join the next meeting with the mic off, and its first roster (our endpoint not server-muted) is taken as the lift: the mic opens and the others are told, with no click. A breakout room move (no call ends) and a call taken from waiting do the same. In 0.6.0 to 0.6.6. Only the way in through leaving before the lift came is certain; no recorded answer shows a meeting that accepted the ask and never lifted. Fixed on the release line for 0.6.7 (calls-unmute-pending-067); main needs the same, and an answered call (TASK-1149) keyed by its own call.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A pending unmute holds the key of the call it was asked on (callback tag and call id, both new per call; not the endpoint id, which is the same from call to call), read under the slot lock with the ask
- [x] #2 A roster opens the mic only for an unmute asked on its own call; another call's roster (the next meeting, a breakout room, a waiting call) leaves the mic shut, and a late roster of the call left never drops the shown call's ask
- [x] #3 The meeting's unmute, once the slot is free, acts only on the call the roster was read on
- [x] #4 Ending a call and accepting a waiting call drop the pending unmute; on Resume the held call's mic stays shut until clicked
- [x] #5 On main, an answered call's unmute ask (TASK-1149) is keyed by the answered call the same way
- [x] #6 Rows for each case, and red drills: the key ignored, the key not set, the spawn without the key
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-25: shipped in v0.6.7 (c6ff2dbe4); reaches main with #996. Criterion #5 (the answered call keyed the same way) is in TASK-1149's 399fef8f5 (answered_key), branch calls-1149-on-mb067, drills ka1-ka7 there. Criteria ticked once #996 is merged and the drills are judged.

State check 2026-12-26 (main 169e81628): on main through #996 and #1034.
- #1 to #4: desktop/src/backend.rs meeting_mute_turn_tests: an_unmute_asked_in_one_call_never_opens_another (rows for the next meeting, a breakout room, a waiting call, the same tag with another call, a late roster; end_call_ui and accept_waiting_call drop the ask; mute_to reads the key under the slot lock).
- #5: the same module's an_answered_calls_unmute_opens_only_its_own_mic (#1034).
- #6: the three drills judged with drill-verdict, each RED against a green base: key ignored (run 51874469479), key not set (51874658045), the spawn without the key (51874924723).
Nothing is open.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A pending unmute belongs to the call it was asked on (callback tag and call id): another call's roster never opens the mic, a late roster never drops the shown call's ask, and ending a call or accepting a waiting one drops it. The answered call's unmute is keyed the same way. Shipped in v0.6.7, on main through #996 and #1034, with a row for each case and three red drills.
<!-- SECTION:FINAL_SUMMARY:END -->
