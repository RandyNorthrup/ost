---
id: TASK-1317
title: >-
  A group chat with an old @thread.skype id that is no team's channel isn't
  listed
status: Done
assignee:
  - '@lander2-agent'
created_date: '2026-12-27T16:04:00Z'
updated_date: '2026-12-27T20:24:00Z'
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
- [x] #1 Shown whether such a chat exists: one found or made in the test tenant, or Teams' own code read for how it lists an @thread.skype thread
- [x] #2 If it does: OST lists it with the chats, with its unread state, typing and read positions, and a team's old channel stays a channel (tests, red without the fix)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- #1, read in Teams' own code (version 26334, the web client's shared worker, 2026-12-27; no such chat was at hand). Ids that end in @thread.skype are of two kinds. A thread of the type space is a team and one of the type topic a channel. One with an old Skype id and any other type, or none, is a chat: the group chats that came over from Skype, in personal accounts (modules 141703 and 7703373). Teams lists them there, and hides them only while its setting for Skype's messages is off, or when nobody else is in them (module 4542180). In a work tenant only teams' old channels have such ids.
- #2: the chat list notes which of its @thread.skype threads is a chat (is_skype_group in src/api/chat.rs), and every place that has only the id asks that (is_channel_thread). An id the list said nothing about stays a channel's.
- Tests: a_skype_group_is_a_chat_and_an_old_channel_is_not (engine: the list with its unread state, what the page asks for, deleted messages, a pushed message) and a_skype_group_the_list_names_is_treated_as_a_chat (desktop: a row, your typing, deleted messages, a push). Cloud machine, 2026-12-27: all 4875 engine and 1451 desktop tests pass, both clippy runs clean. Eight drills, each giving one place its old rule back, are red at that place's own assertion.
- Left by the id alone: attendance reports and links, which only check an id's form; the lists kept for the next start, which hide such a chat until the masks are known; and the word Channel in the header for the moment until a chat opened by a link has its name.
- Not seen live: none of the test accounts came from Skype.
<!-- SECTION:NOTES:END -->
