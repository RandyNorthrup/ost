---
id: TASK-1190
title: 'Call window: record and transcribe in a work 1:1 call, as Teams 26334'
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T04:16:00Z'
updated_date: '2027-01-01T04:30:00Z'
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
- [x] #4 A phone 1:1's and a personal 1:1's More are read in Teams or in its bundle for Settings ▸ Call health (OST has no way to Call health in either today), and OST builds it to match what is read
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. #4: a phone 1:1's More gets Settings ▸ with Call health, and Call health follows ECS enableCallHealthForMeetings (#1037, on main since 2026-12-26 11:23 UTC; #4 ticked); the personal 1:1 already matches the bundle reading.
2. #1: Teams' capture in a work 1:1 (cb1226v leg R, 2026-12-26 13:05 UTC; again in W1 on 2026-12-27 if R doesn't finish), written into the spec.
3. #2 and #3: Record and transcribe ▸ in OST's work 1:1 More, built from that capture, with its unit test and red drill; checked against Teams in an OST slot.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Bundle reading for #4 (Teams 26334 web bundle, hashed-assets, read 2026-12-26 07:33-07:40 UTC; neither call can be made: the tenant has no phone licence since 12-16 and there is no second personal test account):
- A menu of the bar (Settings ▸ = SettingsMenuControl) has no rule of its own: it is a parent node in unified-bar-container-manager-5794ee80827274c6.js, shown while it has a visible child (onChildShown sets visible, onChildHidden: visible = visibleChildren > 0, unless protected). Both 1:1 layouts list it: config-prod oneToOneOrGroupCall and oneToOnePstn, config-life oneToOneOrGroupCall, each with CallHealth (config-life has no oneToOnePstn).
- Call health has two gates and neither looks at the call type. (1) The same module's visibility map: [CallHealth, shouldEnableCallHealth], where shouldEnableCallHealth = isBroadcast ? (producer/contributor flags) : enableCallHealthForMeetings. (2) The button (CallHealthButtonContainer) calls Vn in module 124672 (chunk 540246-f2e22aab3cd63b94.js): not a broadcast -> userRole (authenticationUser.role, default "Anonymous") must be in callHealthAllowedRoles, then enableCallHealthForMeetings must be true, then not an optimized VDI without WebRTC 1.0; else hidden with the reason userRoleNotAllowed, disabledForMeetings or vdiWebRtcUnsupported.
- Flag values: config-prod callHealthAllowedRoles [{value:["Member"]}], enableCallHealthForMeetings [{value:true}]. config-life callHealthAllowedRoles [{value:["Member"]}] and no enableCallHealthForMeetings at all; the getter (600612-b47b19008c1062fb.js) passes it through unchanged (pW = e=>e), so it is undefined there.
- So a work account's phone 1:1 shows More ▸ Settings ▸ Call health, as its work 1:1 does (other Settings rows follow their own rules; Device settings is off with the new AV framework, shouldShowDeviceSettings). A personal account's 1:1 has no Call health: the shipped consumer config leaves enableCallHealthForMeetings unset (disabledForMeetings), so a Settings ▸ there shows only if another of its rows does. Not known from the bundle: a value that ECS could serve at run time; the shipped configs are what is read here.
- OST today: no Settings ▸ in either. The phone 1:1 is to be built (Settings ▸ with Call health); the personal 1:1 already matches for Call health. #4 is not ticked until the phone 1:1 is built and tested.

