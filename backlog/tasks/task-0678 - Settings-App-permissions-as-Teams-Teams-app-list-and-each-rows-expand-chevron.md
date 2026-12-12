---
id: TASK-0678
title: >-
  Settings > App permissions as Teams: Teams' app list and each row's expand
  chevron
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-11T23:56:00Z'
updated_date: '2026-12-12T05:20:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304 worker resolver installedAppsPermissions (testpc1): your installed apps with device permissions, then favourite teams' installed apps (getTeamsInstalledApps keeps only entitlements with a definition in the reply), then apps whose permissions you changed; first 100, by name.
2. Rust permission_apps in that order and rule; tests.
3. Check the list against Teams' 16 for ost-test1 (perm probe), and the rows' chevrons.
4. Live check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Probe as ost-test1 (testpc1, 2026-12-12 03:51): the aggregatedEntitlements reply carries a definition for every team entitlement (178 across both teams), so the "no definition" hypothesis is out. Your own entitlements with device permissions are exactly Teams' 16. The 7 extras OST lists all come from team entitlements in state NotInstalled (Nearpod, ScrumGenius) or InstalledAndDeprecated (Bulletins, Employee ideas, Inspection, Issue reporting, Milestones).
- Teams' code path has no state filter: getTeamsInstalledApps returns eE(Team, cached entitlements, cached definitions) per team (Team installed apps store, 13cff3baa0014242_0). The teams are those whose conversation is a favourite (141703 BA: properties.favorite, if set, must be "true"; a team without it counts). So the difference has to be in what Teams' team store holds (sync request or cache), and it gets read over CDP before OST changes.

- Teams 26334 on testpc2 (ost-test2), 2026-12-12: Teams' IndexedDB team store (team-installed-apps-manager) holds every team entitlement, NotInstalled and InstalledAndDeprecated ones included, each with its definition. App permissions lists them: 22 apps for ost-test2, including Bulletins, Employee ideas, Inspection, Issue reporting, Milestones, Nearpod and ScrumGenius. So the rule read from Teams' code (your apps, then your favourite teams' entitlements with a definition, any state) is what 26334 shows. ost-test1's 16 on testpc1's 26304 came from that client's own team cache, not from a rule.
<!-- SECTION:NOTES:END -->
