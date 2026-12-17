---
id: TASK-0873
title: >-
  Activity at start: no thread reads for one-to-one chats or channels the teams
  list names
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-17T14:37:00Z'
updated_date: '2026-12-17T14:38:00Z'
labels:
  - bug
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/activity.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0849's measurement (2026-12-17 13:42 UTC, OST Test 2, a second start): right after the start, Activity's names for its items (activity.rs resolve, thread_facts) read 6 one-to-one chats' threads (one of them three times at once, from Activity loads running side by side) and a channel's conversation and thread. Teams 26304 makes no thread read at start. A one-to-one chat has no topic, team or backroom kind to read; the channel was read because the start reads the teams list and Activity at the same time, so the teams list hadn't named it yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Activity names a one-to-one chat's item without reading its thread or conversation
- [ ] #2 A channel the teams list names is named from it, Activity waiting for the start's teams list read (a few seconds at most) rather than reading the channel's thread
- [ ] #3 The same thread asked for by Activity loads running side by side is read once
- [ ] #4 A test counts no thread or conversation reads for Activity items in one-to-one chats and listed channels at a cold start, and one read for a thread asked for twice at once
<!-- AC:END -->
