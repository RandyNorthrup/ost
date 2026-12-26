---
id: TASK-0678
title: >-
  Settings > App permissions as Teams: Teams' app list and each row's expand
  chevron
status: To Do
assignee: []
created_date: '2026-12-11T23:56:00Z'
updated_date: '2026-12-26T05:48:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (ost-test1): App permissions lists Avatars, Bookable desks, Copilot, Engage, Excel, Loop, Meet, Multimodal AI, OneNote, Power Apps, PowerPoint, SharePoint, Teams Immersive, Visio, Word, Workflows, each row with a chevron that expands its permissions.
OST lists Avatars, Bookable desks, Bulletins, Copilot, Employee ideas, Engage, Excel, Inspection, ... with no chevrons.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The list holds the apps Teams lists, in Teams' order, chosen as Teams chooses them
- [ ] #2 Each row expands and collapses its permissions with the chevron as Teams (keyboard and screen-reader names too)
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-25 clean-up): branch parked/task-0678-app-permissions in ~/coding/ost (12-11, 121 lines, wip commits): the App permissions list built as Teams' resolver chooses it (src/api/app_details.rs, every team entitlement with its definition, as the probes above read), the rows as Teams' buttons with dividers at 1x (SettingsView.qml), net tests updated. Missing: a rebase on main (SettingsView.qml has 42 commits since, TASK-0669's narrow-width review fixes among them), Teams' order checked against the testpc2 reading (#1), the chevron's expand and collapse from the keyboard and its names (#2, Qt 6.11 has no Accessible.expanded), and the side-by-side check (#3). Start from the branch.

Task state (2026-12-26, calendar agent): no criterion is met on main. The work in the note above is only on the local branch parked/task-0678-app-permissions: not rebased, not in a PR, none of it on origin/main. So nothing is ticked and the status stays To Do until that branch is taken up again. What's missing is listed in the note above.

2026-12-26 (calendar agent): the branch is now on the fork as parked/task-0678-app-permissions at 2ddbfa60ce4c711f15b9e2dc41ed77f5ca768230, exactly as it was, not rebased. It stays parked: the work is real and what's missing is in the notes above.
<!-- SECTION:NOTES:END -->
