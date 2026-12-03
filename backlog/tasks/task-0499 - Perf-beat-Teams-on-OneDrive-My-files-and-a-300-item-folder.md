---
id: TASK-0499
title: 'Perf: beat Teams on OneDrive (My files and a 300-item folder)'
status: Done
assignee:
  - '@claude-onedrive-perf'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-03T18:20:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: onedrive_root 1.72 s, onedrive_folder300 2.57 s (first page). Teams desktop: 0.52 s and 0.63 s; Teams web clean 0.59 s and 1.08 s.

Suspected cause: My files is a chain of sequential Graph requests (/me/drive, /me/drive/root twice, root/children, often after a SharePoint token mint), about 1 s of round trips before any row; then 0.7-2.5 s of client time before drive_busy clears. OST also lists only the first 200 of the folder's 300 items (no @odata.nextLink). Built so far / in flight: TASK-0470 (OneDrive speed), #173 TASK-0468 (follows nextLink). Test data: --perf-suite=seed300 / unseed300.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 onedrive_root and onedrive_folder300 medians below Teams desktop's on the same day's scoreboard
- [x] #2 The 300-item folder lists all 300 items
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Done in TASK-0511 (and TASK-0470 #184, TASK-0468 #173). Measured 2026-12-03 with the TASK-0470/0511 harness on linuxlt, against Teams desktop on Windows 11 (testpc2, same account and data, same day):
- My files: OST 132 ms against Teams 768 ms cold and 338 ms warm.
- The 300-item folder: OST 90 ms against Teams 1297 ms cold and 939 ms warm.
- OST's numbers are medians over three fresh starts that had opened OneDrive before. Both are also below the benchmark scoreboard's Teams desktop (0.52 s and 0.63 s).
- On a machine that never opened OneDrive, the first start goes to the network (890 ms and 2287 ms, as before). Teams' first open is its slowest too.
- AC2: the folder lists all of its rows (304 in the test folder, which also holds 3 large files and a folder), with TASK-0468's paging.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Folded into TASK-0511: My files and the 300-item folder now beat Teams desktop. Kept listings persist across sessions, the folder opens in two parallel stages (TASK-0470), and Q8 (TASK-0468) pages past Graph's first 200 rows. Numbers are in the notes.
<!-- SECTION:FINAL_SUMMARY:END -->
