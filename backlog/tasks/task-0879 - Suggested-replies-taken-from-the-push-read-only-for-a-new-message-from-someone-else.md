---
id: TASK-0879
title: >-
  Suggested replies: taken from the push, read only for a new message from
  someone else
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-17T19:19:00Z'
updated_date: '2026-12-17T20:18:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - desktop/qml/Conversation.qml
  - src/api/smart_replies.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-measure (2026-12-17 19:05 UTC, OST Test 2, the open 1:1 receiving a 5-minute scripted burst): 42 of OST's 86 chat-service requests were the open conversation read for its suggested replies (quickReplyAugmentation): Conversation.qml asks 2.5 s, 5 s and 5 s after the newest message changes, and an edit or a reaction applied in place (#726) changes the newest message too. Teams 26304 made no such read: Cortana writes the property and the chat service pushes the conversation update.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Suggested replies carried by a pushed conversation update (properties.quickReplyAugmentation) of the open chat are shown with no read
- [x] #2 The conversation is read for them only when the newest message from someone else is a new one (its id), never after an edit, a delete or a reaction
- [x] #3 Tests cover the push carrying them and the read asked only for a new message
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- event_hub ChatPush::suggested_replies (ConversationUpdate properties.quickReplyAugmentation); the open chat shows the set from the push (on_pushed_suggested_replies, the same parse as a read).
- SmartReplyAsk.qml holds the ask rule: only after a new message id from someone else, at most 3 asks, none once the push brought that message's set; none for an edit, a delete, a reaction, your own message, a channel, or the newest message on opening.
- Tests: a_conversation_update_carries_its_suggested_replies; desktop/tests/tst_smart_reply_ask.qml (5 cases). GitHub: clippy clean, 4427 tests pass.
- Re-measure: in TASK-0849's 2026-12-17 21:38 UTC run.
<!-- SECTION:NOTES:END -->
