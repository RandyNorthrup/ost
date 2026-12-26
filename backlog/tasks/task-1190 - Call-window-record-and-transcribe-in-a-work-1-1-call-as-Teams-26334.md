---
id: TASK-1190
title: 'Call window: record and transcribe in a work 1:1 call, as Teams 26334'
status: To Do
assignee: []
created_date: '2026-12-26T04:16:00Z'
updated_date: '2026-12-26T07:04:00Z'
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
- [ ] #4 A phone 1:1's and a personal 1:1's More are read in Teams for Settings ▸ Call health (OST has no way to Call health in either today), and OST builds it to match what is read
<!-- AC:END -->
