---
id: TASK-0402
title: >-
  OneDrive and apps as Teams: Open in new window, narrow Home layout, app flyout
  icon tiles
status: Done
assignee:
  - '@t402'
created_date: '2026-11-30T05:44:00Z'
updated_date: '2026-11-30T07:01:00Z'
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
- [x] #1 D-17: OneDrive's app bar menu offers Open in new window (OneDrive in its own window), as Teams desktop does it, checked side by side
- [x] #2 D-18: OneDrive Home at narrow widths (946 x 593) keeps the Recent type pills and the filter box apart, as Teams desktop does it, checked side by side
- [x] #3 D-19: The app flyout (View more apps) draws each app icon in Teams' 24 px rounded, bordered tile, as Teams desktop does it, checked side by side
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

- 2026-11-30 research (Teams 26304 on winpc as ost-test1, over CDP): OneDrive's app bar menu and its window (946 x 593, file browser frame 946 x 561). The frame resized from 600 to 1300 wide: the pane shows from 1024; the card is 16 in and 40 short of the right edge. The pills show names (without the pane from 945, with it from 1225), icons alone (from 721 / 1024) or one "All ▾" menu below that. Shared folds the same way. Home's More lists Agent. Flyout tile CSS: a 24 px img on #FAFAFA, border-radius 50% with corner-shape squircle, a 1 px colorNeutralStrokeAlpha outline.
- Built: OneDrive in coreWindowKeys and CoreAppWindow; each OneDriveView keeps its own place (request, feed, claim); onedrive_layout.mjs with Node tests in desktop/tests; the "All ▾" PillMenu (opens above when the window is short); squircle flyout tiles (RoundedCorners outline); harness --onedrive-narrow-test.
- Live on testpc2 (OST Test 3) beside winpc Teams: the OneDrive window at 946 shows names, as Teams' does; at 700, "All ▾" with its menu above; at 1300, the pane. The main window at 946 matches Teams' frame at 878 (icons, no pane, the filter box at the card's edge). The two windows keep their own places. The flyout tiles match.
- Not covered here: at narrow widths Teams moves the Activity column into the Name cell (OST keeps its columns). Teams' Agent icon in the menus is the colour Copilot mark (OST: copilot-16).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OneDrive and View more apps as Teams desktop draws them (D-17, D-18, D-19).

- OneDrive's app bar menu offers Open in new window. Its window (946 x 593, with Teams' child title row) holds the whole OneDrive app and keeps its own place, apart from the main window's.
- OneDrive's frame follows Teams' at any width (desktop/qml/onedrive_layout.mjs). Below 1024 wide there is no left pane. The card is 16 in and 40 short of the right edge. Recent's (and Shared's) pills show names, icons or one "All ▾" menu as the room before the filter box allows, so the filter box never covers them.
- View more apps draws each platform app's icon in Teams' 24 px squircle tile on #FAFAFA with a 1 px outline.

Tests: node --test desktop/tests/*.test.mjs (onedrive_layout.test.mjs); harness --onedrive-narrow-test, run live on testpc2 beside winpc Teams.
Spec: docs/spec/onedrive-rows.md, docs/spec/store.md.
<!-- SECTION:FINAL_SUMMARY:END -->
