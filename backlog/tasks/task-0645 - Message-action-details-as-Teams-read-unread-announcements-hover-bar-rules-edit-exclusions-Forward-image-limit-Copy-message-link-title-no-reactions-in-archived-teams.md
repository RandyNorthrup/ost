---
id: TASK-0645
title: >-
  Message action details as Teams: read/unread announcements, hover bar rules,
  edit exclusions, Forward image limit, Copy message link title, no reactions in
  archived teams
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T02:54:00Z'
updated_date: '2026-12-09T11:56:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §11, §13, §14; docs/spec/message-actions.md; docs/spec/chat-list-and-header.md §5.4):
- Mark as read / Mark as unread on a chat announce "Chat marked as read" / "Chat marked as unread"; Mark as unread on a message announces "Message marked as unread".
- The hover bar shows only for a member, on a Delivered message, not pending or mid-move, with no other popover open; it closes on scroll and has a 1500 ms safe zone.
- Edit is offered on your own messages only, and not on Urgent, audio, Loop or deeplink messages (not just ignored on click).
- Forward is disabled for a message with more than maxForwardMessageImageCount (5) images.
- Copy link has the title/tooltip "Copy message link".
- canReact is false in archived teams: no reacting there.

Gap items: docs/parity/gaps-chat-messages.md §A9 Mark as read / Mark as unread, §D1 Visibility rules, §D3 Edit rules, Forward, Copy link, Mark as unread, §D4 Limits (all partial after the 2026-12-08 recheck).

Built so far: the hover bar, ··· and right-click menus (TASK-0043, desktop/qml/MessageHost.qml, HoverBar.qml); hover bar shown unless row/deleted/pending/failed/editing/selecting (Conversation.qml:4390-4391); Edit on own messages, Urgent ignored on click (MessageHost.qml:93, 248, 295); Forward (TASK-0373); Copy link (MessageHost.qml:254); Mark read/unread on chats and messages (TASK-0045, TASK-0485, src/api/msgactions.rs:519); the 20-reaction limit and 413 message (MessageHost.qml:139-141).

Priority from the gap list: P1. Created by the 2026-12-08 recheck of the parity audit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Mark as read / unread on chats and Mark as unread on messages make Teams' screen-reader announcements
- [ ] #2 The hover bar follows Teams' visibility rules, including membership and the 1500 ms safe zone
- [ ] #3 Edit isn't offered on Urgent, audio, Loop or deeplink messages
- [ ] #4 Forward is disabled above 5 images with Teams' reason
- [ ] #5 Copy link carries Teams' Copy message link title
- [ ] #6 Messages in an archived team can't be reacted to
- [ ] #7 Checked side by side with Teams desktop
- [ ] #8 More actions ▸ lists the installed apps' message actions, as Teams
- [ ] #9 Translation ▸ has Turn on auto-translation, Never translate {language} and Settings, each working as Teams
<!-- AC:END -->
