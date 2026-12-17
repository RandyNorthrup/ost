---
id: TASK-0849
title: >-
  Chat-service request rate as Teams 26304: measure OST and Teams (start-up,
  opening chats, idle) for the same account and cut OST's bursts
status: To Do
assignee: []
created_date: '2026-12-17T00:37:00Z'
labels:
  - parity
  - performance
  - desktop
  - network
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from issue #671: OST got HTTP 429 from the chat service (Retry-After up to 180 s) where Teams desktop on the same account didn't, which is a performance-parity bug in itself. Suspects: the five GETs each chat open makes at once (timeline page, conversation, read horizons, rc metadata, pinned ids; TASK-0457), the start-up reads (chat list pages, unread states, mentions, activity), and reloads on pushes. Teams desktop 26304 is the reference: its requests per second and burst shapes in the same situations, read over CDP on every page and worker target.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's and Teams 26304's chat-service requests are measured for the same account at start-up, while opening 10 chats in a row, and idle for 10 minutes (counts, bursts, per endpoint), and written in docs/perf
- [ ] #2 OST makes no more chat-service requests than Teams in each situation, or the remaining difference is explained, and no burst draws a 429 that Teams doesn't
- [ ] #3 A regression test or CI check holds the request count of a chat open
<!-- AC:END -->
