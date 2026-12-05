---
id: TASK-0557
title: >-
  Hosted personal apps keep their page only when they opt in to Teams' app
  caching
status: To Do
assignee: []
created_date: '2026-12-05T15:04:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0556 on testpc1 (Teams 26334, ost-test1, 2026-12-05): open Shifts from View more apps, go to its "View a schedule" page, pick Calendar, reopen Shifts: Teams reloads it at its welcome page. Teams keeps an app's page only through app caching, which an app opts in to (TeamsJS registerOnLoadHandler / registerBeforeSuspendOrTerminateHandler; Teams' appCaching* ECS settings: appCachingMaxSize, appCachingExpireMinutes, appCachingUnloadTimeoutMilliseconds and the memory limits). OST keeps the page of every hosted app (the two most recent hidden ones, 10 minutes; Main.qml webAppsKept), so Shifts comes back on its inner page.

Built so far: TASK-0484 keeps hidden hosted pages (webAppsKept 2, webAppIdleMs 10 min) for speed, for every app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A hosted app that doesn't opt in to app caching starts afresh when reopened, as Teams desktop does, checked side by side
- [ ] #2 An app that opts in keeps its page within Teams' cache limits and gets its load/suspend handlers called as Teams calls them
<!-- AC:END -->
