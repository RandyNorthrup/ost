---
id: TASK-0470
title: >-
  OneDrive and SharePoint performance: listings, thumbnails, pickers, uploads
  and previews as fast as Teams
status: In Progress
assignee:
  - '@claude-onedrive-perf'
created_date: '2026-12-03T04:26:00Z'
updated_date: '2026-12-03T13:35:00Z'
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
- [x] #1 Debug-level timing logs (no file names or tokens) cover OneDrive/SharePoint listing, thumbnails, picker, search, uploads, downloads, preview and share-link creation
- [x] #2 A harness perf scenario logs timings for every measured action; before/after numbers (3 runs, cold and warm) are in the notes and the PR, with Teams desktop for comparison where possible
- [x] #3 A thumbnail reply updates only its own tile (O(1) per reply), covered by a JS test
- [x] #4 Tiles are built only in Tiles view and only for rows on screen; list view builds no tiles and asks for no thumbnails
- [x] #5 Libraries, chat member e-mails and the team roster are fetched with Graph $batch / bounded concurrency instead of sequential GETs, covered by Rust tests
- [x] #6 Preview and file pictures decode asynchronously at display size (sourceSize)
- [x] #7 Revisiting a folder, channel Files tab, library or Recent/Shared/Favorites shows the kept listing at once and refreshes it in the background, as Teams does
- [x] #8 No feature regresses: the perf harness drives every view it covers on the fixed build (Tiles and List, Home/Shared/Favorites, Libraries, preview, Copy link, uploads and download, both pickers and their search, channel Files); the unit and JS tests pass
- [x] #9 Channel uploads reuse one HTTP client across chunks, taking the token from the token cache (no per-chunk mint or client; renewed during long uploads)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Timing logs (target ost_drive, debug) in the drive/channel-files/picker/upload/preview/share paths; DrivePerfTest.qml harness (--drive-perf-test) that drives each action and logs DPERF lines.
2. Test data: examples/drive_perf_data creates/deletes "OST perf test" (300 small files, 3 large, nested folders, mixed types) in OST Test 2's OneDrive and an OST Test Team channel folder.
3. Baseline: build main+logs+harness on testpc2, 3 runs cold/warm; Teams desktop on testpc2 (OST Test 2) for the same actions via CDP.
4. Fixes: thumb store O(1) (thumb_store.mjs + test); virtualized tiles only in Tiles view; bounded thumbnail concurrency; Graph $batch helper (libraries, member_emails, team_roster, recent/favorites items); folder load in parallel (children, rows, shortcuts, favorites) with a short-lived favorites cache; stale-while-revalidate listing cache for OneDrive views, channel Files and libraries; channel folder cache; channel upload one client/token; streamed OneDrive/channel uploads from disk; sourceSize/asynchronous on preview and file pictures.
5. After numbers on the same build box/PC; Rust + JS tests; fmt; PR; CI/Codex; cleanup.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Measurements (TASK-0470)

Setup: OST as OST Test 2 on linuxlt (debug builds, `--drive-perf-test`, `RUST_LOG=warn,ost_drive=debug`). Before = main at 0a227a76 plus only the timing logs and harness. After = this branch before the TASK-0458 rebase, so the numbers show this work alone. Runs were interleaved before/after, three of each; "cold" is the first visit in a fresh process, "warm" the second. Test data: "OST perf test" with 300 small files (50 PNG pictures named first), nested folders 3 deep and 3 large files (20/50/100 MB) in OST Test 2's OneDrive, and the same without the large files in OST Test Team / OST test channel 2. Graph lists a folder's first 200 rows; paging past that is Q8's (TASK-0468). The folders were deleted for good afterwards.

Teams = Teams desktop on testpc2 (Windows 11, OST Test 2, same data), timed over CDP: from the click until the rows are drawn. Teams' "cold" is the first visit after a Teams restart.

All times in ms, median of 3 (the separate runs are in the task notes).

