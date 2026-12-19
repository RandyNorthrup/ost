---
id: TASK-0764
title: 'Teams and channels spacing as Teams 26334: 4 px after each channel row'
status: Done
assignee: []
created_date: '2026-12-12T08:48:00Z'
updated_date: '2026-12-15T08:09:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams (Light, Chats pill off): OST Test Team's row 32 tall at 623, General (28) at 655, See all channels (28) at 687, See all your teams at 719: 4 px after each level-3 row (Secure Coast Network Solutions: 32 + General 28 + 4 = 64). Team rows 32, channel rows 28, names at 64 from the list's edge, as OST.
OST: TeamRows puts its header (32), channel rows (28 each) and See all channels (28) back to back with no gaps, so a team with n rows is 4n shorter than Teams'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Under an open team, each channel row and See all channels is followed by Teams' 4 px (checked on a team with at least two channels)
- [x] #2 Compared side by side with Teams desktop 26334 on testpc2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Live, 2026-12-15 04:47 UTC, testpc2, Light, OST Test 2: Teams desktop 26334 (CDP geometry) against OST (int7 build with this branch's QML). OST Test Team's header sits at y 1271 in both. After it, General, then each channel row, then See all channels, each come 32 apart in both (28 rows with Teams' 4 px after each; Teams' See all channels box is 24 tall in a slot that also ends 32 later). OST's extra row is the archived fixture channel, which Teams doesn't list (a separate task).

- Version: the 04:47 UTC check ran against Teams 26304, not 26334. Teams' own updater rolled testpc2 back at 04:39:28 UTC (the coordinator's finding; 26304 is now the reference everywhere). The 4 px spacing was first measured on 26334 (2026-12-12) and is the same on 26304.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Under an open team, each channel row is wrapped with Teams' 4 px after it, and See all channels gets the same 4 px, so rows come one every 32 px as in Teams. Checked live on 2026-12-15 at 04:47 UTC against Teams desktop on testpc2 as OST Test 2: OST Test Team's header sits at y 1271 in both apps, and General, each channel and See all channels then follow 32 apart in both. That Teams was 26304: Teams' updater rolled testpc2 back from 26334 at 04:39:28 UTC, and 26304 is now the reference build.
<!-- SECTION:FINAL_SUMMARY:END -->
