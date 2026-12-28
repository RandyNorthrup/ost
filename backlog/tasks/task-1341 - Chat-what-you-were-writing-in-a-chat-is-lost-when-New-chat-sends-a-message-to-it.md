---
id: TASK-1341
title: >-
  Chat: what you were writing in a chat is lost when New chat sends a message to
  it
status: To Do
assignee: []
created_date: '2026-12-27T19:32:00Z'
labels:
  - bug
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
You write something in a chat and don't send it. Then you send a message to the same person or group from New chat. New chat's message goes through that chat's compose box, and what you had been writing there is gone: the box is empty afterwards, and so is the chat's kept draft.

Found while going over the places that replace the box's content for TASK-1083. Shown by a test on its branch (text only); main has the same lines (Conversation.qml, adoptAndSend). 0.6.9 has it too. No privacy or security matter.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What you were writing in a chat is still in its compose box after New chat has sent a message to that chat: text, formatting, pictures, files, cloud files, a clip, the quote, the delivery option and the time
- [ ] #2 The message New chat sends goes out alone: nothing of what you were writing goes with it
- [ ] #3 The same while New chat's message waits for its video clip, and when it can't be sent
<!-- AC:END -->
