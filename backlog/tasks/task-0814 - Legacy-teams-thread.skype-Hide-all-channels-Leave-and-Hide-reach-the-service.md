---
id: TASK-0814
title: >-
  Legacy teams (@thread.skype): Hide all channels, Leave and Hide reach the
  service
status: To Do
assignee: []
created_date: '2026-12-15T04:14:00Z'
labels:
  - desktop
  - chat
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub #614 (pbjorklund): for a legacy team whose thread id ends in @thread.skype, Hide all channels and Leave in TeamMenu.qml, and the Hide on its General channel, did nothing and said nothing: channel_action (backend_chat.rs) returned early unless the thread ended in @thread.tacv2. Group chats can also end in @thread.skype, so the team list has to tell a legacy team's thread from a chat's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hide all channels, Leave team and a channel's Hide / Show reach the service for a legacy team (@thread.skype) that the team list names
- [ ] #2 A group chat with the same suffix doesn't qualify
- [ ] #3 A refusal from the service shows an error instead of nothing
- [ ] #4 A mock-service test covers the issue's synthetic id 19:0123456789abcdef0123456789abcdef@thread.skype, and a unit test the chat with the same suffix
<!-- AC:END -->