| Action | Before | After | Teams desktop |
|---|---:|---:|---:|
| OneDrive ▸ My files, cold | 3047 | 1505 | 1367 |
| My files, warm | 4571 | 29 | 887 |
| 300-item folder, cold (Tiles) | 5364 | 2393 | 1857 (List) |
| 300-item folder, warm (List) | 4893 | 41 | 1820 |
| Tiles: first screen of thumbnails (from opening the folder) | 8302 | 4524 | – |
| Thumbnail requests when the folder opens (after scrolling it all) / GUI ms spent on their answers | 205 (205) / 204–320 | 18 (41) / 0–5 | – |
| Tiles built over the whole run (Tiles, then List view) | 418 | 222 | – |
| Scroll 300 tiles (36 frames): avg / p95 frame | 16–17 / 18–19 | 16 / 20–24 | – |
| Scroll 300-row list (39 frames): avg / p95 frame | 16–19 / 19–31 | 16–17 / 18–19 | (Teams loads rows lazily) |
| Home (Recent), cold / warm | 4316 / 2900 | 1881 / 24 | 390 (warm) |
| Shared, cold / warm | 5392 / 5812 | 3353 / 47 | 695 (warm) |
| Favorites, cold / warm | 1991 / 2051 | 859 / 40 | 144 (warm) |
| Libraries list, cold | 3324 | 2466 | – |
| SharePoint library switch, cold (two libraries) | 6276 / 3896 | 2241 / 1249 | – |
| SharePoint library switch, warm | 4767 / 4275 | 14 / 19 | – |
| Channel Files tab, cold | 2350 | 1932 | 5325 (first), 3016–3134 |
| Channel Files tab, warm | 1930 | 62 | – |
| Channel test folder | 2072 | 1123 | 1882 |
| Attach picker: Home cold / warm | 1319 / 1552 | 950 / 1672 | – |
| Attach picker: My files / test folder | 1517 / 2372 | 947 / 2261 | – |
| Move/Copy picker folder search | 1382 | 918 | – |
| Preview: picture / text | 713 / 1166 | 729 / 668 | – |
| Copy link (share link created) | 2635 | 2898 | – |
| OneDrive upload 1 MB / 100 MB | 7216 / 44339 | 3704 / 42158 | – |
| Channel upload 1 MB / 100 MB (data tool, same code path as a file sent in a channel) | 5433 / 52770 | 4217 / 41748 | – |
| OneDrive download 100 MB | 4449 | 3321 | – |

Not measured in Teams: Tiles, the pickers, search, previews, Copy link, uploads and downloads (Teams' pickers and viewers would need compose and file actions in a live chat), and the Libraries page (its rows didn't match my DOM check).

Where the time went (ost_drive lines, After): a folder is now two round trips: the folder item and its children at once (~0.5–1.4 s), then SharePoint's rows and shortcuts at once (~1–1.5 s). Before, it took six sequential requests plus the whole favorites list each time. The first SharePoint call to a site still mints a token; TASK-0458's token cache, now on main, removes that.

#### Every run (ms; before runs / after runs)

