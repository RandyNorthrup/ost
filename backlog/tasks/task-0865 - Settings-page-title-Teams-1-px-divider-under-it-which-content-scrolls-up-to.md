---
id: TASK-0865
title: 'Settings page title: Teams'' 1 px divider under it, which content scrolls up to'
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-17T07:36:00Z'
updated_date: '2026-12-19T11:06:00Z'
labels:
  - overlap
  - translucency
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Settings page title bar (data-tid=entity-header) has a 1 px bottom border, both at rest and when scrolled, with no shadow. The colour is rgb(224, 224, 224) in Light and white in High contrast, over an opaque background. The page's cards scroll under it and are cut off at that line. Source: test-infra over CDP on testpc2, Teams 26334, 2026-12-17 07:34 UTC; crops are in ~/.local/share/ost-remaining/testinfra/overlap/results-1217/teams-*-settings-s0-*.png.

OST's Settings header (SettingsView.qml, the 61 px header Rectangle) has no divider, so its cards appear cut off in mid-air with open side borders (the field agent on Randy's MacBook, via the coordinator). Dark wasn't read: Settings didn't open in that pass. Fluent's colorNeutralStroke2 is the likely token, but it needs a live read.

The overlap scan's translucency sweep found no translucency in Settings: the title is opaque. The bottom status line over the page is TASK-0854's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's Settings page title draws Teams' 1 px divider under it, at rest and while scrolled: #E0E0E0 in Light, white in High contrast, and in Dark as Teams 26334 measures
- [ ] #2 Settings' cards scroll up to that divider and are cut there, as in Teams
- [ ] #3 A harness check or test reads the divider's colour and place per theme
<!-- AC:END -->
