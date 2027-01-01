---
id: TASK-1446
title: 'Calls: Leave and End meeting act only on the call they were pressed in'
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-31T21:06:00Z'
updated_date: '2026-12-31T23:42:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Leave and End meeting wait for the call slot, and then took whatever call was in it. If the meeting had ended by itself just before, the call held behind it was in the slot by then: an answered one was hung up, and for another meeting the service was asked to end it for everyone, though nobody pressed End in it. The question "End the meeting?" made this easy to meet: it stayed open while the meeting ended and the held call came back, and its answer went to that call.

The other way round, a call accepted over the meeting just before the press put the meeting on hold: then nothing, or the new call, was left, and the meeting went on.

End meeting on a call that had been answered in the meeting's place also never brought the held call back: it stayed on hold with no window.

Now the press notes the call the window shows (by its operation queue, which an answered call without an id has too) and those on hold, and under the slot's lock only that call goes. Found by reading the code, not seen live. OST 0.6.15 has the same fault.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The meeting ends by itself just before End meeting or Leave has its turn, with a joined or placed call on hold: that call comes back, and nothing is ended or left
- [x] #2 The same with an answered call on hold
- [x] #3 With two calls on hold the newer one comes back and the older one stays held, whether the meeting ended by itself or was ended or left
- [x] #4 A meeting that is on hold by then (another call accepted over it) is still the one ended or left, and the call shown stays
- [x] #5 Whenever the call shown goes, the call held behind it comes back, also after End meeting on a call we answered
- [x] #6 A call that took the pressed one's place without having been on hold (a transfer) is left as before, but never ended for everyone
- [x] #7 The Leave menu and its questions close when the window turns to another call or the call ends
- [x] #8 Leave on all devices asks and leaves only the call it was pressed in
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Note the call shown and the calls on hold at the press (call_pressed_logic.rs)
2. Leave, End meeting and Leave on all devices act on the noted call only; one step for the held call that comes back
3. The Leave menu and its questions close when the window turns to another call
4. Tests with the mock server and in QML, and faults put in on purpose
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Leave, End meeting and Leave on all devices note the call the window shows as they are pressed, by its operation queue, and act on that call only once they have the call slot (desktop/src/call_pressed_logic.rs). The call held behind the one that goes always comes back, in one step for Leave and End meeting (call_waiting.rs, take_shown), and shows in the window and in the window's ids in the same turn. The Leave menu and its questions close when the window turns to another call (CallWindow.qml).

Tests: call_pressed_logic_tests.rs with the mock server, tst_leave_asks_of_another_call.qml on Qt 6.10 and 6.11, seven groups of faults put in on purpose, each red in the predicted tests only. Not checked live: the races were found by reading the code.
<!-- SECTION:FINAL_SUMMARY:END -->
