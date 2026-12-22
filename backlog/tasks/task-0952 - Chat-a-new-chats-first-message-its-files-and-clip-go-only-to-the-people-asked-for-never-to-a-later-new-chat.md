---
id: TASK-0952
title: >-
  Chat: a new chat's first message, its files and clip go only to the people
  asked for, never to a later new chat
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-22T01:07:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Main.qml newGroupMessage / newChatAsked is one window-wide slot for every async chat creation (createGroupChat, startExternalChat); onGroupChatCreated(id) sends it into whichever new chat finishes, and it is cleared only on refusal, never on a network or server failure. A group chat A+B with message X that fails keeps X; a later Teams free 1:1 (a profile card's Call to someone never chatted with: startExternalChat) sends X, with its files and clip, to that person. Two new chats asked for quickly can swap messages. In v0.6.0 and main; for 0.6.1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new chat's first message, files and clip are sent only into the chat made for the people (and topic) they were written for
- [ ] #2 A failed or refused creation gives the message, files and clip back in the New chat form; nothing is kept for a later chat
- [ ] #3 Tests with a failing, a refusing and an overlapping creation; red drill: the old slot sends test2's message to test1
<!-- AC:END -->
