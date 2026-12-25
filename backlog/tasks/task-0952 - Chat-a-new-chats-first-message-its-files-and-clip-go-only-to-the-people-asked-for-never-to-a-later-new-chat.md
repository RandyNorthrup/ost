---
id: TASK-0952
title: >-
  Chat: a new chat's first message, its files and clip go only to the people
  asked for, never to a later new chat
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-22T01:07:00Z'
updated_date: '2026-12-25T19:59:00Z'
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
- [x] #1 A new chat's first message, files and clip are sent only into the chat made for the people (and topic) they were written for
- [x] #2 A failed or refused creation gives the message, files and clip back in the New chat form; nothing is kept for a later chat
- [x] #3 Tests with a failing, a refusing and an overlapping creation; red drill: the old slot sends test2's message to test1
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Restored at the 2026-12-25 backlog collection: this file was taken off main on 2026-12-21 to travel with its fix's PR, which didn't carry it. Shipped in #849 (89e1e31a1, release/0.6.1; v0.6.1).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new chat's first message, files and clip are bound to the request they were written for (NewChatFirstMessages, by the person's mri or the oids, one entry per request) and sent only on ChatBackend::new_chat_answered for that request, into the chat it made (#1). A refused or failed creation gives them back in the New chat form, and nothing waits for a later chat; newGroupMessage and newChatAsked are gone (#2). tst_new_chat_first_messages.qml covers a failed, a refused and overlapping creations; the red drill (the old slot) fails 5 of 8, sending test2's message into test1's new chat (#3). Actions runs 50947807057 and 50947806201. Shipped in #849, v0.6.1.
<!-- SECTION:FINAL_SUMMARY:END -->
