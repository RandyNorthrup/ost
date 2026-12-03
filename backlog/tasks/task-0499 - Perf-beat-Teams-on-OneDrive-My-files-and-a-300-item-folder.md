---
id: TASK-0499
title: 'Perf: beat Teams on OneDrive (My files and a 300-item folder)'
status: To Do
assignee: []
created_date: '2026-12-03T12:07:00Z'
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
- [ ] #1 onedrive_root and onedrive_folder300 medians below Teams desktop's on the same day's scoreboard
- [ ] #2 The 300-item folder lists all 300 items
<!-- AC:END -->
