---
id: TASK-0611
title: >-
  Group chat people as Teams: remove a member, change the group picture,
  Block/Unblock
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-10T07:44:00Z'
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
- [x] #1 Remove from chat works from the roster for chats of 3+ and shows Teams' control row
- [x] #2 The group picture can be changed and shows for every member as in Teams
- [x] #3 Block / Unblock (1:1) and Block bot conversation follow Teams' availability rules and take effect on the service
- [x] #4 Live check with the test accounts against Teams desktop on testpc1/testpc2
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Remove from chat: keep the People flyout behind the confirmation, as Teams.
2. Group picture: Teams' Change profile picture dialog (presets, Upload, Emoji, the merged picture), PUT/DELETE {mt}/beta/threads/{thread}/properties/picture, pictureV2 for the chat's own picture, refresh on PictureUpdate.
3. AC3 Block/Unblock: done by the chat-list PR (ChatList.qml).
4. Live check on testpc1 WSL against Teams web and Teams desktop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Remove from chat keeps the People list behind the confirmation as Teams.
- Group picture: Teams' dialog measured on Teams web (600x600, presets from evergreen-assets groupchatavatar, Upload with its success bar, the Emoji page, the merged picture); saves captured: preset/emoji PNG with imageBgColor=0xF0F0F0, an upload as is with its own type, DELETE for the merged picture. pictureV2 shows the chat's own picture; the photo cache is keyed by it and refreshed when it changes.
- Live (testpc1 WSL, --chat-details-test): the chat's own picture in the header, list and dialog; Teams desktop on testpc2 shows the same picture.
- AC3 (Block / Unblock) is done by the chat list PR (ChatList.qml), as agreed with the coordinator.

- AC3 (Block / Unblock, Block bot conversation) is the chat list agent's, built in ChatList.qml by the chat-list PR (agreed with the coordinator); checked here as done by that PR.
- Teams web: the merged picture's choice is "Reset to default" and saves with DELETE (captured). The test chat "OST TEST 0611 picture" was reset and left (history removed) after the checks.

- AC #3 (chat list part, TASK-0608–0610's PR): Block / Unblock comes last in a 1:1 chat's ··· menu, only with someone outside the org (Teams' canBlock; an in-org 1:1 has none, checked on Teams web as OST Test 3), using the blocked people list. Block bot conversation was already in AppRail.
- (Correction) The chat picture's cache file keeps the chat's key; a note of the picture it shows is checked when the thread is read, and each drop gives its URL a new generation mark.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Group chat people as Teams desktop.

Changes:
- Remove from chat keeps the People list behind the confirmation.
- Change profile picture: Teams' dialog (presets, Upload, Emoji, Reset to default) with Teams' PUT/DELETE as captured; the chat's own picture via pictureV2, cached by that picture and refreshed whenever it changes.
- AC3 (Block/Unblock) by the chat-list PR.

Tests: directory preset files, photo targets; harness --chat-details-test live on testpc1 WSL (PR #354).
<!-- SECTION:FINAL_SUMMARY:END -->
