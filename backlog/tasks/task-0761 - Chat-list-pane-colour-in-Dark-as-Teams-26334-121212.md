---
id: TASK-0761
title: Chat list pane colour in Dark as Teams 26334 (#121212)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T08:47:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams Dark: the chat list pane's pixels are #121212 (its translucent fill over the #0A0A0A Mica backdrop); the app bar and title bar #0A0A0A and the conversation #1F1F1F match OST.
OST Dark: the list pane is theme.pane #1A1A1A (Light #F5F5F5 and High contrast #000000 already match).

theme.pane is every list pane's colour; check whether Teams' other mid-nav panes (Activity, Calendar's, Calls) use the same #121212 before changing the token, else give the chat list its own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The chat list pane in Dark is Teams 26304's #1A1A1A (the reference build; real pixels on Chat and Activity, 2026-12-15), which main already draws
- [x] #2 Other panes that share theme.pane are left as they are: Teams 26304's Activity pane is #1A1A1A too
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-15 04:41 UTC, testpc2, Teams desktop 26334 in Dark (page screenshot, real pixels): the list pane is #1A1A1A on Chat and on Activity; the main area is #292929. The #121212 in this task came from reading the styles (a 0.5-alpha layer) and was wrong. #516, which set #121212, is closed. Main's theme.pane (#1A1A1A) was right all along, so the criteria were reworded to Teams' real value and nothing changes in the code.

- Correction (2026-12-15 08:10 UTC): the 04:41 UTC pixels came from Teams 26304, not 26334. Teams' own updater rolled testpc2 back from 26334 at 04:39:28 UTC, and 26304 is now the reference build everywhere. So the #121212 measured on 26334 (2026-12-12) wasn't wrong; it was 26334's value. 26304 draws #1A1A1A, which main has, and #516 (#121212) is closed for that reason.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. No code change. Real pixels on testpc2 (2026-12-15) showed Teams 26304, the reference build, draws the Dark chat list pane #1A1A1A, which main's theme.pane already was; the #121212 came from 26334, and #516 (which set it) was closed. The criteria record 26304's value; other panes sharing theme.pane stay as they are.
<!-- SECTION:FINAL_SUMMARY:END -->
