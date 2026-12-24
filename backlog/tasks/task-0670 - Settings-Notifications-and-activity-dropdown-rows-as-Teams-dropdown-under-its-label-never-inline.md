---
id: TASK-0670
title: >-
  Settings > Notifications and activity: dropdown rows as Teams (dropdown under
  its label, never inline)
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-11T23:54:00Z'
updated_date: '2026-12-19T12:57:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (data-tid notifications-dropdown-widget): a flex row with wrap, padding 15 56 15 20, column-gap 20; the header (icon + label) first, then the Dropdown at width 100% with margin-left 40 and margin-top 6, so it always sits under its label (e.g. 'Chat message notifications' label at 21, dropdown at 61, 524 x 32 in a 594 card). The Fluent Dropdown: 1 px #D1D1D1 border, #616161 bottom, radius 4; brand 2 px underline only while focused.
OST puts the dropdown to the right of a truncated label ('Channel and team @...', 'Personal @mentions'), and on testpc1 the 'Meeting chat notifications for meetings I've accepted / marked as tentative' labels overlap the next row and the Presence row's 'Manage notifications' button covers its text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every dropdown setting on Notifications and activity shows its full label with the dropdown below it as Teams (padding, 40 indent, 6 gap, widths) in Light, Dark and High contrast
- [x] #2 No label is truncated or overlaps another row at 984x780 or at a wide window
- [x] #3 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams 26334 (testpc2, CDP): rows at 1600 and 984 (emulated and a real resize), dropdown states, Light/Dark/HC; then sweep 720-1600 to find each layout change to 1 px.
2. Put the breakpoints and geometry in desktop/qml/settings_rows.mjs with node tests.
3. Stack the card rows (SettingsParts.Card stackTrailing), @Mentions, meeting chat and Calendar rows on the content pane width; Dismiss-after beside from 834; Sound columns from the card width.
4. Harness check (--notif-rows-test: boxes, pictures, overlap scan) on winpc at Teams widths and the breakpoints.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26334.1703.5459.7547 (testpc2, 2026-12-19): rows keyed on the page area (slot-container) width: dropdown beside from 768, under the label (6 gap, 40 in, stretched; right pad 56 -> 8) below; Dismiss-after beside from 834; Sound stacks only below 420 (a window under 768, below OST's 800 minimum). Override and real resize agreed at 984.
- Dropdown in Dark: #292929 button and listbox (Fluent NeutralBackground1), OST used #1F1F1F: fixed in OutlineDropdown (theme.input/menu).
- Sound dropdowns were at a fixed x for a 790 card and ran past a 594 card at 984: now right-anchored, columns from the card width.

- Live (winpc WSL, OST Test 6, 2026-12-19 12:51-12:53 UTC, --notif-rows-test at 1000x800, 1155, 1156, 1221, 1222, 1280 and 1616x868): stacked at area 767 (window 1155), beside at 768 (1156); Dismiss-after stacked at 833, beside at 834; at window 1280 (list 380, area 832) the rows beside and Dismiss-after under its label, as Teams. Stacked boxes in a 610 card: card rows 60.7 to 601 (9 in), @Mentions 63.6 to 600, meeting chat and Calendar 57 to 600, label to dropdown 26; Sound 242 + 242 columns, dropdown ends 45 in. 16 dropdowns at each size, no label cut short, overlap scan 0 findings in all 42 views.
- main at 1000 (0865's and 0681's builds, same run): the Sound dropdowns run past the card's edge.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Settings > Notifications and activity's dropdown rows now wrap as Teams 26334's, at Teams' measured breakpoints, keyed on the page area's width (window less app bar and pages list) as Teams' slot-container is.

- Rows (Missed activity emails, Chat message, @Mentions, Replies, Likes, Reminders, meeting chat, Calendar): dropdown beside the label from a 768 wide area, under it below (6 gap, from the label's x, to 9-10 in from the card's edge). Calendar labels wrap instead of eliding.
- Dismiss notifications after: beside from 834, under its label below.
- Sound: dropdowns and label columns follow the card's width (two equal columns, dropdown up to 248.7, 45 in from the edge); on main they ran past the card at 1000.
- Outline dropdown and its listbox on Fluent's NeutralBackground1 (#292929 in Dark, was #1F1F1F).
- settings_rows.mjs + node tests (red-drilled); SettingsParts.Card stackTrailing; --notif-rows-test; spec updated.
- Live on winpc WSL at Teams' widths and every breakpoint: boxes as measured, nothing cut short, overlap scan clean.
<!-- SECTION:FINAL_SUMMARY:END -->
