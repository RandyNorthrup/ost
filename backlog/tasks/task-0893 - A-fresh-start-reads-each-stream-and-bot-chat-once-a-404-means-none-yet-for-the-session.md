---
id: TASK-0893
title: >-
  A fresh start reads each stream and bot chat once: a 404 means none yet, for
  the session
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-19T01:26:00Z'
updated_date: '2026-12-19T02:09:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/quick_views.rs
  - src/api/chat.rs
  - desktop/src/backend_app_host.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A fresh sign-in (OST Test 6, testpc1, main b5d99c00b, 2026-12-18 21:50 UTC) drew a chat-service 429 (Retry-After 180 s) 6 s into its start: 33 chat-service requests in 6.5 s (~/.local/share/ost-remaining/throttle-0866.txt). Teams 26304 makes about 12 at start. Besides the user properties (11, one read since TASK-0883): /v1/threads/19:<id> x7, all 404 (api::bot_chat reads both id orders for each bot app in the app bar, finding chats a fresh account doesn't have); the 48:saved, 48:threads, 48:mentions and 48:reminders streams answered 404 and were asked again (quick_views::read turns a 404 into an empty list but doesn't remember it); 48:notifications/messages x4.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A quick-view stream that answers 404 is empty for the rest of the session with no further request, until a push names it (it exists then)
- [x] #2 The app bar finds a bot's chat, and whether it is blocked, from the chat list with no thread read; a bot with no listed chat reads nothing
- [ ] #3 No start-up read of a stream, the activity feed or the chat list is sent twice within a start unless something changed it
- [ ] #4 A test counts a fresh profile's start-up requests against the mock services: each stream and bot chat at most once
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- quick_views: a 404 stream is empty for the session (by account) until a push names it (stream_changed) or a save/follow/reminder here (streams_may_exist).
- chat::bot_chat: after a list read (note_listed, by account), only a listed bot chat's thread is read; an unlisted bot reads nothing.
- Activity: a feed push reads it a second after the first of its burst (load_activity_soon).
- Tests: a_missing_stream_is_asked_once_until_it_may_exist; a_bots_chat_is_found_either_way_round (listed chats). GitHub: clippy clean, 4505 tests pass.
- Built so far: AC #1, #2; AC #3 in part (streams, bot chats, the feed); still to come: the chat list's second start-up read, and AC #4 (a fresh profile's start-up count), after the 2026-12-19 05:20 UTC cold-start leg.
<!-- SECTION:NOTES:END -->
