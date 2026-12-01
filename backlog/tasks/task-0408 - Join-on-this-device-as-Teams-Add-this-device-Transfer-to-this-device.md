---
id: TASK-0408
title: 'Join on this device as Teams: Add this device / Transfer to this device'
status: In Progress
assignee:
  - '@t408'
created_date: '2026-11-30T06:55:00Z'
updated_date: '2026-12-01T05:18:00Z'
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
- [ ] #1 Joining a meeting this account is already in on another device opens Teams' "How would you like to join on this device?" screen in the pre-join window, as Teams desktop does it, checked side by side
- [ ] #2 Add this device joins without audio and leaves the other device in the meeting, as Teams does
- [ ] #3 Transfer to this device joins with audio and the other device leaves the meeting, as Teams does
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
<!-- SECTION:NOTES:END -->
