---
id: TASK-0468
title: 'Review fixes Q8: caching, pagination and streamed downloads'
status: In Progress
assignee:
  - '@claude-q8'
created_date: '2026-12-03T04:19:00Z'
updated_date: '2026-12-03T04:19:00Z'
labels:
  - review
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review batch Q8 (overall-verified batch 11: M5a, M5c, M5d, M5f, M5g; perf-verified B10: C-9 downloads, H-3 thumbs/sitelogos and disk caches).

Transient failures were cached as final (chat list older slices for 10 minutes, emoticon/card pictures forever, work-location check-in never retried), OneDrive lists stopped after the first 200 rows, large downloads were held whole in memory, the thumbs and sitelogos disk caches were write-only, and nothing ever trimmed the disk cache.

Built so far: personal_files picker already follows Graph nextLink (up to 10 pages). Calendar pagination and the mailbox time zone are owned by the calendar batch (#169).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A failed or partial fetch of the chat list's older slices is not cached; the next load retries
- [ ] #2 Emoticon, custom emoji, card image and category icon pictures that fail to download are retried later instead of staying blank
- [ ] #3 Work-location detection retries a network change whose processing failed, with a back-off
- [ ] #4 OneDrive folder, Recordings and recycle bin lists follow @odata.nextLink past the first page
- [ ] #5 Downloads (OneDrive, attachments, zips, meeting recordings, personal videos, previews, Open in app) stream to disk without holding the body in memory
- [ ] #6 Thumbnails and site logos are served from the disk cache when present and fresh
- [ ] #7 A background sweeper trims OST's disk cache to a size cap, evicting least recently used files first
- [ ] #8 Unit tests cover nextLink paging, failures not cached, sweeper LRU order and a streamed large body
<!-- AC:END -->
