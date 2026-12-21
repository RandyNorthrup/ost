---
id: TASK-0865
title: 'Settings page title: Teams'' 1 px divider under it, which content scrolls up to'
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-17T07:36:00Z'
updated_date: '2026-12-19T12:57:00Z'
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
- [x] #1 OST's Settings page title draws Teams' 1 px divider under it, at rest and while scrolled: #E0E0E0 in Light, white in High contrast, and in Dark as Teams 26334 measures
- [x] #2 Settings' cards scroll up to that divider and are cut there, as in Teams
- [x] #3 A harness check or test reads the divider's colour and place per theme
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26334.1703.5459.7547 (testpc2, 2026-12-19 10:44-10:49): entity-header 61 tall, border-bottom 1px #E0E0E0 Light, #0A0A0A Dark, #FFFFFF HC; the same at rest and scrolled, no shadow; scroller starts under it.
- Live (winpc WSL, OST Test 6, 12:53-12:55 UTC, --settings-divider-test per --theme): the divider at y 108, 1 px, the header's last row (header bottom 109), the page starting at 109 and clipping, at rest and scrolled 300: #e0e0e0, #0a0a0a, #ffffff; all ok.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's Settings page title now ends in Teams' 1 px divider, which the page's cards scroll up to and are cut at: #E0E0E0 in Light, #0A0A0A in Dark, white in High contrast (Teams 26334.1703.5459.7547, read over CDP on testpc2), at rest and scrolled, no shadow.

- SettingsView.qml: the header draws it as its last pixel row (through the view's typed theme; no new qmllint findings).
- --settings-divider-test reads its place and colour, where the page starts and that it clips, at rest and scrolled, per --theme.
- Live on winpc WSL in all three themes: ok.
- docs/spec/settings.md: the divider.
<!-- SECTION:FINAL_SUMMARY:END -->
