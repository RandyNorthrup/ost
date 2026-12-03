---
id: TASK-0470
title: >-
  OneDrive and SharePoint performance: listings, thumbnails, pickers, uploads
  and previews as fast as Teams
status: In Progress
assignee:
  - '@claude-onedrive-perf'
created_date: '2026-12-03T04:26:00Z'
updated_date: '2026-12-03T04:26:00Z'
labels:
  - perf
  - onedrive
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy wants OneDrive and SharePoint "fully polished and dialed": the OneDrive app, channel Files tabs (SharePoint libraries), the cloud pickers, Recent/Shared/Favorites, previews and thumbnails, uploads (incl. chunked channel uploads) and downloads, sharing links and library browsing.

Verified costs: OneDrive thumbnails are O(N^2) (each reply copies `thumbs`, re-evaluating every tile binding); OneDrive builds hidden tile delegates in list view (H-9), which also fetch every file's thumbnail; drive::libraries makes up to 50 sequential GETs, files::member_emails up to 50 per share/upload into a group chat, team_roster up to 200; channel uploads mint a token and HTTP client per 5 MiB chunk; message and preview images load at full size without sourceSize/asynchronous.

Owned elsewhere: Q8 (TASK-0468) streams downloads, reads back the thumbs/sitelogos disk caches, sweeps the disk cache and pages drive lists; network plumbing (TASK-0458) owns the shared HTTP client and token cache; conversation-load owns message images in Conversation.qml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Debug-level timing logs (no file names or tokens) cover OneDrive/SharePoint listing, thumbnails, picker, search, uploads, downloads, preview and share-link creation
- [ ] #2 A harness perf scenario logs timings for every measured action; before/after numbers (3 runs, cold and warm) are in the notes and the PR, with Teams desktop for comparison where possible
- [ ] #3 A thumbnail reply updates only its own tile (O(1) per reply), covered by a JS test
- [ ] #4 Tiles are built only in Tiles view and only for rows on screen; list view builds no tiles and asks for no thumbnails
- [ ] #5 Libraries, chat member e-mails and the team roster are fetched with Graph $batch / bounded concurrency instead of sequential GETs, covered by Rust tests
- [ ] #6 Channel uploads reuse one HTTP client and token across chunks
- [ ] #7 Preview and file pictures decode asynchronously at display size (sourceSize)
- [ ] #8 Revisiting a folder, channel Files tab, library or Recent/Shared/Favorites shows the kept listing at once and refreshes it in the background, as Teams does
- [ ] #9 No feature regresses: existing OneDrive, channel files, picker and preview harnesses still pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Timing logs (target ost_drive, debug) in the drive/channel-files/picker/upload/preview/share paths; DrivePerfTest.qml harness (--drive-perf-test) that drives each action and logs DPERF lines.
2. Test data: examples/drive_perf_data creates/deletes "OST perf test" (300 small files, 3 large, nested folders, mixed types) in OST Test 2's OneDrive and an OST Test Team channel folder.
3. Baseline: build main+logs+harness on testpc2, 3 runs cold/warm; Teams desktop on testpc2 (OST Test 2) for the same actions via CDP.
4. Fixes: thumb store O(1) (thumb_store.mjs + test); virtualized tiles only in Tiles view; bounded thumbnail concurrency; Graph $batch helper (libraries, member_emails, team_roster, recent/favorites items); folder load in parallel (children, rows, shortcuts, favorites) with a short-lived favorites cache; stale-while-revalidate listing cache for OneDrive views, channel Files and libraries; channel folder cache; channel upload one client/token; streamed OneDrive/channel uploads from disk; sourceSize/asynchronous on preview and file pictures.
5. After numbers on the same build box/PC; Rust + JS tests; fmt; PR; CI/Codex; cleanup.
<!-- SECTION:PLAN:END -->
