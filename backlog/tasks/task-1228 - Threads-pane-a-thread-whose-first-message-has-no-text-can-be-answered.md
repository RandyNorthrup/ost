---
id: TASK-1228
title: 'Threads pane: a thread whose first message has no text can be answered'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-26T23:12:00Z'
labels:
  - bug
  - desktop
  - channels
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a Threads channel, opening a thread whose first message is only a file, a forward without a note or deleted, or whose first message isn't loaded (a link to an old reply), shows no reply box: nobody can answer there. The box needs the conversation's name to be there (Conversation.qml, the compose's visible: chatName.length > 0), and ThreadsPane gives it the thread's title, the first line of the first message's text: empty in these cases (src/api/messages.rs view_of). Found while testing TASK-0957.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The reply box shows in every open thread, whatever its first message is
- [ ] #2 A thread without a text of its own has Teams' title in the pane, in its list and in Replied in thread
- [ ] #3 Tests for a first message that is only a file, a forward without a note, a deleted one and one that isn't loaded
<!-- AC:END -->
