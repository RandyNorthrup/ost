---
id: TASK-1143
title: 'Calls: the others see an answered call''s mute'
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-25T12:06:00Z'
updated_date: '2026-12-26T14:05:00Z'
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
- [x] #1 Where an answered call's mute is told is named with evidence (Teams' code and an answered call's acknowledgement)
- [x] #2 An answered call tells its mute and unmute as a placed call does, and a mute clicked while the call connected is told once it is up; net tests show each request
- [x] #3 Live with Teams on the other side: mute, unmute, and a mute clicked before the answer went out each show on the other side's tile as in a Teams-to-Teams call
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

#3 ticked. live1143e, 2026-12-26 10:40-10:48 UTC: OST on linuxlt as OST Test 3 (harness build of #1034's head 14ad26e85, which holds c7a224e88, ef735b094 and 9be56a0ec; the rebased head fb1d22578 changes only a test fixture), called by Teams desktop 26334.1708.5530.6563 on testpc1 as OST Test 1. Each try clicks Mute in the turn after the call's own change to "connecting"; a moment counts when OST's shown mute and the caller's roster tile agree, 8-10 s after each step. Three tries: C1 after OST started, C2 after a call that ended muted, C3 after one that ended unmuted. Evidence: ~/.cache/ost-agents/calls/t1143/live/out/r-20261226T104005Z (observed1143e.txt, the tile screenshots) and slote/steps.log. On test1's tile: a mute clicked while the answer connected showed muted (3 of 3), each unmute showed unmuted (4 of 4) and each mute showed muted again (3 of 3); 10 of 10 moments valid and agreeing. #1 and #2 are ticked below, with #1034's code on main (17c03434c).

Built so far (#1034): an answered call tells the conversation its endpoint state, through the attach's conversation link updateEndpointState, when it accepts and on each mute and unmute. One teller per call sends the latest state, one request at a time (src/calling/endpoint_state.rs, incoming.rs). A call answered without the link sends nothing and logs it.
- #1: Teams' callee does the same in its calling code: on accepting (evaluateEndpointStatesForAccept) and on each mute and unmute (updateEndpointStateForMute). OST's answered call gets it acknowledged: live1143e's log (r-20261226T104005Z/ost-C1.log) lists updateEndpointState among the attach's conversation links, and 'Endpoint state: HTTP 200 OK' after each click.
- #2: calling::incoming::net_tests::answered_mute_told_in_teams_body, answered_mute_told_last_after_quick_clicks, answered_mute_told_for_hold_and_no_audio_as_a_placed_calls, answered_mute_told_nowhere_without_the_link and answered_mute_told_after_a_request_that_never_answers; backend::join_audio_tests::answered_mute_told_for_a_click_while_answering, answered_mute_told_on_each_click and answered_mute_told_unmuted_when_stored. Drills t1-t7 red at their own tests. Evidence: #1034's runs at ed53b21de, on the branch merged with main 422bc6446: tests 51948254417, clippy 51948254346; the drill set of 2026-12-26 (47 drills in 12 groups, each red at its own test, listed in #1034's description).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In a call OST answered, the others now see its mute: the answered call tells the conversation its endpoint state on accepting and on each mute and unmute, as Teams' callee does, including a mute clicked while it connected. Net tests for each request, and live on Teams' tile (2026-12-26). #1034.
<!-- SECTION:FINAL_SUMMARY:END -->
