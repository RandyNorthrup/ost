---
id: TASK-1051
title: 'Event page command bar: Duplicate''s glyph as Teams 26304 draws it'
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-24T03:12:00Z'
updated_date: '2026-12-31T17:38:00Z'
labels:
  - calendar
  - theme
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0812's side by side (cal33, 2026-12-18: OST's organizer page in Light, Dark and High contrast against Teams 26304's cal30 captures of the same page): the command bar matches in all three, but its Duplicate glyph differs slightly from Teams'. (The other difference seen then, Teams' items from Series on sitting 3 to 5 px further right, is text widths: TASK-0863.) Not filed at the time; filed by the 2026-12-24 closing check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Duplicate item's glyph on an event page's command bar is the icon Teams 26304 uses there (name and size from Teams' bundle or a capture), in Light, Dark and High contrast
- [x] #2 Compared side by side with Teams desktop on a test PC, the captures named in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334's glyph on the page's Duplicate is Fluent's Copy, regular, 20 px (its icon font's code point U+E5D7, CopyRegular in Outlook's scripts), read in slot s1021 (2026-12-31) in Light, Dark and High contrast; colours #424242 / #D6D6D6 / #D6D6D6. OST had square-multiple-20; now copy-20, as its calendar's right-click menu already had, on the bar and in its "..." menu. Capture: s1021/light-bar4.png beside copy-20.svg.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Duplicate on an event page's command bar has Teams' Copy icon.
<!-- SECTION:FINAL_SUMMARY:END -->
