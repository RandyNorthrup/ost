---
id: TASK-0879
title: >-
  Suggested replies: taken from the push, read only for a new message from
  someone else
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-17T19:19:00Z'
updated_date: '2026-12-18T16:27:00Z'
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
- [x] #2 After the chat opens, the conversation isn't read for suggested replies: they come from the push, as Teams 26304 reads none during a burst of messages, edits and reactions
- [x] #3 Tests cover the push carrying them
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- event_hub ChatPush::suggested_replies (ConversationUpdate properties.quickReplyAugmentation); the open chat shows the set from the push (on_pushed_suggested_replies, the same parse as a read).
- First version: SmartReplyAsk.qml asked only after a new message id from someone else (at most 3 asks, none once the push brought the set). GitHub: clippy clean, 4427 tests pass.
- 2026-12-17 21:38 UTC re-measure (main with #726 and this branch, among others): no conversation update with quickReplyAugmentation was pushed, and OST still read the conversation 21 times (3 per new message from someone else); Teams 26304 read none. The timed reads go: suggestions are read on opening the chat and otherwise come from the push. SmartReplyAsk.qml and its QML test go with them.
- Tests: a_conversation_update_carries_its_suggested_replies.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Suggested replies come from the push: a pushed conversation update's quickReplyAugmentation is shown in the open chat with no read (event_hub ChatPush::suggested_replies, on_pushed_suggested_replies). After the chat opens, the conversation is no longer read for them on a timer; the open's read stays.

Why: in TASK-0849's 2026-12-17 19:05 UTC re-measure, 42 of OST's 86 chat-service requests in the scripted burst were these reads (2.5, 5 and 5 s after the newest message changed, edits and reactions included); with an ask-only-for-a-new-message rule the 21:38 UTC re-measure still read 21 times, no set was pushed, and Teams 26304 read none.

Tests: a_conversation_update_carries_its_suggested_replies. GitHub: clippy clean, 4427 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
