---
id: TASK-0781
title: >-
  Solo Meet now: the meeting chat pane shows the chat and its compose box at
  once, as Teams 26334
status: In Progress
assignee:
  - '@claude-meetx'
created_date: '2026-12-13T19:38:00Z'
updated_date: '2026-12-13T19:38:00Z'
labels:
  - calls
  - meetings
  - chat
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Starting a Meet now in OST and opening Chat before anyone else joins leaves the meeting chat pane on 'Select a chat to start messaging' with no compose box: the pane's Conversation gets no chatName/chatId (testpc2 WSL, integration harness build, ost-test3, 2026-12-13 19:33-19:35 UTC, still empty after 65 s). Typing in a Meet now's chat before anyone joins is a normal flow. Check what Teams 26334 does for a solo Meet now (whether the meeting chat thread exists at once and the pane shows the compose box; which request creates or returns the thread id), then find why OST's pane stays empty (the thread id never arriving, a missing create or join of the chat thread, or a timing issue) and fix it to match.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's solo Meet now chat is recorded live: whether the pane shows the compose box at once, and where the thread id comes from
- [ ] #2 OST's meeting chat pane in a solo Meet now shows the meeting chat and its compose box as Teams does, and a message typed there is sent to the meeting chat (checked from Teams)
- [ ] #3 The cause is named in the notes, with a test that fails without the fix
<!-- AC:END -->
