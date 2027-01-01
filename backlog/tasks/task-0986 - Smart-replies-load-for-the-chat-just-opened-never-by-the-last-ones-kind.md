---
id: TASK-0986
title: Smart replies load for the chat just opened, never by the last one's kind
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-22T11:54:00Z'
updated_date: '2026-12-28T09:03:00Z'
labels:
  - desktop
  - compose
  - main
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Conversation.onChatIdChanged asks for smart replies only for a chat that is not a channel (if (chatId && !isChannel) loadSmartReplies). In the main window both chatId and isChannel are bound to chatBackend.currentChatId (Main.qml), and QML does not fix which binding follows first, so the handler can read the last chat's isChannel: a chat opened from a channel may get no smart replies, and a channel opened from a chat may be asked for them. Nothing is sent anywhere. Found while checking the threads pane's stale threadRoot (TASK-0978). The check should follow chatId itself (its @thread.tacv2 suffix), as the draft key now does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Opening a chat right after a channel loads its smart replies, and opening a channel right after a chat asks for none, whichever binding follows first
- [x] #2 A test or harness check covers both orders
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Ask whether the open chat is a channel once both bindings have followed the change (Qt.callLater), and test both orders.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The test opens a chat right after a channel and a channel right after a chat; without the change it is red. Green on Qt 6.10.2 and 6.11, and six times at each of nine frame times from 0 to 200 ms.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Suggested replies load for the chat just opened: the check for a channel runs after the open chat and its kind have both changed, in either order.
<!-- SECTION:FINAL_SUMMARY:END -->
