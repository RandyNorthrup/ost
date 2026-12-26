---
id: TASK-1200
title: >-
  Calls: a meeting OST answered takes the meeting's recording consent,
  capability and our sharing's server mute
status: To Do
assignee:
  - '@calls'
created_date: '2026-12-26T07:42:00Z'
updated_date: '2026-12-27T04:50:00Z'
labels:
  - calls
  - bug
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a call or meeting OST answered (a group call, a meeting that calls us), the meeting's recording consent, its capability (lock, what attendees may do) and our sharing's server mute never reach the call. On the call shown, on_call_event passes recordingConsentDetails, meetingCapability and onsentToRecording only to the placed call (slot.outgoing), and reads our sharing's server mute only on the placed call's endpoint. ActiveCall has no recording-consent or capability state. A held answered call misses them the same way (held_event, Resume's ui.recording_consent and ui.capability read from the placed call).

The worst part: under an explicit-recording-consent policy, once recording starts the meeting asks for consent, but OST never shows the prompt and never holds the mic, camera or share, so we can speak and send unconsented. Teams holds them until the person agrees. Found while fixing a held answered call's meeting mute (TASK-1149, Codex on the stack's PR, 2026-12-26).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An answered meeting call takes the meeting's recording consent, shown and enforced: the prompt shows, and the mic, camera and share stay off until the person agrees, as for a joined meeting; a test and a drill
- [ ] #2 An answered meeting call takes the meeting's capability (lock, attendee limits), shown and held, as a joined meeting does; a test and a drill
- [ ] #3 An answered meeting call reads our sharing's server mute (Share's rules), shown and held, as a joined meeting does; a test and a drill
<!-- AC:END -->
