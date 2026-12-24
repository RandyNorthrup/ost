---
id: TASK-0956
title: >-
  Chat: compose attachments, Urgent, schedule and app cards don't carry into the
  next chat's compose box
status: To Do
assignee: []
created_date: '2026-12-22T01:09:00Z'
labels:
  - chat
  - bug
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Conversation.qml onChatIdChanged drops only linked cloud cards. Cloud-picker attachments, compose.videoClip, importance (Urgent), scheduleAt and message-extension app cards stay in the box when you switch chats and are sent with the next Send there. In v0.6.0 the reply quote is passed as JSON (so A's quote is sent in B) and local pendingFiles carry over too; main keys files by chat and re-looks the quote up in the current chat. PostThread resetCompose clears quote and files, not importance, schedule or clip.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each chat's compose box keeps its own attachments, importance, schedule, clip and app card (or drops them on switch), never another chat's
- [ ] #2 Tests for each value across a switch
<!-- AC:END -->
