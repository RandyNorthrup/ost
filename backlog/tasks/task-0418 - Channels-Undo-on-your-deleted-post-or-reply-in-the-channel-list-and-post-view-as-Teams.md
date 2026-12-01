---
id: TASK-0418
title: >-
  Channels: Undo on your deleted post or reply in the channel list and post
  view, as Teams
status: In Progress
assignee:
  - '@t416'
created_date: '2026-12-01T10:19:00Z'
updated_date: '2026-12-01T13:12:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0410 (2026-12-01, Teams desktop 26304 on winpc). After ost-test1 deleted its post "OST TEST 410 deleted post" in OST Test Team > General, Teams' list showed the tombstone with an Undo button after it (message-undo-delete-btn, 14 semibold #4F52B2, 4 after the text; shown while deletionInfo.canBeUndeleted, for your own messages, not Urgent or cross-posted ones). OST's channel list (ChannelPosts) and post view (PostThread) show your deleted post or reply as the tombstone only. Built so far: Undo for messages deleted this session in chats (Conversation) and Discover (DiscoverView), backend undoDeleteMessage; tombstones in the channel list (TASK-0410) and post view (TASK-0409).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Your deleted post or reply in a posts channel's list and post view shows Undo as Teams desktop does (position, style, when it shows), checked side by side
- [ ] #2 Undo brings the message back in both views
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304: deletionInfo.canBeUndeleted (set by this client on delete, a day, not Urgent/cross-posted), message-undo-delete-btn geometry and request.
2. Backend: deleted_here keeps the time; MessageView.undoable (api::messages::undoable) marked on load; undelete body as Teams.
3. QML: UndoDeleteButton after the tombstone in ChannelPosts (post, reply) and PostThread (post, reply); PostThread's deleted post as Teams' tombstone row; chat and Discover use undoable.
4. Harness --undo-mention-test; live check against Teams on winpc; unit tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams desktop 26304 on winpc, OST test channel pop-out and its post view, "OST TEST 416 undo post" / "OST TEST 416 undo reply" by ost-test1): Undo (message-undo-delete-btn, module 4584) shows while deletionInfo.canBeUndeleted, which only the deleting client sets (updateMessageDeletionInfo: not Urgent, scheduled, targeted or cross-posted) and the resolver clears a day after the delete time (KE: 864e5 ms); the channel tombstone (395276) also needs your own message (or an admin delete) and not cross-posted. Requests: DELETE …/conversations/{channel}/messages/{id}?behavior=softDelete, Undo = DELETE …/messages/{id}/properties?name=deletetime with {"deletetime":null}.
- Geometry (CSS px, card-relative, list and post view alike): reply tombstone text 48 in, Undo text 2 after its end (button 38.8 x 24, text 34.8 wide), 14/20 semibold, underlined, rgb(79,82,178), hovered rgb(68,71,145). Deleted post: trash can 18/76, tombstone 58/76, Undo 2 after; the post's part ends at 108; the same in the post view (Open conversation in new window).
- Fix: deleted_here keeps when (Instant); MessageView.undoable from api::messages::undoable (deleted here within a day, not urgent or cross-posted), marked in load_messages and load_thread; UndoDeleteButton.qml in ChannelPosts (post, reply) and PostThread (post, reply); PostThread draws a deleted post as Teams' tombstone row (trash can, no subject, reactions or menu); chats and Discover use `undoable` (Discover showed Undo on your replies deleted elsewhere since post threads keep tombstones); undelete body as Teams'.
<!-- SECTION:NOTES:END -->
