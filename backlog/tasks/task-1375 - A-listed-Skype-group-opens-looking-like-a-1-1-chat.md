---
id: TASK-1375
title: A listed Skype group opens looking like a 1:1 chat
status: To Do
assignee:
  - '@lander2-agent'
created_date: '2026-12-28T02:43:00Z'
labels:
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A group chat made in Skype has an id that ends in @thread.skype. The chat list shows it since TASK-1317 and knows it as a group, but the window goes by the id's ending @thread.v2 in six places and takes it for a 1:1 chat. By the code, what a person sees: the conversation has no Leave and no Meet now and offers to remove the history as in a 1:1 chat, the picture is one person's, the chat can't be picked in the share form, and nothing says that you are no longer a member. The places: Main.qml chatIsGroup and notMember, ChatWindow.qml isGroup, CoreAppWindow.qml isGroup, SearchPreview.qml isGroup and the picture's group, ShareForm.qml chats. Read in the code while doing TASK-1352, not seen: no account of ours has such a group. Personal accounts only: in a work tenant only teams' old channels have such ids.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A listed Skype group opens as a group chat in the main window, in a window of its own, in an app's window and in the search preview
- [ ] #2 It can be picked in the share form, and a Skype group you are no longer a member of says so
- [ ] #3 The window asks the chat list's row or the backend, which use the engine's one rule (is_group_chat_id); no second copy of the ending in QML
- [ ] #4 An old team channel with the same ending stays a channel, and a 19:uni01_ 1:1 chat stays a 1:1 chat
- [ ] #5 A flow with a Skype group in the mock's chat list, red on the code before
<!-- AC:END -->
