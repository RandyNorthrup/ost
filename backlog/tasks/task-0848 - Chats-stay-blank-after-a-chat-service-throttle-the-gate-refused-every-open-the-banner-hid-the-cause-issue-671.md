---
id: TASK-0848
title: >-
  Chats stay blank after a chat-service throttle: the gate refused every open,
  the banner hid the cause (issue #671)
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-17T00:36:00Z'
updated_date: '2026-12-25T19:43:00Z'
labels:
  - bug
  - desktop
  - chat
  - network
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #671 (Randy, ost-desktop 0.6.0): opening several 1:1 chats left the message pane blank with a red "Chat GET https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/19%3A..." banner, cut before its cause; three chats within 16 s; teams-cli 0.6.0 read the same chat fine. Reproduced on test2 (2026-12-15 13:33 UTC): after a 429 the chat-service gate (TASK-0728) held every call for 180 s (the Retry-After), chat_gate::admit refused each chat GET at once (it only waits out 2 s), load_messages failed with no retry, the pane had no cached timeline, and short_error kept the first 200 characters, all URL. Teams retries a throttled request after max(Retry-After, nextDelay), its waits capped at 144 s.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A chat opened while the chat service throttles loads once it lets OST ask again, without the user doing anything: its requests wait out a short throttle and ask again, and the pane asks again by itself when the gate opens (or after a backoff for a network error)
- [ ] #2 The pane keeps the timeline it shows (one kept from an earlier visit) and offers Retry with the cause and when it will try again
- [x] #3 Errors naming a URL show their cause first, the URL shortened with its ids redacted, never cut before the cause
- [x] #4 One Retry-After closes the gate for at most Teams' 144 s, with a warning in the log whenever a longer one is clipped
- [x] #5 Tests that fail on v0.6.0 cover the banner text, the gate cap and the retry waits
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (the #671 PR):
- client::chat_gate::MAX_HOLD: one Retry-After closes the gate for at most 144 s; a clipped one is logged.
- load_messages: the timeline page and conversation read go through retry_throttled.
- The pane on a failed load: messagesError and messagesRetryAt, retried by itself (messages_retry_wait: when the gate opens, else 5/15/30/60 s), Retry (retryMessages), MessagesLoadError.qml.
- client::display_error and display_url put the cause first, with ids redacted, and short_error uses them.
- Background loops wait for the gate (wait_for_chat_gate) instead of being refused through a hold.
- Root cause confirmed by Randy's 0.6.0 log (field agent, 2026-12-16): the gate held at 19:22:14Z after 6 chat opens in 17 s, then every open failed 19:23:21-19:23:58.
- Still to see: AC #1 and #2 on a live throttle (the 0.6.1 candidate on Randy's device).

2026-12-25 check: still true. #1 and #2 need a live chat-service throttle, still not seen; no slot is booked for it. The rest is unchanged.
<!-- SECTION:NOTES:END -->
