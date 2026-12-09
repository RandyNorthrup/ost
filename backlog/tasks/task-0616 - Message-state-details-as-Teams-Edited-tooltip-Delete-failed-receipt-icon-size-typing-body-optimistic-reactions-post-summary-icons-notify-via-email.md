---
id: TASK-0616
title: >-
  Message state details as Teams: Edited tooltip, Delete failed, receipt icon
  size, typing body, optimistic reactions, post summary icons, notify via email
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T08:40:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §6, §7, §8, §10, §14, §18):
- "Edited" has the tooltip "Edited {{editTime}}".
- A failed delete shows "Delete failed".
- The status icon is 16 px at ≥480 (verify live; OST draws 12).
- The typing message body is contenttype "Application/Message".
- Reactions toggle optimistically and roll back on failure.
- Channel posts: the mention, importance and attachment icons after the reply summary; the new-post compose's "Also notify via email".

Gap items: docs/parity/gaps-chat-messages.md §C4 (2), §C5 (1), §C6 (1), §C8 (2), §D4 (1).

Built so far: Edited on every edited message (Conversation.qml:2826, 3186); a card's Updated; Teams' status tooltips (Conversation.qml:4428-4440); Typing with Teams' timing (desktop/src/backend.rs:6069-6071); reactions with limits (MessageHost.qml:139-141); announcements and cross-post (TASK-0044).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Edited shows Teams' tooltip
- [ ] #2 A failed delete shows Teams' Delete failed state
- [ ] #3 The status icon size matches Teams (measured)
- [ ] #4 Typing is sent with Teams' content type
- [ ] #5 A reaction shows at once and rolls back on failure
- [ ] #6 Post summaries carry Teams' icons and the new post compose has Also notify via email, sent as Teams sends it
- [ ] #7 Typing indicators aren't sent while editing, in reply chains, in channels, or in chats of ≤1 or >20 members (OST checks only the 20 s interval today: backend_chat.rs user_typing)
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the aria text "Call ended at {time} after {duration}" (no Accessible.name on call rows, Conversation.qml:2905-3060); paging through GET …/annotations
- [ ] #9 Control-message rows show the actor bold and clickable (opens their profile card), and pin / unpin and ShowChatHistory rows render as Teams
<!-- AC:END -->
