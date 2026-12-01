---
id: TASK-0408
title: 'Join on this device as Teams: Add this device / Transfer to this device'
status: Done
assignee:
  - '@t408'
created_date: '2026-11-30T06:55:00Z'
updated_date: '2026-12-01T06:00:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the account is already in a meeting on another device, Teams' "Meeting join" window opens on "How would you like to join on this device?" with two choices (seen on winpc 2026-11-29 from the other-device banner's Join call, TASK-0399):
- Add this device: "Join without audio on this device and keep your other devices in the meeting."
- Transfer to this device: "Join with audio on this device and leave the meeting on your other devices automatically."
OST has neither screen; its pre-join joins as a new endpoint with audio.

Built so far: none of this screen. TASK-0399 shows the banner and opens the ordinary pre-join from Join call.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Joining a meeting this account is already in on another device opens Teams' "How would you like to join on this device?" screen in the pre-join window, as Teams desktop does it, checked side by side
- [x] #2 Add this device joins without audio and leaves the other device in the meeting, as Teams does
- [x] #3 Transfer to this device joins with audio and the other device leaves the meeting, as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (bundles + live on winpc): the companion selection screen (CallingCompanionSelectionScreen), when it shows (updateShowCompanionSelection on every join of a call active on another endpoint), what Add (joinContentOnly) and Transfer (TransferPreJoin, then removeParticipant scope "all" with this endpoint once Connected) do, and what the other device shows (CallHandoffScreen, code 0 / 5027).
2. api::active_calls::call_elsewhere (Teams' findCachedCallByCoordinates) + Backend::in_meeting_elsewhere, remove_my_other_devices, check_prejoin_phone_unheated.
3. CompanionSelection.qml in PreJoin (no preheat), Add -> join without audio and camera; Transfer -> pre-join, transferOnJoin.
4. EndReason::Transferred + CallHandoffScreen.qml in the meeting window (3 s, then closes).
5. Unit tests; harnesses --companion-test and --handoff-test; spec §12b.
6. Live side by side with Teams on winpc both ways, both choices; leave every call cleanly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (Teams 26304 bundles calling-app / 527114 / call-handoff-screen; live on winpc 2026-11-30, CDP read-only on a Teams I restarted with its port 9222 as it was):
- Every join of a call this account is in on another device opens CompanionSelection instead of the pre-join (updateShowCompanionSelection over the active-calls cache), not only the banner's Join call: seen from the banner and from the meeting chat's Join. Nothing is preheated (startPreheatingIfNeeded needs showPrejoin).
- Screen measured (1280 x 680): heading box 420,205 440x100, 24/32 bold #252423; choices 440x80 at 337 and 427 (10 apart), white, 0.67 #E0E0E0 edge, hover #F5F5F5 / #C7C7C7, shadow 0 2px 4px -0.75px rgba(0,0,0,.1); PhoneDesktop / TvArrowRight 40 #616161; title 14/20, subtitle 12/16 #616161; Add focused without a ring.
- Add this device = joinCall {outgoingAudio, outgoingVideo, incomingAudio: false}; the other device stays (live both ways).
- Transfer = TransferPreJoin (ordinary pre-join), Join now with isTransfer, then on Connected removeParticipant(me, this endpoint, scope Other = "all"). The other device's call ends 0 / 5027 and shows CallHandoffScreen 3 s: CallTransfer glyph + "This device is no longer in the meeting." (enableEndCallOnUserEndpoints, default on), then closes.

Built: api::active_calls::call_elsewhere (+ test), Backend::in_meeting_elsewhere / remove_my_other_devices, CompanionSelection.qml in PreJoin (companion, transfer), window.transferOnJoin, EndReason::Transferred (+ test), CallHandoffScreen.qml in CallWindow, harnesses --companion-test (add|transfer|none) and --handoff-test, spec §12c, ids.json.

Not built: group-call and 1:1 companion selection (OST keeps joining a chat's call / opening a 1:1 call's chat from the banner); the AC covers meetings.

Live (2026-11-30/12-01, linuxlt OST as ost-test1 in a throwaway profile with ost_t408_mic, every OST stream verified on it; side by side with Teams 26304 on winpc as ost-test1, which always joined with Don't use audio):
- Teams in a solo meeting -> OST banner Join call -> "Meeting join | OST TEST 408 handoff" on the companion screen, nothing preheated, Add focused, buttons at 420,337 / 420,427 440x80 as Teams'.
  - Add: OST joined held from the start (mic=0, played 0), no audio, camera off; Teams stayed in. Left cleanly.
  - Transfer: OST pre-join, Join now -> connected, "Remove my other devices: HTTP 200"; Teams' window showed "This device is no longer in the meeting." (CallTransfer glyph, 20/28 #252423 at 467,367) and closed. OST stayed 98 s, then left cleanly.
- OST in its own Meet now -> Teams' banner and its chat's Join both opened Teams' companion screen; Teams' Add left OST in; Teams' Transfer ended OST's call with 0/5027 -> OST's handoff screen (same text and glyph) and its window closed.
- Codex review fixes: Add's fresh join holds its media from the start (JoinHow::without_audio); the companion screen takes the pointer; short /meet/ links matched by their calendar event's chat.
- Every call left; the user call store empty at the end.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now asks Teams' "How would you like to join on this device?" when this account is already in the meeting on another device, and does what Teams does for both choices.

Changes:
- When: any join of such a meeting (the other-device banner's Join call, a chat's Join, a link, the calendar), as Teams' updateShowCompanionSelection: api::active_calls::call_elsewhere (Teams' findCachedCallByCoordinates) via Backend::in_meeting_elsewhere; a short /meet/ link by its calendar event's chat (chat_of_link). Nothing preheated while it asks.
- CompanionSelection.qml in the pre-join window, measured against Teams 26304: heading 24/32 bold, two 440x80 Fluent buttons 10 apart with PhoneDesktop / TvArrowRight, hover and focus as Teams.
- Add this device: joins at once without audio either way (media held from its start) and the camera off; the other device stays.
- Transfer to this device: the pre-join (Teams' TransferPreJoin); once connected, removeMyOtherDevices (removeParticipant scope "all" with this endpoint).
- The other device's side: a call ended 0 / 5027 is EndReason::Transferred; the meeting window shows CallHandoffScreen.qml ("This device is no longer in the meeting.", ECS enableEndCallOnUserEndpoints) for 3 s, then closes; the landing invite dialog closes with it.

Tests: unit tests for call_elsewhere, chat_of_link and the 5027 end reason; harnesses --companion-test (--companion-choice=add|transfer|none) and --handoff-test, run live both ways against Teams on winpc. Spec: call-and-meeting-window.md §12c.

Not built: companion selection for group calls and 1:1 calls (OST still joins a chat's call / opens a 1:1 call's chat from the banner).
<!-- SECTION:FINAL_SUMMARY:END -->
