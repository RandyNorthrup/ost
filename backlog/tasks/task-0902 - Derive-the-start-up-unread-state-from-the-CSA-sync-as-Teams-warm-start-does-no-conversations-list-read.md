---
id: TASK-0902
title: >-
  Derive the start-up unread state from the CSA sync, as Teams' warm start does
  (no conversations list read)
status: To Do
assignee: []
created_date: '2026-12-19T06:00:00Z'
labels:
  - parity
  - desktop
  - chat
  - perf
dependencies:
  - TASK-0890
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The compose agent's analysis (2026-12-19): at start, OST's load_server_unread runs the CSA chat sync (engage_communities, the delta from the kept token) and then reads the chat service's conversations list (/v1/users/ME/conversations?pageSize=100, every slice: unread_chat_ids) to count unread chats. Teams' warm start reads no conversations list at all: it derives unread from the CSA sync alone (the sync's chats with their last message and read horizon, kept in its store). Folding the list read into OST's chat list read would break TASK-0707's ordering, where the sync's delta must land before unread is counted (an empty chat made while OST was closed brings its AddMember in it). The proper fix is deriving unread from the sync, as Teams does, which also removes a start-up request.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's start-up unread state comes from the CSA sync (clean or the kept token's delta) and what OST keeps, with no read of the chat service's conversations list at start
- [ ] #2 The unread chats match Teams desktop and fresh Teams for OST Test 2, chat by chat, as TASK-0707's live run measured them, and an empty chat made while OST was closed still reads unread (TASK-0707's cold case)
- [ ] #3 Start-up requests measured before and after (the conversations list read gone)
<!-- AC:END -->
