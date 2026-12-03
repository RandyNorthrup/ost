---
id: TASK-0468
title: 'Review fixes Q8: caching, pagination and streamed downloads'
status: Done
assignee:
  - '@claude-q8'
created_date: '2026-12-03T04:19:00Z'
updated_date: '2026-12-03T10:59:00Z'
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
- [x] #1 A failed or partial fetch of the chat list's older slices is not cached; the next load retries
- [x] #2 Emoticon, custom emoji, card image and category icon pictures that fail to download are retried later instead of staying blank
- [x] #3 Work-location detection retries a network change whose processing failed, with a back-off
- [x] #4 OneDrive folder, Recordings and recycle bin lists follow @odata.nextLink past the first page
- [x] #5 Downloads (OneDrive, attachments, zips, meeting recordings, personal videos, previews, Open in app) stream to disk without holding the body in memory
- [x] #6 Thumbnails and site logos are served from the disk cache when present and fresh
- [x] #7 A background sweeper trims OST's disk cache to a size cap, evicting least recently used files first
- [x] #8 Unit tests cover nextLink paging, failures not cached, sweeper LRU order and a streamed large body
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Shared helpers in src/api/disk_cache.rs: ChunkSource + stream_to_path/stream_into/read_prefix (chunked, never whole body), fresh/touch/tag, LRU size sweeper over the re-fetchable cache folders, FetchMap (in-flight + failure back-off).
2. Downloads: files::download, drive::download/local_copy/preview, zip_download, event_highlights, personal_files (download_from/download_to) stream to disk; save_unique reserves its name with create_new.
3. Pagination: drive::all_pages follows @odata.nextLink on the same Graph base (children, Recordings, recycle bin), 50 pages max.
4. Failures: chat older slices cached only when all read; emoticon/card/custom emoji/category pictures via FetchMap; work_location Seen keeps only successes and retries a failed change after 60 s.
5. thumbs/sitelogos read the cache first (thumbs keyed by the item version, else 1 h; logos 1 day).
6. Sweeper started from main.rs (2 min after start, then every 6 h; 512 MiB cap, files used in the last hour kept).
7. Unit tests; build/test on testpc; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked every item on origin/main 86aa17b0: all still present.
- Not done here, owned elsewhere:
  - calendar.rs pagination (calendarView $top=250 at calendar.rs ~111 and ~1126, M5g/f) and the mailbox time zone (M5b): calendar batch #169 / TASK-0463. drive::all_pages is public for them to reuse.
  - LRU cap on server_timelines / older_pages (perf H-3): both are filled inside backend.rs load_messages (and the timeline refresher next to it), owned by the conversation-load batch; listed for them.
  - personal_files::upload reads the whole file and clones it for image previews (perf C-9 upload side): uploads belong to the OneDrive performance agent.
  - work_location D-Bus connection reuse (perf B8): Q18. Here only the retry of a failed change (M5d).
  - "35 global caches without sign-out reset" (M5 tail): verified false for sign-out (sign-out restarts OST).

- testpc1 (-j 6): lib clippy -D warnings clean; 91 touched lib tests pass (15 new in disk_cache/paging_tests); desktop clippy --features test-harness --all-targets clean; work_location tests pass.

- PR #173. Codex findings (refetch swept pictures; site-logo file name collisions) fixed in a23c8843, threads resolved; CI green at a23c8843.

- Codex round 2 (3b4abfd0): part files get a short name of their own (long file names); photos and open are no longer swept (avatars kept by path in memory; files opened in a desktop app may hold edits). Re-tested on testpc1.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed review batch Q8 (overall M5a/c/d/f/g, perf B10 C-9 downloads and H-3 disk caches).

Changes:
- New src/api/disk_cache.rs:
  - chunked streaming to files (`stream_to_path` / `stream_into` / `read_prefix`);
  - `fresh`, `touch` and `tag` for cached files;
  - an LRU size sweeper over the re-fetchable cache folders (512 MiB cap, keeps files used in the last hour, started from main.rs: 2 min after start, then every 6 h);
  - `FetchMap`: a failed fetch is retried with back-off, and a file the sweeper removed is fetched again.
- Downloads stream to disk instead of holding the body in memory: OneDrive download, Open in app and preview, attachments, zips, meeting recordings and personal videos. Text previews read only their first 1 MiB.
- `drive::all_pages` follows `@odata.nextLink` on the same Graph base, up to 50 pages, for folder children, Recordings and the recycle bin.
- Failures are no longer cached:
  - chat-list older slices are cached only when every slice was read;
  - emoticon, card, custom emoji and category pictures retry after a failure;
  - work location retries a failed network change after 60 s.
- thumbs and sitelogos read the cache before fetching:
  - thumbs are keyed by the item version (when unknown, reused for 1 h);
  - logos are reused for 1 day and keyed by a hash of the site address.

Tests: disk_cache (streaming a 256 MiB body with at most one chunk held, a 64 MiB body over local HTTP, a broken body, prefix reads, sweeper LRU order, freshness, FetchMap), drive paging_tests (nextLink, page limit, foreign links, a failed later page, thumb and logo names), and work_location retry.

Listed for other owners:
- calendar.rs pagination and time zone: #169;
- LRU cap on server_timelines and older_pages: inside load_messages;
- personal upload buffering: the OneDrive agent;
- work_location D-Bus reuse: Q18.
<!-- SECTION:FINAL_SUMMARY:END -->
