---
id: TASK-0402
title: >-
  OneDrive and apps as Teams: Open in new window, narrow Home layout, app flyout
  icon tiles
status: In Progress
assignee:
  - '@t402'
created_date: '2026-11-30T05:44:00Z'
updated_date: '2026-11-30T06:36:00Z'
labels: []
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope D), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditD.md, under its D-number, with screenshots and text dumps in audit/shots-D/ (t-* Teams, o-* OST).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 D-17: OneDrive's app bar menu offers Open in new window (OneDrive in its own window), as Teams desktop does it, checked side by side
- [ ] #2 D-18: OneDrive Home at narrow widths (946 x 593) keeps the Recent type pills and the filter box apart, as Teams desktop does it, checked side by side
- [ ] #3 D-19: The app flyout (View more apps) draws each app icon in Teams' 24 px rounded, bordered tile, as Teams desktop does it, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams live on winpc (ost-test1): OneDrive's app bar menu and its pop-out, OneDrive's file browser frame resized 600-1300 wide (pane, card, Recent pills, filter box), the View more apps tiles' CSS.
2. D-17: OneDrive in coreWindowKeys; CoreAppWindow hosts OneDriveView; each OneDriveView keeps its own place over the backend's single drive feed (request/claim).
3. D-18: onedrive_layout.mjs (pane from 1024, card 16/40 margins, pill fit labels/icons/menu) used by OneDriveView; All ▾ menu; Node unit tests.
4. D-19: flyout tiles as Teams' (24 px img on #FAFAFA, squircle clip, 1 px 5% outline); RoundedCorners outline.
5. Harness --onedrive-narrow-test; spec (onedrive-rows.md, store.md); live side by side on testpc2 vs winpc Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: AppRail.qml's tile menu (About, Share app, moves, Unpin, Customize app bar) and its Open in new window for hosted apps, Copilot and the core windows (chat, teams, activity, calls, events) via CoreAppWindow.qml, but not OneDrive (Teams offers it through enablePersonalAppsPopOut for OneDrive's personal app). OneDriveView.qml's Home with the Recent pills and filter box (responsive pill labels), and the app flyout with search and Teams' app list.
<!-- SECTION:NOTES:END -->
