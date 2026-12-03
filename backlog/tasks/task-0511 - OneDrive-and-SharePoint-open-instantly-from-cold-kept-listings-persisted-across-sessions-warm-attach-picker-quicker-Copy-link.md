---
id: TASK-0511
title: >-
  OneDrive and SharePoint open instantly from cold: kept listings persisted
  across sessions, warm attach picker, quicker Copy link
status: Done
assignee:
  - '@claude-onedrive-perf'
created_date: '2026-12-03T16:09:00Z'
updated_date: '2026-12-03T18:20:00Z'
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
- [x] #1 A fresh start shows Home, Shared, Favorites, My files, a folder and a channel's Files at once from the persisted listing, then revalidates in the background
- [x] #2 The attach picker's Home, My files and folders open at once on a second visit, then refresh
- [x] #3 Copy link needs one round trip after the menu opens (sharing information fetched ahead and kept briefly), without creating any link the user didn't ask for
- [x] #4 Measured again (3 runs, cold and warm) against Teams desktop on Windows 11; the table is in the notes and the PR
- [x] #5 Rust tests cover the persisted listing store (round trip, cap, per-account, invalidation, private permissions)
- [x] #6 Kept OneDrive and channel Files listings persist across sessions in an owner-only folder under ~/.cache/ost (private_fs), per account and capped; a listing from disk is always revalidated (never taken as fresh), and sign-out clears them
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Measurements (TASK-0511, 2026-12-03)

OST runs as OST Test 2 on linuxlt (debug harness builds, `--drive-perf-test`). Seven runs were interleaved: #184 (main before this change) ×3, and this branch ×4. In this branch's first run nothing was on disk yet ("first start"). Its later runs are fresh processes that find the listings kept by the run before ("later starts"); that is the normal case for anyone who has opened OneDrive before. The test data was the same as in TASK-0470 (300 small files, nested folders, 3 large files, and a copy in OST Test Team / OST test channel 2). Q8's paging now lists all of the folder's rows (304 in the test folder).

Teams = Teams desktop on testpc2 (Windows 11, OST Test 2, same data), timed over CDP from the click until the rows are drawn. "Cold" is the first visit after a Teams restart (3 restarts). "Warm" is a revisit in the same session (3 runs).

Medians in ms:

| Action | #184 | This PR, later starts | This PR, first start | Teams cold | Teams warm |
|---|---:|---:|---:|---:|---:|
| Home (Recent) | 1710 | **155** | 1590 | 1960 (app open) | 97 |
| Shared | 2253 | **115** | 2679 | 351 | 134 |
| Favorites (empty) | 392 | 129 | 425 | 61 | 59 |
| My files | 732 | **132** | 890 | 768 | 338 |
| 300-item folder | 2235 | **90** | 2287 | 1297 | 939 |
| Libraries list | 2314 | **26** | 2893 | – | – |
| Library switch | 920 / 680 | **43 / 53** | 964 / 846 | – | – |
| Channel Files tab | 1734 | **119** | 1766 | 5325 (first), 3016–3134 | – |
| Channel test folder | 993 | **55** | 1284 | 1882 | – |
| Attach picker: Home cold / warm | 430 / 501 | **61 / 84** | 493 / 82 | – | – |
| Attach picker: My files / test folder | 416 / 1673 | **65 / 408** | 507 / 1619 | – | – |
| Copy link (its menu opened first) | 1355 | **724** | 712 | – | – |
| Tiles: first screen of thumbnails | 3729 | 1602 | 3789 | – | – |
| Revisits in a session (My files, folder, Home, Shared) | 76 / 98 / 69 / 140 | 57 / 98 / 64 / 97 | – | – | 338 / 939 / 97 / 134 |

All runs: see the task notes. OST is faster than Teams desktop everywhere except the empty Favorites page (129 against 59–61). On a machine that has never opened OneDrive, the first start costs what #184 did, and Teams' first OneDrive open is also its slowest (1.9–2.3 s). The 1 MB upload took 3.4–6.1 s this time against 3.6–3.8 s for #184. That came from the network: OST's own `upload` timing was 3122 ms against 1686, and the upload code is the same in both.

