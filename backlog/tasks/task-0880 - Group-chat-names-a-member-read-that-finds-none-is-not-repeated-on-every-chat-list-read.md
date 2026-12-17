---
id: TASK-0880
title: >-
  Group chat names: a member read that finds none is not repeated on every chat
  list read
status: To Do
assignee: []
created_date: '2026-12-17T19:53:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/chat.rs
  - src/api/chat_net_tests.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-measure (2026-12-17 19:05 UTC, OST Test 2 receiving a 5-minute scripted burst, a build without TASK-0868) read one named group chat's thread (19:eba7...@thread.v2) after each of its 6 chat list reads: the read for the chat names found no members, and generated_titles keeps only a read that found some, so the next list read asked again. TASK-0868 (on main since) no longer reads named chats' members for the list, but an untitled group chat whose read finds no members, or that the service refuses (403 or 404: a chat you left stays listed), is still read again on every list read. Teams 26304 reads no thread during the same burst.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A group chat whose member read for its name finds no members, or is refused (HTTP 4xx other than 429), is not read again by the chat list while its roster version is unchanged, for a while (a TTL)
- [ ] #2 A changed roster version, or the TTL passing, reads it again; a throttled read, a server error or a failed connection is still asked again at the next list read
- [ ] #3 A test covers the empty and refused reads across list reads, the roster change and the TTL
<!-- AC:END -->
