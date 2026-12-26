---
id: TASK-1190
title: 'Call window: record and transcribe in a work 1:1 call, as Teams 26334'
status: To Do
assignee: []
created_date: '2026-12-26T04:16:00Z'
updated_date: '2026-12-26T07:40:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 offers More ▸ Record and transcribe ▸ (Start recording, Start transcription) in a 1:1 audio call between two work accounts (cb1226s leg A, 2026-12-26 02:40 UTC, testpc1 as OST Test 1, testpc2 as OST Test 5). OST hides the row in a work 1:1 (src/calling/ubar.rs: meetings, group calls, and a personal account's 1:1 only).

What the bundle says (Teams 26334, module 804564, the function eS that decides the control): it shows in a 1:1 when ECS enableOneToOneRecording is on and the call's conversation is synced (ECS enableCallingConversationSubscription, or the chat's conversation). OST subscribes to no conversation for a 1:1 call. How Teams then starts recording or transcription on a peer-to-peer call isn't known: the recorder bot joining the call and turning it into a group call, as Merge does, is a guess. The work starts with a capture of Teams doing it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's requests for starting and stopping recording and transcription in a work 1:1 call are captured and written into the spec, with what the other side sees (banner, consent)
- [ ] #2 OST's More in a work 1:1 call offers Record and transcribe ▸ where Teams does, and starting and stopping each works against Teams, the other side seeing it as with Teams
- [ ] #3 A unit test for the 1:1 rule and a red drill by name
- [ ] #4 A phone 1:1's and a personal 1:1's More are read in Teams or in its bundle for Settings ▸ Call health (OST has no way to Call health in either today), and OST builds it to match what is read
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Bundle reading for #4 (Teams 26334 web bundle, hashed-assets, read 2026-12-26 07:33-07:40 UTC; neither call can be made: the tenant has no phone licence since 12-16 and there is no second personal test account):
- A menu of the bar (Settings ▸ = SettingsMenuControl) has no rule of its own: it is a parent node in unified-bar-container-manager-5794ee80827274c6.js, shown while it has a visible child (onChildShown sets visible, onChildHidden: visible = visibleChildren > 0, unless protected). Both 1:1 layouts list it: config-prod oneToOneOrGroupCall and oneToOnePstn, config-life oneToOneOrGroupCall, each with CallHealth (config-life has no oneToOnePstn).
- Call health has two gates and neither looks at the call type. (1) The same module's visibility map: [CallHealth, shouldEnableCallHealth], where shouldEnableCallHealth = isBroadcast ? (producer/contributor flags) : enableCallHealthForMeetings. (2) The button (CallHealthButtonContainer) calls Vn in module 124672 (chunk 540246-f2e22aab3cd63b94.js): not a broadcast -> userRole (authenticationUser.role, default "Anonymous") must be in callHealthAllowedRoles, then enableCallHealthForMeetings must be true, then not an optimized VDI without WebRTC 1.0; else hidden with the reason userRoleNotAllowed, disabledForMeetings or vdiWebRtcUnsupported.
- Flag values: config-prod callHealthAllowedRoles [{value:["Member"]}], enableCallHealthForMeetings [{value:true}]. config-life callHealthAllowedRoles [{value:["Member"]}] and no enableCallHealthForMeetings at all; the getter (600612-b47b19008c1062fb.js) passes it through unchanged (pW = e=>e), so it is undefined there.
- So a work account's phone 1:1 shows More ▸ Settings ▸ Call health, as its work 1:1 does (other Settings rows follow their own rules; Device settings is off with the new AV framework, shouldShowDeviceSettings). A personal account's 1:1 has no Call health: the shipped consumer config leaves enableCallHealthForMeetings unset (disabledForMeetings), so a Settings ▸ there shows only if another of its rows does. Not known from the bundle: a value that ECS could serve at run time; the shipped configs are what is read here.
- OST today: no Settings ▸ in either. The phone 1:1 is to be built (Settings ▸ with Call health); the personal 1:1 already matches for Call health. #4 is not ticked until the phone 1:1 is built and tested.
<!-- SECTION:NOTES:END -->
