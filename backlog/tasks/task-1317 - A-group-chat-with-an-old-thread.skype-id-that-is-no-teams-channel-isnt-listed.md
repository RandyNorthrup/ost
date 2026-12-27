---
id: TASK-1317
title: >-
  A group chat with an old @thread.skype id that is no team's channel isn't
  listed
status: To Do
assignee: []
created_date: '2026-12-27T16:04:00Z'
updated_date: '2026-12-27T16:04:00Z'
labels:
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code; nobody has shown yet that such chats still exist in a tenant, so look for one first. OST takes every @thread.skype id for a channel where the teams list isn't asked. load_overview (desktop/src/backend.rs) and listed_chats (src/api/chat.rs) leave each one out of the chat list, so a group chat with such an id would show nowhere. More places judge by the id's ending alone: typing_goes_to (backend.rs: no typing sent), the pushed read positions and the event hub's chat events (backend_chat.rs, src/event_hub.rs), attendance (src/api/attendance.rs), and what a conversation's page asks for and keeps of deleted messages (src/api/messages.rs).

The conversation's own threadType, which the chat list's answer carries, tells the two apart without the teams list: chat or meeting against space or topic.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Shown whether such a chat exists: one found or made in the test tenant, or Teams' own code read for how it lists an @thread.skype thread
- [ ] #2 If it does: OST lists it with the chats, with its unread state, typing and read positions, and a team's old channel stays a channel (tests, red without the fix)
<!-- AC:END -->
