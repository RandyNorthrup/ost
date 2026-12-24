---
id: TASK-1083
title: 'New chat: a first message still waiting to go says so, and a quit keeps it'
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-24T07:06:00Z'
labels:
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A New chat form's second and later messages wait in Main's in-memory queue for the chat's box (Conversation.sendKept): one with a clip until the box holds nothing of yours, the others while you write in the box. Nothing on screen says that a message you already pressed Send on hasn't gone, and a quit loses the queue.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While any first message waits for a chat, that chat shows a line above its compose box, A message is waiting to be sent, gone once none waits
- [ ] #2 On quit, messages still waiting go into the New chat form's draft or the chat's draft (with their files and clip) instead of being lost; checked with a restart
- [ ] #3 QML tests for the line and for the quit path, each with a red drill
<!-- AC:END -->
