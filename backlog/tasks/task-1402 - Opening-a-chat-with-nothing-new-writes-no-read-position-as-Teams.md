---
id: TASK-1402
title: Opening a chat with nothing new writes no read position, as Teams
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-28T11:22:00Z'
updated_date: '2026-12-31T18:18:00Z'
labels:
  - performance
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST writes your read position (a PUT of the conversation's consumptionhorizon) at every open of a chat, also when nothing in it is new. That is on purpose since TASK-0485: an open forgets the chat's mark, so that a chat you marked as unread is read again when you open it.

Teams doesn't: on 2026-12-28 11:18 UTC five group chats with nothing new were opened in it, each twice, every open confirmed by the chat's title on screen. Each open sent one request, a read of the read horizons, and none of the ten wrote a read position. In OST the same open, with everything of the chat kept, sends two: that read and the write.

Leave the write out when the chat's row already says that you have read up to its newest message and no "Mark as unread" stands on it. When the row's state isn't known, write it as today: a write too many costs a request, a missing one leaves a read chat unread on your other devices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Opening a chat whose row says it is read up to the newest message, with no "Mark as unread" on it, writes no read position; when the state of the row is not known it is written as before
- [x] #2 It is still written, each with a test: a message that arrives while the chat opens; a chat marked as unread in OST, and one marked in Teams; after an earlier write that failed, at the next open
- [x] #3 A chat that was read further on another device meanwhile is not set back, with a test
- [ ] #4 Meeting chats and channels each follow their own rule in Teams: read in Teams, written down here, with tests
- [ ] #5 Counted live beside Teams: a second open of a chat with nothing new sends one request, as in Teams
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What Teams does (26334, the shared worker, read 2026-12-28 and 2026-12-31): setConsumptionHorizon writes unless the conversation's own horizon is known, is at or past the newest message and isn't one whose write failed (kept as a "lie" on the conversation, so the next open writes again). Chats, group chats and meeting chats take that one way (L1). A channel has a second horizon for its list of threads (rclch) under the same rule. "Mark as unread" is a property of its own (consumptionHorizonBookmark), written apart from the horizon.

In OST (src/api/read_marks.rs): a chat's state comes from its row in the chat list, this run's own writes and the pushes that name its properties. An open writes nothing when the row says it is read to its end, no bookmark stands, no push was lost since the list was read and nothing has changed since; anything not known is written as before. OST clears a "Mark as unread" by a horizon written after it, so it writes with one standing where Teams clears the bookmark. A chat read further on another device is written as far as it was read there, never less. Meeting chats go the same way as in Teams. Opening a channel writes no position in OST, before and after this: only its threads' own read state is written (set_thread_read), which this leaves alone.

The read positions the "Last read" line starts from go with the sign-in too (messages.rs, `forget_read_positions`): an account that signs in after another one has its own, from its own chat list. Test: `the_last_read_line_starts_fresh_after_a_sign_out` (two accounts, one chat in common).

Built so far (#1666): #1 to #3, and #4 but for its tests: what Teams does is written down above, OST takes meeting chats the same way as others and writes nothing for a channel, but no test names a meeting chat or a channel yet. Open: those tests, and #5, the writes counted live beside Teams.
<!-- SECTION:NOTES:END -->
