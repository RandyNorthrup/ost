---
id: TASK-0457
title: >-
  Conversation opens fast: one round of requests, cached messages first, keyed
  message list
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T01:49:00Z'
updated_date: '2026-12-03T01:49:00Z'
labels:
  - performance
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy: opening and loading a conversation "takes forever". From clicking a chat to its messages on screen (and scrolling back to older pages), measure where the time goes and remove the biggest costs, keeping behaviour identical (read receipts, edits, reactions, threads, scroll position, unread jump, search-in-chat).

Starting findings (verified on 7b54ab60, perf review C-10/M-3/C-4): reload_messages has no single-flight, so each push to the open chat runs a full load; view_of sanitizes twice and parses mentions three times; messages_json re-serializes every loaded page on each change; Conversation.qml hands ListView a fresh JS array, so every visible delegate is destroyed and recreated; a thread pane runs an O(N^2) filter per delegate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Debug-level timing logs (target ost_perf, no message content or tokens) cover the click, each request in load_messages, per-message processing, serialization, QML JSON.parse and annotate, and delegate creation
- [ ] #2 A before/after breakdown for three chats of different sizes, three runs each, cold and warm, on a test PC, is in the notes
- [ ] #3 load_messages makes its independent requests in one concurrent round (no duplicate conversation read), and images download concurrently
- [ ] #4 Reopening a chat shows its last loaded messages at once, then refreshes
- [ ] #5 reload_messages is single-flight per chat with an again flag
- [ ] #6 An update to the open chat keeps unchanged message delegates (keyed, incremental list model); the thread pane's replies count is computed once, not per delegate
- [ ] #7 view_of sanitizes once and reads mentions once
- [ ] #8 Read receipts, edits, reactions, threads, scroll position, unread jump and search-in-chat behave as before (conversation harnesses pass)
<!-- AC:END -->
