---
id: TASK-0893
title: >-
  A fresh start reads each stream and bot chat once: a 404 means none yet, for
  the session
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-19T01:26:00Z'
updated_date: '2026-12-28T00:29:00Z'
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
- [x] #3 No start-up read of a stream, the activity feed or the chat list is sent twice within a start unless something changed it
- [x] #4 A test counts a fresh profile's start-up requests against the mock services: each stream and bot chat at most once
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A stream that answers 404 is empty until a push names it (done). 2. The app bar takes its bots' chats from the chat list (done). 3. Share the feed's newest page and load the settings once (done). 4. Count a new profile's start-up requests in a flow (done).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- quick_views: a 404 stream is empty for the session (by account) until a push names it (stream_changed) or a save/follow/reminder here (streams_may_exist).
- chat::bot_chat: after a list read (note_listed, by account), only a listed bot chat's thread is read; an unlisted bot reads nothing.
- Activity: a feed push reads it a second after the first of its burst (load_activity_soon).
- Tests: a_missing_stream_is_asked_once_until_it_may_exist; a_bots_chat_is_found_either_way_round (listed chats). GitHub: clippy clean, 4505 tests pass.
- Built so far: AC #1, #2; AC #3 in part (streams, bot chats, the feed); still to come: the chat list's second start-up read, and AC #4 (a fresh profile's start-up count), after the 2026-12-19 05:20 UTC cold-start leg.

2026-12-27, #3 and #4 (written by a Claude cloud agent, reviewed by the second reader):
- The newest page of the Activity feed is read once for all its readers and kept for a minute, until a push names the feed or something is written in it here (api::activity::feed_read). The settings load once at a sign-in. The app bar's bots wait for the chat list's pages on their way, at most 10 s, not for the chats' names.
- Tests: the integration flow start-fresh (a new profile's first start: no read under /v1/users/ME/ sent twice, the chat list once, the listed bot's thread once and nothing for the bot with none), the flow feed-push (a pushed notification shows at once, not a minute later), the_starts_readers_share_the_feeds_page, no_feed_yet_is_kept_and_a_failure_isnt, a_bots_chat_waits_for_the_starts_list, a_bots_chat_doesnt_wait_for_the_lists_names.
- Seen on a cloud machine: both flows 20 times of 20, 12 of them with every core busy; all ten flows once; four drills, each red at its own step or test. The engine tests again on a test PC, 90 runs with 1, 4 and 12 test threads: all green.
- The kept page of the feed holds the beginnings of messages: a sign-out and a new sign-in forget it (the_activity_feeds_page_goes_with_the_sign_in, a_read_that_a_sign_out_overtakes_keeps_nothing). A sign-in in the window that is already open loads the settings once: the integration flow sign-in-again counts two loads for a start and a second sign-in. With the chat list asking as well it counts four, and with the load at the start only the second never comes (cloud machine, 2026-12-27; all 15 flows pass, this one five times).
- Not tried live.

2026-12-27, after Codex's review of #1192:
- An ended sign-in keeps nothing: a request that begins after the sign-out gets its page and leaves none behind, for the feed and for the properties, which a sign-out now forgets too (a_read_begun_after_the_sign_out_keeps_nothing, a_sign_out_forgets_them_and_a_later_read_of_its_keeps_nothing).
- Seen on a cloud machine at the PR's code: 5043 engine and 1575 desktop tests, both clippy runs, the flows start-fresh, sign-in-again and settings. Without the check, and with nothing forgotten at the sign-out, the tests meant for it are red.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A fresh start asks the chat service for each stream, the Activity feed, the chat list and each bot's chat once. A stream that answers 404 is empty until a push names it; the feed's newest page is shared by its readers for a minute and read again when something changed it; the settings load once at a sign-in; the app bar's bots wait for the chat list instead of asking for chats they may not have.

Tests: the integration flows start-fresh, sign-in-again and feed-push, and the unit tests named in the notes.
<!-- SECTION:FINAL_SUMMARY:END -->
