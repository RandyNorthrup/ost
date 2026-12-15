---
id: TASK-0837
title: >-
  Calendar toolbar: its labels #424242 / #D6D6D6 as Teams', not #242424 /
  #FFFFFF
status: Done
assignee: []
created_date: '2026-12-15T15:55:00Z'
updated_date: '2026-12-15T23:46:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calendar toolbar draws its button labels (Today, the date range, the view, Filter, Meet now) in NeutralForeground2: #424242 in Light and #D6D6D6 in Dark and High contrast (Teams 26334 on 2026-12-12, t2_week / t3d_week / t3h_week, and 26304.1215.5447.8183 on 2026-12-15 14:3x UTC, f23_teams_l_chipclick / f23_teams_dark_day / f23_teams_hc_day; testpc2, OST Test 2, 1600 x 852; the same in both versions). OST draws them theme.text: #242424 in Light, #FFFFFF in Dark and High contrast (f23_gl / f23_gd / f23_gh_week-view, 2026-12-15 14:3x UTC, testpc2 WSL, OST Test 2). The icons are already #424242 / #D6D6D6.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The toolbar's labels (and the range's week suffix) are #424242 in Light and #D6D6D6 in Dark and High contrast; New's white on its brand fill is unchanged
- [x] #2 Compared side by side with Teams desktop in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots and the Teams version in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live (2026-12-15 23:19-23:25 UTC / 15:19-15:25 PT): this branch's build (cal35, 08f3d7134) in testpc2's WSL as OST Test 2, 1600 x 852, Light / Dark / High contrast (f26_tbl / f26_tbd / f26_tbh_week-view): the range label's core pixels #424242 in Light and #D6D6D6 in Dark and High contrast, the other labels alike, as Teams desktop 26304.1215.5447.8183's (f23_teams_l_chipclick, f23_teams_dark_day, f23_teams_hc_day; testpc2, OST Test 2, 2026-12-15 14:3x UTC) and 26334's (t2_week, t3d_week, t3h_week, 2026-12-12).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The calendar toolbar's button labels (and the range's week suffix) now use NeutralForeground2 as Teams': #424242 in Light, #D6D6D6 in Dark and High contrast (BarButton2.labelColor), where OST drew #242424 / #FFFFFF. Checked live in all three themes beside Teams 26304 and 26334 captures.
<!-- SECTION:FINAL_SUMMARY:END -->
