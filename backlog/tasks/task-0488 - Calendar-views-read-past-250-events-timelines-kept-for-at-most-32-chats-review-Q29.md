---
id: TASK-0488
title: >-
  Calendar views read past 250 events; timelines kept for at most 32 chats
  (review Q29)
status: Done
assignee:
  - '@claude-q3'
created_date: '2026-12-03T11:42:00Z'
updated_date: '2026-12-03T13:35:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review Q29 (perf H-3 and overall M5g): calendarView requests asked $top=250 and ignored @odata.nextLink, so a busy week or month lost every event past the 250th. The in-memory timelines and older pages (backend.rs server_timelines/older_pages) were kept for every chat opened since start-up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Calendar week/month views and other calendars' views follow @odata.nextLink (same Graph host only) past 250 events
- [x] #2 Timelines and older pages are kept for at most 32 recently loaded chats; the least recently loaded are dropped and reload when opened
- [x] #3 Unit tests for paging past 250 and the LRU cap; calendar week view checked live on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. calendar.rs: follow nextLink via drive::all_pages for both calendarView requests
2. backend.rs: LRU of 32 loaded chats over server_timelines/older_pages
3. Unit tests; live week view check on linuxlt
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- calendar_view and calendar_view_of go through calendar_view_get: the first page, then each @odata.nextLink back to Graph v1.0 (drive::all_pages, up to 20 pages = 5,000 events), with the ImmutableId Prefer header on every page. drive::GRAPH_V1 is now pub(crate).
- backend.rs: keep_timeline(key) after each insert into server_timelines (load_messages and load_thread); an LRU of 32 keys drops the least recently loaded chats' server_timelines and older_pages entries. #182's cached-first view is kept for the 32 most recent chats.
- Tests: calendar_view_reads_past_its_first_250_events (512 events over 3 pages; a foreign nextLink not followed), kept_timelines_tests (lru_touch order; loading past the cap drops the oldest chat's timeline and older pages; a re-opened chat stays).
- Live (linuxlt, OST Test 3): --cal-test --cal-view=week shows the week of Nov 29 - Dec 5 with its events (Weekly team sync, Release go/no-go, Design review) through the paged path. The test account has fewer than 250 events per view, so the second page is covered by the unit test only.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
PR #187. Calendar views (your calendar, and other and group calendars) follow @odata.nextLink back to Graph past 250 events, up to 5,000. Timelines and older pages are kept for the 32 most recently loaded chats; the open chat and open thread or pop-out windows are never dropped (Codex). Unit tests for paging and the LRU; week view checked live on linuxlt (OST Test 3).
<!-- SECTION:FINAL_SUMMARY:END -->
