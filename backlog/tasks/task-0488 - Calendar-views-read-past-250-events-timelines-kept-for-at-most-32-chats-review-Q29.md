---
id: TASK-0488
title: >-
  Calendar views read past 250 events; timelines kept for at most 32 chats
  (review Q29)
status: In Progress
assignee:
  - '@claude-q3'
created_date: '2026-12-03T11:42:00Z'
updated_date: '2026-12-03T11:42:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review Q29 (perf H-3 and overall M5g): calendarView requests asked $top=250 and ignored @odata.nextLink, so a busy week or month lost every event past the 250th. The in-memory timelines and older pages (backend.rs server_timelines/older_pages) were kept for every chat opened since start-up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Calendar week/month views and other calendars' views follow @odata.nextLink (same Graph host only) past 250 events
- [ ] #2 Timelines and older pages are kept for at most 32 recently loaded chats; the least recently loaded are dropped and reload when opened
- [ ] #3 Unit tests for paging past 250 and the LRU cap; calendar week view checked live on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. calendar.rs: follow nextLink via drive::all_pages for both calendarView requests
2. backend.rs: LRU of 32 loaded chats over server_timelines/older_pages
3. Unit tests; live week view check on linuxlt
<!-- SECTION:PLAN:END -->
