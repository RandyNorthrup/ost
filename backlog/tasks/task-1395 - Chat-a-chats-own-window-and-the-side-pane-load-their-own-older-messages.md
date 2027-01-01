---
id: TASK-1395
title: 'Chat: a chat''s own window and the side pane load their own older messages'
status: To Do
assignee: []
created_date: '2026-12-28T08:50:00Z'
labels:
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Scrolling up to the oldest message shown, or opening a link to an older one, asks for the older page of the chat open in the main window (load_older_messages reads current_chat_id, and messagesHasOlder and messagesLoadingOlder are that chat's too). In a chat's own window or in the side pane the window's own chat gets no older messages that way, and the main window's chat reads a page nobody asked for. Nothing is sent or shown in the wrong chat. Found by reading Conversation.qml and backend_chat.rs, not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a chat's own window and in the side pane, scrolling up loads that chat's older messages, and the main window's chat stays as it is. Tested with a red drill
- [ ] #2 A link to an older message opened there is found the same way. Tested with a red drill
- [ ] #3 What Teams does at the top of a pop-out's list is checked, and OST does the same
- [ ] #4 Checked live with test accounts
<!-- AC:END -->
