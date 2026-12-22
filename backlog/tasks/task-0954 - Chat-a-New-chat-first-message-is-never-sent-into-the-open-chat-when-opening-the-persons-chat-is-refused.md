---
id: TASK-0954
title: >-
  Chat: a New chat first message is never sent into the open chat when opening
  the person's chat is refused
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
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Main.qml (New chat onChat) calls chatBackend.openChatWith(oid, name) and then sendFirstMessages(message), which sends into conversation.chatId. On main, ChatBackend::open_chat_with returns without opening for a person a meeting masks (TASK-0642) or with no config, so the message goes to the chat that was open (possibly the meeting chat). Directory search isn't masked, so the person may be pickable. v0.6.0 lacks the mask check (only the no-config return). Main only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A New chat first message is sent only into that person's chat; when the open is refused the form keeps the message with an error
- [ ] #2 Test with a refusing backend; red drill: the old code sends test2's message into test1's open chat
<!-- AC:END -->
