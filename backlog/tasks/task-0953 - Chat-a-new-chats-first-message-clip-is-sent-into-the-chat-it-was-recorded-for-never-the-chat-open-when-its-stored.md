---
id: TASK-0953
title: >-
  Chat: a new chat's first-message clip is sent into the chat it was recorded
  for, never the chat open when it's stored
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-22T01:08:00Z'
updated_date: '2026-12-25T19:59:00Z'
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
- [x] #1 A test settles whether a chat switch during the clip's upload sends it elsewhere, on v0.6.0 and main
- [x] #2 If so: the clip and its message are sent only into the chat they were written for (or given back), never the chat open when the upload ends
- [x] #3 Red drill: the old behaviour sends test2's clip into test1's chat
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Restored at the 2026-12-25 backlog collection: this file was taken off main on 2026-12-21 to travel with its fix's PR, which didn't carry it. Shipped in #857 (2601e65f7, release/0.6.2; v0.6.2).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Settled (#1): a chat switch while a first message's clip was stored sent the clip, with the open chat's own text, from the box of the chat then open, in v0.6.0 and v0.6.1. Fixed (#2): each chat keeps its own waiting message (text, pictures, quote, Urgent, schedule, clip), and when the clip is stored exactly that message goes to its own chat; it's held per account, dropped at sign-out and with a removed chat, and a recording made for another chat goes to that chat. tst_first_message_clip.qml (33), tst_clip_boxes.qml (5), backend_chat_clip_tests.rs (4); 11 red drills, among them one slot for all chats and a clip uploaded for the open chat, each failing its intended test (#3). Shipped in #857, v0.6.2.
<!-- SECTION:FINAL_SUMMARY:END -->
