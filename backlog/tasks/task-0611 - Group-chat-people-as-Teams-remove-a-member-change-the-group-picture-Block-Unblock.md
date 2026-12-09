---
id: TASK-0611
title: >-
  Group chat people as Teams: remove a member, change the group picture,
  Block/Unblock
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T12:01:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/parity/chat.md §5, §7; docs/spec/chat-list-and-header.md §5.4 table rows 8 and 15, §5.4a rules):
- In a group chat of 3 or more, a member's row in the roster popover offers Remove from chat (confirmation; a ThreadActivity/DeleteMember row follows).
- Change the group picture (group chats).
- Block / Unblock in a 1:1 chat's menu (canBlock: enableSimpleCollabBlockChat plus federation and in-org blocking rules) and Block bot conversation / Unblock bot conversation in bot chats; a blocked person's chat hides the call controls.

Gap items: docs/parity/gaps-chat-messages.md §A9 (Block), §B4 (2).

Built so far: Add people with Teams' history options (AddPeopleDialog.qml:44), Leave and Remove chat history (TASK-0045, TASK-0075), the roster popover (Conversation.qml:5730-5750), Manage apps / Set workflows / Report a concern.

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Remove from chat works from the roster for chats of 3+ and shows Teams' control row
- [ ] #2 The group picture can be changed and shows for every member as in Teams
- [x] #3 Block / Unblock (1:1) and Block bot conversation follow Teams' availability rules and take effect on the service
- [ ] #4 Live check with the test accounts against Teams desktop on testpc1/testpc2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AC #3 (chat list part, TASK-0608–0610's PR): Block / Unblock comes last in a 1:1 chat's ··· menu, only with someone outside the org (Teams' canBlock; an in-org 1:1 has none, checked on Teams web as OST Test 3), using the blocked people list. Block bot conversation was already in AppRail.
<!-- SECTION:NOTES:END -->