On main (#1037, merged 2026-12-26 11:23 UTC, head ea232484c): for #4, a phone 1:1's More has Settings ▸ with Call health as its only row (src/calling/ubar.rs no longer leaves the phone 1:1 out of Settings ▸), and Call health follows ECS calling.enableCallHealthForMeetings, which CallWindow.qml passes in its facts as call_health_flag; without an ECS value a personal account has no Call health and a work account has it, as the bundle reading above. An empty Settings ▸ leaves More (a work 1:1 with the flag off). Tests: call_health_follows_ecs_and_a_personal_account_has_none_without_it (a meeting, a new-controls meeting and a group call on work, personal, personal with ECS on, work with ECS off; a work 1:1 with ECS off has no Settings ▸) and a_work_one_to_one_more_has_settings_with_call_health (the phone 1:1). All 34 ubar tests green (ghbuild run 51918135504, before the test-only rewording and the ECS-off 1:1 row, which the PR's CI runs); red drills: the phone 1:1 left out again fails at "a phone 1:1 has Settings ▸ in More" (run 51918135923), Call health in every call again fails at a personal account's meeting having Call health (run 51918135676). Nothing ticked: #4 waits for the PR on main; the role check (callHealthAllowedRoles) and the VDI check are not in OST.

State check 2026-12-26 (main 574489ec3): the Built so far record (#1037) isn't on main yet (open: 15 checks passed, one still running, Codex found nothing), so nothing is ticked; #4 is ticked only once it's merged. #1's capture is cb1226v leg R today; #2 and #3 follow it. Status set to In Progress with a plan (it had work in a PR while still To Do).

#4 ticked 2026-12-26 (main 69fa43c13, #1037 merged 11:23 UTC, PR head ea232484c): the read is the bundle reading above (a phone 1:1 and a work 1:1 both list Settings ▸ with Call health; a personal account's 1:1 has none while ECS leaves enableCallHealthForMeetings unset), and OST now builds both to match: on main, a phone 1:1's More has Settings ▸ with Call health, and Call health follows ECS's enableCallHealthForMeetings, so a personal account's 1:1 has none without it. Evidence: a_work_one_to_one_more_has_settings_with_call_health and call_health_follows_ecs_and_a_personal_account_has_none_without_it in src/calling/ubar.rs, green in #1037's CI on its head (16 checks passed); red drills by name in the record above (runs 51918135923, 51918135676). Not built, and not about the call kinds #4 names: Teams' role check (callHealthAllowedRoles ["Member"]) and its VDI check, which hide Call health in every kind of call alike.

Read live 2026-12-29 03:37 UTC (slot w1229, leg M, Teams 26334 on winpc, a work 1:1 between Test 1 and Test 5, nothing in it pressed but the submenus): More has, from the top, the other person's name, View, Get more apps and agents, Record and transcribe, Video effects and settings, Audio settings, Language and speech, Settings, Park Call. Record and transcribe holds Start recording and Start transcription (recording-button-off, call-transcript-button-off); Settings holds Call health alone, whose panel has Network, Audio, Video and Screen Sharing.
#1 (the requests, and what the other side sees) is booked for 2027-01-01 02:00 UTC (slot cb1231g).

Read live 2027-01-01 02:15-02:17 UTC (slot cb1231g, leg R; Teams 26334 on winpc as Test 1 in a work 1:1 with Test 5's Teams on testpc2; both microphones off; the recording was left out on purpose, so its requests are still open):
- Start: More > Record and transcribe > Start transcription opens a dialog "What language is everyone speaking?" ("Select the correct language to ensure the accuracy of features that process audio.", Spoken language, Cancel, Confirm). Confirm sends one POST to the call recorder's command address (api.flightproxy.teams.microsoft.com/api/v2/ep/<recorder host>/v2/oncommand/<id>): action "start", mode "transcription", processingModes ["realTimeTranscript"], actionParameters with recordingFeatures (enablePPTSharing true, intermediateLiveCaptions false, actionItemsEnabled false, enableEmailAndMeetingLanguageModel true, ceoSummit false, useUnmixedAudio true, enableTranscriptMeetingChaptering false), recordingStorageSettings [OnedriveForBusiness, "Recordings", "Call with <name>-<date>_<time>-Meeting Transcript"], meetingTitle "Call with <name>", spokenLanguage "en-us", exchangeId null, type "start"; answer 200 {CorrelationId}. Before it: GET …/users/getUserTranscriptMeetingSettings (attributionSettings). 12 s later the Transcript pane asks POST …/rtaf/storage/conversations/<id>/getArtifacts {artifactTypes ["Transcript","CallEvents"], maxResults -1}.
- Who started it sees the bar "Transcription has started / Started by You. Let everyone know they're being included. Privacy policy.", the Transcript pane opens with "OST Test 1 started transcription", and More has Stop transcription and Hide transcript in place of Start transcription.
- Stop: the dialog "Stop transcription?" (Cancel, Stop), then the same address: action "stop", mode "transcription", processingModes ["realTimeTranscript"]; 200.
- The other side: its window showed the bar "Permission to access your mic?" at that moment and no transcription bar; whether that bar hid it isn't known, so what the other side sees stays open.
- How the recorder gets into the call isn't in the web requests (the capture sees Teams' web part only, not its calling stack).
<!-- SECTION:NOTES:END -->
