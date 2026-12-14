---
id: TASK-0669
title: >-
  Settings left pane as Teams 26304: 280 wide at 984 and Teams' window-width
  steps (content was 100 px too narrow: overlaps and cut-off controls)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-11T23:54:00Z'
updated_date: '2026-12-12T05:20:00Z'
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
Teams: the Settings sub-nav is an AppLayout slot with inline --slot-width: 28rem (280 px), clamp(280 px, 28rem, min(400 px, 100vw - 68 - 320)); at 984 wide the nav is 68..348 and the page 348..984 (636 wide), cards 594 wide at 20. Page tabs 246 x 32 at 17 (85 in the window), one every 33, icon at 102, label at 135; About Teams at the bottom.
OST: a fixed 380-wide pane (SettingsView.qml:506, docs/spec/settings.md 'Left pane: 380 wide'), so the page is 536 wide at the same window size. Seen on testpc1: Notifications' Sound dropdowns cut off at the right edge, Privacy's 'Open Copilot activity history' button drawn over its title, Devices' 'Audio device button controls' text overlapping the next row, Recognition's text running past the card.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/spec/settings.md corrected; checked side by side with Teams desktop in Light, Dark and High contrast
- [x] #2 At 984x780 every Settings page's cards are 594 wide at x 368, and Privacy, Devices and Recognition have no text or control overlapping or running past its card (Notifications' dropdown and sound rows are TASK-0670's container-query layout)
- [x] #3 The Settings left pane follows Teams' sub-nav slot widths (280 below 1024, 320 from 1024, 380 from 1280, 420 from 1500, 500 from 1680, clamped to 280..min(560, window - 388)), with the pages, Find in Settings and About laid out inside it as Teams; the cards fill the page less 42
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' slot rules over CDP (matched CSS) and emulate widths 984/1280/1600/1920.
2. Size the pane, Find in Settings and the page items from the window width; cards = page - 42.
3. Keep card text and right-hand controls inside the card at any width (Card title room, Recognition, App permissions, channel rows).
4. Spec, qmllint, live check at 984 and 1300 on testpc1.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 (testpc1, CDP with Emulation.setDeviceMetricsOverride): the sub-nav slot's --slot-width steps 28rem/32rem/38rem/42rem/50rem at <1024/1024/1280/1500/1680, clamp(280px, w, min(560px, 100vw - 388px)); cards are the page less 42 (594 at 984, 790 at 1280, 1070 at 1600, 1310 at 1920).
- Live 2026-12-12, OST as test3 on testpc1: at 984x780 the page is 636 wide at x 348 and Privacy, Devices and Recognition have no overlaps; at 1300x780 the pane is 380 and the page 852 (cards 810), Recognition and App permissions keep their buttons and chevrons at the card's end.

- Teams 26334 on testpc2 (ost-test2), 2026-12-12, CDP at 984 in Light: the Settings pane is the same (280, the page 636 at x 348).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Settings left pane follows Teams 26304's sub-nav slot: 280 wide below 1024, then 320, 380 from 1280, 420 from 1500 and 500 from 1680 (clamped to 280..min(560, window - 388)), with Find in Settings, the page items and About inside it; the cards fill the page less 42 (594 at 984, 790 at 1280). OST's pane was a fixed 380, which left the page 100 px narrower than Teams' at 984 and made several cards draw over themselves.

Changes:
- SettingsView: the pane width from the window width; Find in Settings, page items and search hits follow it; the page column is the page less 42.
- SettingsParts.Card: a set wrap width never runs past the card's trailing control or edge.
- Recognition, App permissions and the channel notification rows keep their text, buttons, chevrons and toggles anchored to the card's end at any width; the Devices "Audio device button controls" row grows with its wrapped text.
- docs/spec/settings.md: the slot steps and the card rule.

Checks: Teams measured over CDP with emulated widths 984/1280/1600/1920; OST live on testpc1 at 984x780 (page 636 at x 348; Privacy, Devices, Recognition without overlaps) and 1300x780 (pane 380, cards 810); Light, Dark and High contrast pane geometry; qmllint 0 above the baseline.

Notifications' dropdown rows (TASK-0670), Recognition's 26304 cards (TASK-0677) and the Devices rows (TASK-0688) are their own tasks.
<!-- SECTION:FINAL_SUMMARY:END -->
