---
id: TASK-0958
title: >-
  Chat: a suggested app's compose command opens only in the chat it was picked
  in
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-22T01:10:00Z'
updated_date: '2026-12-25T19:36:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. ComposeBox.qml pendingOpen: after a suggested app finishes installing, its compose command opens in whatever chat is open then.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The command opens only in the chat (box) it was picked in, or not at all after a switch
- [x] #2 Test with a switch during the install
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
0.6.5, local a19957b09 on 14861816f (with TASK-0956): ComposeBox records the chat an app is added from (addingIn, pendingOpenIn); the installed app's compose command opens only if the box still shows it. Test: tst_box_card_kept_with_its_chat.qml test_an_added_app_opens_only_in_the_chat_it_was_added_from (switch during the install: nothing opens; same chat: it opens), drilled red.

2026-12-25 check: on the v0.6.5 and v0.6.7 tags and on main (`git grep pendingOpenIn v0.6.5 -- desktop/qml/ComposeBox.qml`: 4; the test test_an_added_app_opens_only_in_the_chat_it_was_added_from in tst_box_card_kept_with_its_chat.qml on both tags), with TASK-0956's 697be3e24 (#939, #960).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An app added from a chat's box opens its compose command only if that box still shows the chat it was added from; after a switch during the install nothing opens. Released in v0.6.5 with TASK-0956 (697be3e24); test drilled red.
<!-- SECTION:FINAL_SUMMARY:END -->
