---
id: TASK-0630
title: >-
  Calls app as Teams: group calls from the dial box, voicemail playback, speed
  dial in the account, full history
status: To Do
assignee: []
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-09T02:57:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Calls app (docs/parity/calls.md §1-2, §5, §9-11; docs/spec/calls-history.md): the dial picker can take several people or numbers to start a group call (verify on Teams 26304); the History Voicemail filter lists voicemails, and a voicemail's details pane has the transcript, playback (play/pause, scrub, speed) and Call back; speed dial is kept in the account (verify where); history keeps 3,000 records or 6 months.
Gap items: docs/parity/gaps-calls-meetings.md §19 (4 items: group call from the dial box, voicemail, speed dial storage, history limits).
Built so far: dial pane picks one person (desktop/qml/CallsDialPane.qml:52; TASK-0354), Voicemail filter that always shows nothing (desktop/qml/CallsView.qml:77, 89; TASK-0355), greeting recording (TASK-0152), speed dial in a local setting (CallsView.qml:113), history read 1000 log messages (desktop/src/backend.rs:5247, src/api/chat.rs:3784).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Picking several people (or numbers) in the dial box starts a group call when Teams does, checked side by side
- [ ] #2 Voicemails show in History (All and Voicemail filter) with Teams' row text; the details pane plays the voicemail (play/pause, scrub, speed) and shows its transcript as Teams
- [ ] #3 Speed dial is read and saved where Teams keeps it, so Teams desktop and OST show the same list
- [ ] #4 Calls history shows as many records as Teams (3,000 / 6 months)
- [ ] #5 Tests cover the voicemail parsing and the speed dial service; live comparison with Teams desktop on testpc
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: Recap / View summary and the line picker (CallsView.qml:261-273)
<!-- AC:END -->
