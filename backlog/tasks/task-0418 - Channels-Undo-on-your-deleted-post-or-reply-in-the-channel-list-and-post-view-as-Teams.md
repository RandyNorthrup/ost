---
id: TASK-0418
title: >-
  Channels: Undo on your deleted post or reply in the channel list and post
  view, as Teams
status: Done
assignee:
  - '@t416'
created_date: '2026-12-01T10:19:00Z'
updated_date: '2026-12-01T16:21:00Z'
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
- [x] #1 Your deleted post or reply in a posts channel's list and post view shows Undo as Teams desktop does (position, style, when it shows), checked side by side
- [x] #2 Undo brings the message back in both views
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

- Live (testpc1 WSL, this branch's harness build, OST Test 3, --undo-mention-test). OST Test 3 posted "OST TEST 416 OST undo post <time>" in OST test channel and replied "OST TEST 416 OST undo reply <time>", deleted the reply, then the post, then restored both with their Undo buttons:
  - List, reply deleted: Undo at 245.1/144.7 in the card, with the tombstone at 48/144.7. Teams: 238.3/144.7. The 7 px are the tombstone's own width in WSL's font (195 against Teams' 188 in Segoe UI). 14 px semibold, underlined, #4F52B2.
  - List, post deleted: the trash can row, and Undo at 255.1/76 (Teams 248.3/76). The reply's Undo is at 245.1/117.7 (Teams 238.3/117.7).
  - Post view (Followed threads), both deleted: the deleted post now draws as Teams' tombstone row (trash can, no subject or reactions), with Undo on both. In that 212 px card the tombstone wraps beside its Undo.
  - Undo on the reply restored it (deleted false), then Undo on the post restored the post. The list shows both again, with no Undo left.
  - Teams on winpc (ost-test1) shows OST Test 3's deleted post and reply as tombstones without Undo, and both restored after OST's Undo. Undo is only for the client that deleted the message, as in Teams.
  - The leftovers of earlier runs were restored (--undo-restore). Two earlier test posts stay, undeleted.
- Teams side (winpc, ost-test1 own messages "OST TEST 416 undo post" / "OST TEST 416 undo reply"): deleted and restored in the list and in the post view. Every delete was of my own messages, and all were restored.
- Unit tests: undo_only_for_a_recent_delete_made_here, run on testpc1.
- Not verified: the day limit (Teams' KE; unit-tested only); Undo across a restart (Teams keeps canBeUndeleted in its local store, while OST keeps it for the session, like its chats); Urgent and cross-posted posts (unit-tested only); the dark and high-contrast colours.

- Rebased on TASK-0417 (#135), which keeps reply boxes outside the cards: rechecked live on testpc1. Undo beside the reply's and the post's tombstones in the list (245.1/144.7, 255.1/76, unchanged) and in the post view, and both restored.
- The stray "OST TEST 416 OST undo reply" from an early harness run (client message id 1168586569365011003, under the post's client id 1904566942414603593) never reached the service: the chat service answered CONVERSATION_DELETED and it stayed as a failed send in testpc1's test3 outbox (~/.local/state/ost/outbox-test3.json), which OST showed under "Earlier post". Removed that one entry. Teams never showed it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
**Research** (Teams desktop 26304 on winpc, ost-test1 deleting and restoring its own "OST TEST 416 undo post" / "OST TEST 416 undo reply" in OST test channel and in that post's view):
- Undo (`message-undo-delete-btn`) shows while `deletionInfo.canBeUndeleted`. Only the client that deleted the message sets it. It isn't set for Urgent, scheduled, targeted or cross-posted messages, and it is cleared a day after the delete.
- Requests: `DELETE …/messages/{id}?behavior=softDelete`, and for Undo `DELETE …/messages/{id}/properties?name=deletetime` with `{"deletetime":null}`.
- Measured (CSS px):
  - The Undo text is 2 after the tombstone's end, on its line: 14/20 semibold, underlined, rgb(79,82,178), rgb(68,71,145) on hover.
  - A reply's tombstone is 48 in.
  - A deleted post keeps its header, with the trash can at 18/76 and the text at 58/76.
  - The post view looks the same.

**Cause.** The channel list and post view drew your deleted post or reply as the tombstone only. The only Undo was the chat's and Discover's, keyed on "deleted and mine". Since channels and post threads keep tombstones (TASK-0409/0410), Discover would also offer Undo on your replies deleted elsewhere.

**Fix.**
- Backend:
  - `deleted_here` now keeps when each message was deleted.
  - `MessageView.undoable` (`api::messages::undoable`: deleted here less than a day ago, not Urgent or cross-posted) is set in `load_messages` and `load_thread`.
  - Undo sends Teams' body.
- `UndoDeleteButton.qml` after the tombstone, in `ChannelPosts` (post and reply) and `PostThread` (post and reply).
- `PostThread` draws a deleted post as Teams' tombstone row: trash can, no subject, reactions or menu, and the post ends at 108.
- Chats and Discover now use `undoable`.
<!-- SECTION:FINAL_SUMMARY:END -->
