---
id: TASK-0882
title: >-
  Chat list: pushed edits, reactions, deletes and file messages settle rows
  without reading the list
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-17T20:06:00Z'
updated_date: '2026-12-18T17:08:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/event_hub.rs
  - desktop/src/backend_chat.rs
  - desktop/src/backend_chat_logic.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-measure (2026-12-17 19:05 UTC, OST Test 2 receiving a 5-minute scripted burst in a 1:1 chat): OST read the chat list 6 times (18 requests: CSA, the aggregator and the chat service each time); Teams 26304 read it 0 times. Each followed a push the list read decision (push_list_read) leaves to a read: an edit, a reaction or a delete (MessageUpdate, the Thread class: a read at most every 30 s) and a new file message (not carried whole: a read within 10 s). The push carries what the row would show: a reaction changes nothing a row shows, an edit or a delete of an older message leaves the row's newest message as it is, an edit of the newest message carries its new content, and a file message carries what the row's preview is made from (row_preview).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A pushed reaction, or an edit or a delete of a message older than the row's newest, reads nothing for the list
- [x] #2 A pushed edit of the row's newest message updates its preview from the push, as a list read would show it, and reads nothing
- [x] #3 A new file message carried in a push updates its row as a text message does (time, sender, preview, order) and reads nothing
- [x] #4 Anything else a row shows (a topic, members, a delete of the newest message, a hide or a mute elsewhere) still reads the list as before; tests cover each case
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- event_hub: ChatPush::message_changes (a person's text, rich text or file message edited, deleted or reacted to, numbered, with its arrival time, in a chat); list_changes leaves those out. ChatPush::row_messages = whole_messages plus files (row_preview makes a row's preview from the message alone).
- chat_logic::settle_message_changes: a reaction, or an edit or delete of a message older than the row's newest, changes nothing; an edit of the newest updates the preview. A delete of the newest, a newer message, or no row shown as it is reads the list as a thread change did. A chat whose push is only settled changes keeps its unread state.
- The per-minute push line counts them (settled).
- Finding for TASK-0849 AC #2: the 19:05 run drew a 429 (Retry-After 180) on GET /v1/users/ME/properties at 19:08:58 UTC after 22 chat-service requests in a minute; OST reads that endpoint 10 times at start and once per list read, Teams 0 times. A shared, briefly kept user-properties read is the next step (after TASK-0881).
- Tests: edits_deletes_reactions_and_files_are_settled_from_the_push; pushed_edits_reactions_and_deletes_settle_rows.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pushed edits, reactions, deletes and file messages settle the chat list's rows without a list read: a reaction, or an edit or a delete of a message older than the row's newest, changes nothing a row shows; an edit of the newest updates its preview from the push (row_preview, as a list read makes it); a new file message updates its row as a text message does. A delete of the newest message, topic or member changes, a hide or a mute elsewhere still read the list. An edit settled while a list read is under way reads the list once more after it.

Why: TASK-0849's 2026-12-17 19:05 UTC re-measure read the chat list 6 times (18 requests) in the scripted burst, and drew a 429 (Retry-After 180) on GET /v1/users/ME/properties right after the file message's list read; Teams 26304 read it 0 times. The 21:38 UTC re-measure with this branch: 0 list reads, 9 message changes settled, no 429.

Tests: edits_deletes_reactions_and_files_are_settled_from_the_push; pushed_edits_reactions_and_deletes_settle_rows. GitHub: clippy clean, 4428 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
