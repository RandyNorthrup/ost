---
id: TASK-0678
title: >-
  Settings > App permissions as Teams: Teams' app list and each row's expand
  chevron
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-11T23:56:00Z'
updated_date: '2026-12-28T09:41:00Z'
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

2026-12-28 (calendar agent): taken up again on main of the day; the parked branch's rule and rows are in it, checked against Teams 26334's own code (the worker's installedAppsPermissions resolver and the settings app's page). New against the notes above: only the teams your list shows count (a hidden team's isFavorite is false), a team's app without a definition in its teams' answer isn't looked up, each app is a panel of its own (several stay open), a preapproved app says so until each permission has a choice of your own, a switch is named by its title and subtitle, and an app without a picture has the Apps icon. TASK-0297's commit had dropped the line that hides On and Off from three switches: these, the diagnostic data viewer's and those of Follow-ups' days, where the word lay on the text beside it; all three have it again. Expanded and collapsed are said in the button's name, as in the chat list: Qt's Accessible has no aria-expanded. Teams also puts the focus on the page's Learn more link when the page opens; that isn't taken over, the list of pages keeps it. Open: #3, the side by side (slot on testpc2, 2026-12-30), and with it #1's reading of the two lists. Tests: desktop/tests/tst_settings_app_permissions.qml and app_details' own.

Built so far (#1244, on main since 2026-12-28): #1's list as Teams' resolver chooses it and #2's rows with their chevron. Open: #3, the side by side with Teams desktop, and with it the ticks for #1 and #2 (slot on testpc2, 2026-12-30). The branch parked/task-0678-app-permissions named above is gone; its work is in #1244.
<!-- SECTION:NOTES:END -->
