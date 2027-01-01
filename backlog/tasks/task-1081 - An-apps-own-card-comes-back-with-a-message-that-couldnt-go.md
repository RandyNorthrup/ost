---
id: TASK-1081
title: An app's own card comes back with a message that couldn't go
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-24T06:54:00Z'
updated_date: '2026-12-28T02:13:00Z'
labels:
  - compose
  - chat
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the coordinator's review of the 0.6.5 send batch (2026-12-24). An app's own card (a poll from Actions and apps) has no link in the message text, so the box can't make it again from the text the way it does a link's card. When the pictures beside it can't upload, or the message is refused, the text comes back to its box (rich_back for a chat's message, reply_back for a channel reply) but the card is gone, and the status line doesn't say so. For main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A message or channel reply with an app's own card that couldn't go comes back with the card in its box (or its kept draft), or the status line says the card wasn't kept
- [x] #2 Both ways: a chat's rich message (rich_back) and a channel reply (reply_back)
- [x] #3 A test builds the give-back with an app's card and checks the card (or the notice); red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Fixed on main since 24 December 2026 (feaee5fde9); only the red drill was missing. mark_app_card_lost notes in the draft given back that an app's own card was in it (rich_back, clip_back, reply_back), and say_app_card_lost shows a toast that the card wasn't kept (give_back_to, rich_failed). A link's card needs no notice: the box makes it again from the link. The card itself doesn't come back into the box; the criterion asks for that or the notice.

Test: a_message_back_without_its_apps_card_says_so. Drills in CI's image (Qt 6.10.2), the 28 tests of the send paths each time:
- as it is: 28 passed
- the notice taken out of give_back_to: 27 passed, 1 failed, this test (backend_chat_send_paths_tests.rs:958)
- a card without a link not marked: 27 passed, 1 failed, this test (:915, left: Null, right: true)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A message or channel reply with an app's own card that couldn't go comes back with a notice that the card wasn't kept. The code has been on main since 24 December 2026; the red drill is recorded now.
<!-- SECTION:FINAL_SUMMARY:END -->