| Action | Before (median) | Before runs | After (median) | After runs |
|---|---:|---|---:|---|
| root-cold | 3047 | 3967 / 3047 / 3032 | 1505 | 1406 / 1583 / 1505 |
| folder-tiles-cold | 5364 | 6845 / 4716 / 5364 | 2393 | 2655 / 2393 / 2244 |
| thumbs-first-screen | 8302 | 11816 / 8302 / 7930 | 4524 | 4742 / 4524 / 4038 |
| scroll-tiles | 600 | 584 / 600 / 606 | 583 | 589 / 583 / 580 |
| thumbs-back-to-top | 21 | 19 / 21 / 21 | 29 | 31 / 29 / 22 |
| root-warm | 4571 | 4571 / 4346 / 5037 | 29 | 27 / 29 / 29 |
| folder-warm | 4893 | 5010 / 4503 / 4893 | 41 | 41 / 39 / 44 |
| scroll-list | 687 | 641 / 687 / 744 | 645 | 646 / 645 / 640 |
| recent-cold | 4316 | 4379 / 4316 / 3789 | 1881 | 1881 / 1887 / 1808 |
| shared-cold | 5392 | 6366 / 5392 / 4371 | 3353 | 3353 / 3587 / 2955 |
| favorites-cold | 1991 | 1991 / 1680 / 2047 | 859 | 859 / 2017 / 837 |
| recent-warm | 2900 | 2900 / 2714 / 4721 | 24 | 34 / 22 / 24 |
| shared-warm | 5812 | 5812 / 6485 / 4735 | 47 | 37 / 48 / 47 |
| favorites-warm | 2051 | 4880 / 1889 / 2051 | 40 | 39 / 45 / 40 |
| libraries-cold | 3324 | 4029 / 2254 / 3324 | 2466 | 2466 / 2223 / 4052 |
| library-0-cold | 6276 | 4076 / 8583 / 6276 | 2241 | 1437 / 2348 / 2241 |
| library-1-cold | 3896 | 10081 / 3433 / 3896 | 1249 | 1249 / 1689 / 1165 |
| library-0-warm | 4767 | 6203 / 4130 / 4767 | 14 | 14 / 16 / 13 |
| library-1-warm | 4275 | 4402 / 3070 / 4275 | 19 | 16 / 19 / 19 |
| preview-image | 713 | 713 / 598 / 807 | 729 | 643 / 729 / 2048 |
| preview-text | 1166 | 1166 / 1599 / 837 | 668 | 668 / 620 / 1103 |
| share-link | 2635 | 3251 / 2635 / 2285 | 2898 | 2999 / 2166 / 2898 |
| upload-1MB | 7216 | 3554 / 7586 / 7216 | 3704 | 3455 / 3704 / 3938 |
| upload-100MB | 44339 | 45858 / 44339 / 42541 | 42158 | 40619 / 44375 / 42158 |
| download-100MB | 4449 | 12048 / 4449 / 3348 | 3321 | 3321 / 3250 / 3334 |
| picker-home-cold | 1319 | 1316 / 1319 / 1585 | 950 | 851 / 950 / 1059 |
| picker-myfiles | 1517 | 2131 / 1150 / 1517 | 947 | 947 / 1032 / 920 |
| picker-folder | 2372 | 4883 / 2022 / 2372 | 2261 | 2261 / 2234 / 2337 |
| picker-home-warm | 1552 | 1552 / 2217 / 1284 | 1672 | 1672 / 1018 / 2384 |
| search | 1382 | 1980 / 1011 / 1382 | 918 | 2000 / 918 / 785 |
| channel-files-cold | 2350 | 2350 / 1939 / 2483 | 1932 | 1631 / 3262 / 1932 |
| channel-folder | 2072 | 4620 / 1041 / 2072 | 1123 | 1071 / 3190 / 1123 |
| channel-files-warm | 1930 | 1930 / 1711 / 2450 | 62 | 59 / 62 / 65 |

Channel upload (data tool): before 1 MB 11536 / 5433 / 4459, 100 MB 54719 / 50770 / 52770; after 1 MB 4595 / 4217 / 4085, 100 MB 47736 / 41748 / 40292.

Teams desktop (testpc2): OneDrive app open 2466 (cold); My files 1367 cold, then 862 / 887 / 1037; test folder 1857 cold, then 1820 / 1677 / 2191; Home 390 / 407 / 351; Shared 835 / 679 / 695; Favorites 80 / 426 / 144; channel Shared tab 5325 (first after restart), then 3016 / 3134; channel test folder 1882.

