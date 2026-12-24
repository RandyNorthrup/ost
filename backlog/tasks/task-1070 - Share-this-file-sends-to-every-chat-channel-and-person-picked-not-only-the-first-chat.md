---
id: TASK-1070
title: >-
  Share this file sends to every chat, channel and person picked, not only the
  first chat
status: To Do
assignee: []
created_date: '2026-12-24T06:21:00Z'
updated_date: '2026-12-24T06:31:00Z'
labels:
  - files
  - sharing
  - 0.6.5
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f). The Share dialog's picker takes several chats, channels and people (ShareFileDialog.qml:133; Share sends targets: picked, :164), but picked_conversation returns the first picked chat and ignores the rest (desktop/src/backend.rs:5663-5665 at 14861816f, :5947 on main 3de05e601; reached from backend_files.rs:1996). Chat A and chat B picked: only A gets the file. Chat A and a person picked: the person gets nothing. The dialog closes as if all got it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every picked chat, channel and person gets the file's message, each in its own conversation (people alone together as Teams does it), or the dialog refuses the mix before anything goes, with a word
- [ ] #2 When some targets fail, the person is told which ones did not get it; none is sent twice on a retry
- [ ] #3 Tests: two chats; a chat and a person; a channel and a chat; one target failing. Each red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed in the code (coordinator, 2026-12-24); not yet reproduced live.
<!-- SECTION:NOTES:END -->
