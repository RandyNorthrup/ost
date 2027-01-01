---
id: TASK-1068
title: A link's app card fetched for one chat doesn't land in another chat's box
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-24T06:08:00Z'
updated_date: '2026-12-28T00:34:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found writing TASK-0956's app-card fix for 0.6.5 (2026-12-24). An app's link card (composeExtension queryLink unfurling, ComposeBox onAppLinkCardFetched) is asked with the box's chat, but its answer carries only the URL. When you switch from chat A to chat B whose text has the same first link X while A's card for X is still being fetched, A's answer lands in B's box once B's linkWatch has set previewUrl to X, and goes with B's Send. It is that link's own card (asked in A's context), so low. Fix: the chat in the answer (appLinkCardFetched(url, chat, json)), and the box takes an answer only for its own chat.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A link card asked in one chat is never taken by another chat's box, the same link or not
- [x] #2 Test: a switch while the card is fetched, the answer for the old chat dropped
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The answer names the chat it was asked from (app_link_card_fetched: link, chat, card), and ComposeBox takes only its own chat's. Two faults beside it, same cause: Show Preview's "open the sign-in window by itself" stayed set over a chat switch, and a finished sign-in asked the box's current link and chat again instead of those it was opened for.

Tests: three in tst_box_card_kept_with_its_chat.qml, with a real ComposeBox and its link timer, each red without its part; a_links_card_is_answered_with_the_chat_it_was_asked_from for the order of the three strings. Not tried with a real app.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An app's card for a link goes only into the box of the chat it was asked from.
<!-- SECTION:FINAL_SUMMARY:END -->
