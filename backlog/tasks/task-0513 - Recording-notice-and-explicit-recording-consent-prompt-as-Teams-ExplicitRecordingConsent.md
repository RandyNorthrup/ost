---
id: TASK-0513
title: >-
  Recording notice and explicit recording consent prompt as Teams
  (ExplicitRecordingConsent)
status: To Do
assignee: []
created_date: '2026-12-03T17:45:00Z'
labels:
  - calls
  - meetings
  - privacy
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0501 research. When recording or transcription starts, Teams shows every participant a recording notice (with the tenant's privacy link, or the organization's custom notification text). With the meeting policy ExplicitRecordingConsent ("Require participant agreement for recording and transcription"), participants are muted with camera and share off until they agree: Yes / No, where No leaves them view-only, and the person who starts it is consented automatically (docs/parity/meetings.md:111,602; docs/parity/calls.md:414).

OST shows only the recording indicator in the call header (CallWindow.qml recordingState and its tooltip) and the "will begin when the meeting starts" notice. It has no "recording has started" notice and no consent prompt, and it doesn't read ExplicitRecordingConsent.

Built so far: the recording indicator, the recorder processing state (src/calling/roster.rs processing_updates) and the waiting notice; nothing of the notice or the consent gate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When recording or transcription starts (or OST joins a meeting already being recorded), OST shows Teams' recording notice with the privacy link (or the custom text), measured against Teams on testpc1
- [ ] #2 With ExplicitRecordingConsent on, OST keeps the mic, camera and share off until the user agrees; turning any of them on asks Yes / No as Teams does, and No leaves the user view-only
- [ ] #3 The user's consent is sent to the meeting as Teams sends it, and the starter is consented automatically
- [ ] #4 Tests cover the policy read, the notice and the consent gate; a live two-account meeting (test accounts only) shows parity with Teams desktop on testpc1
<!-- AC:END -->
