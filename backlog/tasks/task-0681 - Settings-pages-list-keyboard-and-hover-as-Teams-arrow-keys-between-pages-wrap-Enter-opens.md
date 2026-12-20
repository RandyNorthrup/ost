---
id: TASK-0681
title: >-
  Settings pages list keyboard and hover as Teams: arrow keys between pages,
  wrap, Enter opens
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-11T23:57:00Z'
updated_date: '2026-12-20T17:48:00Z'
labels:
  - parity
  - desktop
  - settings
  - accessibility
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (Fluent TabList, data-tid settings-list): the page tabs take focus; Up/Down move focus between them and wrap (General Up goes to About Teams), End/Home jump, Enter or Space opens the focused page (focus alone doesn't), Tab moves into the page (first control, e.g. the Theme dropdown). Hover paints the tab white (#FFFFFF) with radius 4, like the selected one.
OST's page items take no keyboard focus at all; hover is the row hover colour.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Settings pages list is reachable with Tab and works with Up, Down, Home, End, Enter and Space as Teams, wrapping at the ends
- [x] #2 Hover and focus visuals match Teams in Light, Dark and High contrast; screen readers announce tab, name and selected state
- [x] #3 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26334.1703.5459.7547 (testpc2): 10:43 keys (Down/Up/Home/End move the focus, wrap, no opening); 14:33 Enter on a focused page opened it and moved the focus to its first control (see review-fix-queue 14:33: the read's later keys changed a setting there, reverted); 16:09 one Space on a focused page did the same (General opened, focus on its first checkbox), read only.
- OST: Enter or Space opens the page and focuses its first control. Live (winpc WSL 12:55 and testpc1 WSL 16:30, real key presses): 12/12 and 13/13 steps ok, the ring outside the focused page.

- Codex on #794 (Tab after an arrow move returned to the open page's tab) fixed in f0fa1b14e; live on winpc WSL 2026-12-20 17:45 UTC at the rebased head 0a0d6e257: --settings-tabs-test 14/14 ok, Up then Tab goes into the page.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's Settings pages list now takes the keyboard as Teams 26334's TabList, and its hover matches Teams'.

- Tab reaches the open page; Up/Down move the focus between pages without opening them and wrap at both ends; Home/End go to the first and last (settings_tabs.mjs + node tests).
- Enter or Space opens the focused page and moves the focus to its first control, as Teams does.
- Focus: a 2 px ring just outside the page (black; white in Dark and High contrast).
- Hover looks like the open page (white with a 1 px rgba(0,0,0,0.05) border; Dark #242424 with rgba(255,255,255,0.1); High contrast #1AEBFF with black text), and the label is no longer bold.
- The list is a PageTabList of PageTabs with name and selected state.
- --settings-tabs-test presses the keys for real and checks each step; live on winpc and testpc1 WSL: all steps ok.
<!-- SECTION:FINAL_SUMMARY:END -->
