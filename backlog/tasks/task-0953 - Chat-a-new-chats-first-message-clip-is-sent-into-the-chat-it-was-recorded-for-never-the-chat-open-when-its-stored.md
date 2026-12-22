---
id: TASK-0953
title: >-
  Chat: a new chat's first-message clip is sent into the chat it was recorded
  for, never the chat open when it's stored
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-22T01:08:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Conversation.qml adoptAndSend sets sendAfterClip for a first message with a clip; onStored calls sendCompose(), which sends with Rust send_with_clip into current_chat_id, read when the clip is stored. Conversation's onChatIdChanged doesn't clear sendAfterClip or compose.videoClip, so switching chats while the clip is processing may send it (with the other chat's restored draft) into that chat. To be settled with a test first (whether the draft restore clears the clip). v0.6.0 and main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test settles whether a chat switch during the clip's upload sends it elsewhere, on v0.6.0 and main
- [ ] #2 If so: the clip and its message are sent only into the chat they were written for (or given back), never the chat open when the upload ends
- [ ] #3 Red drill: the old behaviour sends test2's clip into test1's chat
<!-- AC:END -->
