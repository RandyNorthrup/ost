---
id: TASK-1143
title: 'Calls: the others see an answered call''s mute'
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-25T12:06:00Z'
updated_date: '2026-12-25T23:54:00Z'
labels:
  - calls
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a call OST answered (someone called you, or invited you into a call), muting and unmuting never reaches the others: they see the microphone state the answer sent (on, unless you answered muted) for the whole call, whatever you do. A call OST placed or joined tells it (updateEndpointState), as Teams does. Nobody hears you while you're muted; only their mute icon is wrong.

Steps: find, from Teams' code and from OST's own answered calls, where the answer's acknowledgement says the endpoint state goes; then OST tells it on every mute and unmute of an answered call, and when the mute was clicked before the answer went out; then a live check with Teams on the other side.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Where an answered call's mute is told is named with evidence (Teams' code and an answered call's acknowledgement)
- [ ] #2 An answered call tells its mute and unmute as a placed call does, and a mute clicked while the call connected is told once it is up; net tests show each request
- [ ] #3 Live with Teams on the other side: mute, unmute, and a mute clicked before the answer went out each show on the other side's tile as in a Teams-to-Teams call
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Name where an answered call's endpoint state goes (the attach's conversation link updateEndpointState), from Teams' code and an answered call's acknowledgement.
2. One teller per answered call sends the latest mute, one request at a time, also for a mute clicked while it connected (src/calling/endpoint_state.rs, incoming.rs); net tests for each request.
3. Live on the head that gets merged (after the stack's rebase): leg C clicked from the next turn after "connecting", plus mute and unmute after connect, each on the caller's tile.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-25: this is our own mute on an answered call, told to the others; the meeting muting us in an answered call is a separate, later task (not a duplicate). Code: 4f8816280, first in the answered-call mute stack on the 0.6.7 merge-back; PR after #996 and TASK-1125's. Live check (criterion #3) booked 2026-12-25 19:50-20:20 UTC.

A runner's order for leg C (#3): accept_call sets the state to "connecting" about 15 lines before the call's mute begins (begin_mute, set_call_muted), in one synchronous turn, so a callStateChanged handler at "connecting" still reads the previous call's mute and a toggleMute there changes nothing; click from the next turn (Qt.callLater), and count a try only when callMuted before the click is the new call's start value. live1143c (2026-12-25) clicked inside that turn, on a build without c7a224e88, and counts for nothing.

#3, why a mute can't be clicked before the answer goes out: OST offers no mute while a call rings. The ringing toast has only Accept with video, Accept with audio and Decline (NotificationBanners.qml, the CallButton row). The call window shows only while the call is calling, connecting, connected or parked (Main.qml, `shown:`), and Ctrl+Shift+M is the shortcut of that window's Mic button (CallWindow.qml). A HID headset's mute is off while it is hooked, and a ringing call counts as hooked, as in Teams' appState (backend_calling.rs, `headset_state`). So the earliest mute there is the one clicked while an answered call connects; that is the moment #3 checks live.
<!-- SECTION:NOTES:END -->
