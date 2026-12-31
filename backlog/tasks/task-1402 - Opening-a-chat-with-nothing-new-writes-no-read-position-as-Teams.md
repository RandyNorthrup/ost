---
id: TASK-1402
title: Opening a chat with nothing new writes no read position, as Teams
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-28T11:22:00Z'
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
- [ ] #1 Opening a chat whose row says it is read up to the newest message, with no "Mark as unread" on it, writes no read position; when the state of the row is not known it is written as before
- [ ] #2 It is still written, each with a test: a message that arrives while the chat opens; a chat marked as unread in OST, and one marked in Teams; after an earlier write that failed, at the next open
- [ ] #3 A chat that was read further on another device meanwhile is not set back, with a test
- [ ] #4 Meeting chats and channels each follow their own rule in Teams: read in Teams, written down here, with tests
- [ ] #5 Counted live beside Teams: a second open of a chat with nothing new sends one request, as in Teams
<!-- AC:END -->