#### Notes
- testpc1 and testpc2 WSL ran out of memory and were restarted by the coordinator mid-task; WSLg then crash-looped, so the timing runs moved to linuxlt (coordinator OK).
- Coordinated with Q8 (TASK-0468): Q8 keeps the thumbs/sitelogos disk-cache read-back and drive paging; this task builds on both.
- Rebased onto TASK-0458 (network plumbing): channel and OneDrive session uploads use its transfer client; its token cache removes the per-call token mint.

#### After rebasing onto Q8 (TASK-0468) and TASK-0458
- Thumbnails come from Q8's disk cache. Two runs of the rebased build on fresh test data: in the first, a thumbnail answer took a median 2128 ms (65 fetched); in the second, 0 ms (max 736, 49 answers).
- Q8's paging lists the whole folder (304 rows, where it was 200).
- `personal_files::upload_as` now streams a large file from disk too. Only a picture (for its preview) or a file of 4 MB or less is read whole.
- Codex fixes: any change forgets every kept listing (Recycle bin or a parent visited within 10 s shows the change). Channel upload calls take the token from the token cache, so a long upload renews it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OneDrive and SharePoint are much faster. Places you go back to show at once. Cold folder opens take half the time, and thumbnails no longer cost the GUI N × N.

Causes (measured):
- A folder open was six sequential requests (children and the folder item, then the item again for the shortcuts, then the item again for SharePoint's rows), followed by the whole favorites list on every navigation.
- Every thumbnail answer copied the `thumbs` map, so every tile's binding ran again: N × N.
- Hidden tiles (a Flow of every file, built even in List view) asked for a thumbnail for every file when a folder opened.
- Nothing was kept: going back to a folder, view, library or channel Files tab waited for the network.
- drive::libraries, files::member_emails and team_roster made one GET per item, one after another.
- Channel uploads minted a token and built a client for every 5 MiB chunk; large uploads were read whole into memory.

Fixes:
- ThumbFeed.qml with thumb_store.mjs: a thumbnail answer reaches only the tiles showing that file. Used by OneDriveView, CloudPicker and the Move/Copy picker.
- OneDrive tiles are rows in a ListView (onedrive_layout.mjs tileRows), built only in Tiles view. A tile asks for its picture after 120 ms on screen, and the backend fetches six at a time. Hidden lists and the Move/Copy picker's tiles build no rows.
- A folder opens in two stages: its item and children together, then SharePoint's rows and shortcuts together. Favorite marks are kept a minute and dropped on change. The personal site is kept per account.
- Kept listings (drive_speed::Kept), stale-while-revalidate:
  - OneDrive places and channel Files show their last answer at once; a fresh answer replaces it only when the files differ, and the scroll position is kept.
  - A listing under 10 s old isn't fetched again.
  - Any change drops the kept listings.
  - Hovering a folder for 250 ms lists it ahead (drivePrefetch).
  - Channel folders are kept for the session, libraries for five minutes.
- Graph $batch with bounded concurrency (drive_speed::graph_gets, ordered) for libraries, member e-mails, the team roster, recent and favorites items, and favorites' fallbacks.
- One upload session (client and token) per channel upload. OneDrive and chat uploads stream large files from disk over TASK-0458's transfer client.
- Pictures decode at display size: preview pictures, PDF pages (also asynchronous), tiles, For you, Details and the pickers.
- Debug timing lines (ost_drive, no names or tokens), the --drive-perf-test harness and examples/drive_perf_data.

Tests: desktop/tests/onedrive_thumbs.test.mjs covers O(1) delivery and the tile rows. Rust tests cover batch order and answers, the concurrency limit and speed-up, kept-listing LRU and freshness, the signature, libraries/e-mails/roster from batches, and the upload session. 91 passed for the touched modules on testpc1, and all JS tests pass.

Left to others:
- Paging past Graph's first 200 rows and the thumbs/sitelogos disk-cache read-back belong to Q8 (TASK-0468).
- Message images belong to conversation-load.
<!-- SECTION:FINAL_SUMMARY:END -->