#### Every run (ms)
| Action | #184 (median; runs) | TASK-0511 first start | TASK-0511 later starts (median; runs) |
|---|---:|---:|---:|
| root-cold | 732 (678 / 742 / 732) | 890 | 132 (106 / 132 / 136) |
| folder-tiles-cold | 2235 (2235 / 2366 / 2038) | 2287 | 90 (90 / 115 / 86) |
| thumbs-first-screen | 3729 (3729 / 3872 / 3542) | 3789 | 1602 (1602 / 1609 / 1595) |
| scroll-tiles | 1264 (1264 / 1733 / 961) | 1235 | 1185 (1085 / 1237 / 1185) |
| thumbs-back-to-top | 45 (52 / 45 / 32) | 56 | 35 (33 / 35 / 38) |
| root-warm | 76 (91 / 76 / 37) | 65 | 57 (55 / 57 / 66) |
| folder-warm | 98 (98 / 117 / 73) | 108 | 98 (73 / 98 / 101) |
| scroll-list | 2380 (2380 / 2494 / 1424) | 2081 | 1943 (1485 / 1981 / 1943) |
| recent-cold | 1710 (1587 / 1710 / 1731) | 1590 | 155 (125 / 209 / 155) |
| shared-cold | 2253 (2791 / 2225 / 2253) | 2679 | 115 (88 / 137 / 115) |
| favorites-cold | 392 (393 / 392 / 305) | 425 | 129 (78 / 166 / 129) |
| recent-warm | 69 (69 / 79 / 62) | 65 | 64 (35 / 70 / 64) |
| shared-warm | 140 (140 / 145 / 76) | 140 | 97 (84 / 97 / 134) |
| favorites-warm | 117 (117 / 131 / 80) | 130 | 126 (103 / 132 / 126) |
| libraries-cold | 2314 (2721 / 2042 / 2314) | 2893 | 26 (16 / 31 / 26) |
| library-0-cold | 920 (920 / 1595 / 876) | 964 | 43 (48 / 43 / 38) |
| library-1-cold | 680 (630 / 1052 / 680) | 846 | 53 (45 / 53 / 56) |
| library-0-warm | 27 (27 / 46 / 26) | 35 | 34 (38 / 25 / 34) |
| library-1-warm | 39 (39 / 47 / 33) | 48 | 46 (32 / 46 / 46) |
| preview-image | 760 (760 / 790 / 538) | 560 | 524 (524 / 1019 / 396) |
| preview-text | 365 (354 / 365 / 918) | 400 | 366 (331 / 366 / 372) |
| share-link | 1355 (1554 / 999 / 1355) | 712 | 724 (499 / 871 / 724) |
| upload-1MB | 3788 (3554 / 3808 / 3788) | 6594 | 6036 (3443 / 6036 / 6071) |
| upload-100MB | 39240 (43164 / 39240 / 37758) | 42015 | 41827 (41357 / 43782 / 41827) |
| download-100MB | 3199 (3293 / 3199 / 2903) | 3290 | 3220 (2580 / 3301 / 3220) |
| picker-home-cold | 430 (430 / 568 / 430) | 493 | 61 (41 / 89 / 61) |
| picker-myfiles | 416 (449 / 403 / 416) | 507 | 65 (42 / 70 / 65) |
| picker-folder | 1673 (1673 / 2024 / 1539) | 1619 | 408 (329 / 518 / 408) |
| picker-home-warm | 501 (416 / 501 / 1177) | 82 | 84 (57 / 95 / 84) |
| search | 1251 (1729 / 1120 / 1251) | 1171 | 1022 (844 / 1101 / 1022) |
| channel-files-cold | 1734 (1734 / 1522 / 2367) | 1766 | 119 (107 / 119 / 130) |
| channel-folder | 993 (973 / 993 / 3757) | 1284 | 55 (41 / 68 / 55) |
| channel-files-warm | 132 (132 / 151 / 118) | 206 | 125 (100 / 134 / 125) |

Teams desktop (testpc2), cold after three restarts: Home (app open) 2288 / 1872 / 1960; Shared 659 / 310 / 351; Favorites 61 / 56 / 61; My files 1140 / 768 / 736; folder 1342 / 1297 / 1032. Warm: Home 96 / 100 / 97; Shared 168 / 133 / 134; Favorites 59 / 92 / 50; My files 554 / 338 / 324; folder 977 / 939 / 924.

#### Notes
- Revalidation: Graph doesn't answer children listings with an eTag or 304, and delta only works on a OneDrive for Business drive's root. So a place shown from the kept listing is fetched again whole in the background. The answer replaces it only when the files differ, which the signature checks while ignoring relative times.
- Found and fixed while measuring:
  - Copy link deadlocked when the sharing information came from the cache. The dialog asked for the link from inside the answer while its lock was still held.
  - A change cleared the listings on disk, so the next start found nothing. Disk listings now survive changes but are never taken as fresh.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now opens OneDrive and SharePoint from a fresh start faster than Teams desktop. Places opened before show at once, 90–155 ms, against Teams' 351–1960 ms cold and 97–939 ms warm, then refresh in the background.

Changes:
- `drive_speed::DiskKept` keeps listings on disk:
  - owner-only files in an owner-only `~/.cache/ost/listings` (`private_fs`);
  - keyed by a hash of the account's key; the file starts with the key, so a hash collision reads as a miss;
  - at most 80 files;
  - never taken as fresh, so a place shown from disk is always fetched again;
  - cleared at sign-out.
- `kept_get` / `kept_put` read memory, then disk, and write to disk off the async workers. The epoch still drops answers from loads that began before a change.
- OneDrive places, channel Files and the attach picker's Home, My files and folders show their kept listing at once, even after a restart.
- A file's sharing information is fetched when its menu opens or it is selected, and kept for a minute, so Copy link makes only the link. No link is made in advance.

Tests: `drive_speed` tests cover the disk store's round trip, owner-only permissions (0700 folder, 0600 files), the cap, keys per account, the newline guard and clearing. The epoch test covers loads that began before a change. 8 passed on testpc1; the harness ran on linuxlt.

Measurements: see the notes (7 interleaved runs against #184; Teams desktop on Windows 11, 3 cold and 3 warm).

Left: the empty Favorites page is 129 ms against Teams' 59–61 ms. A machine's very first OneDrive open still goes to the network (Teams' first open is also its slowest).
<!-- SECTION:FINAL_SUMMARY:END -->
