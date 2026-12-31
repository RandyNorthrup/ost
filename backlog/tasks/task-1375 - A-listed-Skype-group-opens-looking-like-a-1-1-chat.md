---
id: TASK-1375
title: A listed Skype group opens looking like a 1:1 chat
status: Done
assignee:
  - '@lander2-agent'
created_date: '2026-12-28T02:43:00Z'
updated_date: '2026-12-28T08:40:00Z'
labels:
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A group chat made in Skype has an id that ends in @thread.skype. The chat list shows it since TASK-1317 and knows it as a group, but the window goes by the id's ending @thread.v2 in six places and takes it for a 1:1 chat. By the code, what a person sees: the header has the 1:1 chat's call button instead of the group's, no member count and no button to name the group; the chat can't be picked in the share form; nothing says that you are no longer a member; the search preview shows one person's picture. The places: Main.qml chatIsGroup and notMember, ChatWindow.qml isGroup, CoreAppWindow.qml isGroup, SearchPreview.qml isGroup and the picture's group, ShareForm.qml chats. Read in the code while doing TASK-1352, not seen: no account of ours has such a group. Personal accounts only: in a work tenant only teams' old channels have such ids.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A listed Skype group opens as a group chat in the main window, in a window of its own, in an app's window and in the search preview
- [x] #2 It can be picked in the share form, and a Skype group you are no longer a member of says so
- [x] #3 The window asks the chat list's row or the backend, which use the engine's one rule (is_group_chat_id); no second copy of the ending in QML
- [x] #4 An old team channel with the same ending stays a channel, and a 19:uni01_ 1:1 chat stays a 1:1 chat
- [x] #5 A flow with a Skype group in the mock's chat list, red on the code before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One question for the window, chatStore.isGroup: the chat's row, else the backend's isGroupThread. 2. Use it in the six places; the share form reads its row. 3. A QML test for the two windows, the preview and the share form, a unit test for the rule, a flow for the main window. 4. Drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence, 2026-12-28 (cloud machine, on main b2b4ac42b): all 1705 desktop tests, both clippy runs and the flow skype-group ten times out of ten.
- #1, #4: the flow for the main window; tst_skype_group_shown.qml for a window of its own, an app's window and the search preview, each with a Skype group and a 1:1 chat with a thread's id, the preview also with an old channel's thread. Qt 6.10 and 6.11.
- #2: the flow's last step and the QML test's share form; the flow's second chat says that you are not a member.
- #3: chatStore.isGroup asks the row, else isGroupThread, which is is_group_chat_id; a_chat_no_row_tells_of_is_a_groups_by_its_id holds nine ids against it.
- #5: with chatStore.isGroup back to the ending the flow is red at its first chat, with the no-longer-a-member rule back at its second, with the share form's back at its last step.
- The QML test with the code before (ChatWindow, CoreAppWindow, SearchPreview, ShareForm): the Skype group is red in both windows, the preview and the share form, and so is the 1:1 chat in the preview. With a fault in isGroupThread the unit test is red.
Not tried with a live account: none of the test accounts has a group chat made in Skype.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A group chat made in Skype opens as a group in every window and in the search preview, can be shared to, and says when you are no longer in it. The window has one question for it, chatStore.isGroup: the chat's row answers, else the backend with the engine's rule.
<!-- SECTION:FINAL_SUMMARY:END -->
