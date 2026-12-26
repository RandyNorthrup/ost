---
id: TASK-0722
title: 'Store: Manage your apps update badge as Teams (installed apps with updates)'
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-12T01:52:00Z'
updated_date: '2026-12-26T05:42:00Z'
labels:
  - parity
  - desktop
  - store
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split from TASK-0686. Teams 26304's Store header gear (store-v2-manage-apps-update-badge) shows a danger badge with the number of installed apps that have an update (installedAppsForUser.updateCount, sortType MRU). Its tooltip and name are "{{numberOfUpdates}} app updates available" (extensibility kbftverka), or "App update available" (k5058esn4) for one. The badge hides once Manage your apps is opened (appsBadgeRead). On testpc1 ost-test1 has one. OST's api::manage_apps builds the list from entitlements and knows no updates (it should also sort apps with an update first).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Manage your apps knows which installed apps have an update, as Teams' installedAppsForUser (isUpdateAvailable, updateCount), from Teams' source
- [ ] #2 The Store's gear shows Teams' danger badge, tooltip and name while there are updates and you haven't opened Manage your apps since
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Covers TASK-0686's third item, the Store's "Manage your apps" update badge. It moved out of TASK-0686 because it needs installedAppsForUser.updateCount, a data change of its own.

Built so far: branch parked/task-0722-update-badge (3 commits on 2026-12-11's main, tip 25d9db0d4): installedAppsForUser.updateCount read in manage_apps.rs, the Manage your apps badge in StoreView and its seen mark; work in progress, not yet on main. It is carried over by hand onto a fresh branch from main.

State check 2026-12-26 (meetx, main babc5d5f7): nothing of it is on main (no installedAppsForUser updateCount read, no badge on the Store's gear); the work is only on the local branch parked/task-0722-update-badge. No criterion is proven, so none is ticked. Missing: the work carried onto a fresh branch from main with its tests, then #3's side-by-side check against Teams desktop. Status stays In Progress (parked, still assigned).
<!-- SECTION:NOTES:END -->
