---
id: TASK-0511
title: >-
  OneDrive and SharePoint open instantly from cold: kept listings persisted
  across sessions, warm attach picker, quicker Copy link
status: In Progress
assignee:
  - '@claude-onedrive-perf'
created_date: '2026-12-03T16:09:00Z'
updated_date: '2026-12-03T16:09:00Z'
labels:
  - perf
  - onedrive
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0470 (#184). Randy wants OST faster than Teams; after TASK-0470 OST still loses on a cold start (fresh process): Home 1881 vs Teams 390 ms, Shared 3353 vs 695, Favorites 859 vs 144, the 300-item folder 2393 vs 1857, My files 1505 vs 1367. Teams keeps its lists across sessions and shows them at once, then revalidates.

Built so far (TASK-0470): in-memory kept listings for OneDrive places and channel Files (stale-while-revalidate, change invalidation with an epoch), hover prefetch, batched lookups, Q8's thumbnail disk cache.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Kept OneDrive and channel Files listings persist across sessions in an owner-only folder under ~/.cache/ost (private_fs), per account, capped, dropped on any change and on sign-out
- [ ] #2 A fresh start shows Home, Shared, Favorites, My files, a folder and a channel's Files at once from the persisted listing, then revalidates in the background
- [ ] #3 The attach picker's Home, My files and folders open at once on a second visit, then refresh
- [ ] #4 Copy link needs one round trip after the menu opens (sharing information fetched ahead and kept briefly), without creating any link the user didn't ask for
- [ ] #5 Measured again (3 runs, cold and warm) against Teams desktop on Windows 11; the table is in the notes and the PR
- [ ] #6 Rust tests cover the persisted listing store (round trip, cap, per-account, invalidation, private permissions)
<!-- AC:END -->
