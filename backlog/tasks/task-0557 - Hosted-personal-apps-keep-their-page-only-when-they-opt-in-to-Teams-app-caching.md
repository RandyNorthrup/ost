---
id: TASK-0557
title: >-
  Hosted personal apps keep their page only when they opt in to Teams' app
  caching
status: Done
assignee:
  - '@claude'
created_date: '2026-12-05T15:04:00Z'
updated_date: '2026-12-08T01:11:00Z'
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
- [x] #1 A hosted app that doesn't opt in to app caching starts afresh when reopened, as Teams desktop does, checked side by side
- [x] #2 An app that opts in keeps its page within Teams' cache limits and gets its load/suspend handlers called as Teams calls them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams desktop (testpc1, CDP): which hosted apps register load/beforeUnload, what Teams posts on hide/reopen, cache size/expiry (client code + ECS).
2. app_host.js: report opt-in, suspend (beforeUnload/readyToUnload), resume (load), hidden-call allowlist and request cap.
3. WebApp.qml suspendHost/resumeHost with unload timeout; Main.qml unloads non-opted-in apps on hide, keeps opted-in within ECS limits (api::app_caching).
4. Tests: node host tests, Rust limits tests, --app-caching-test harness; live side by side.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Measured Teams desktop 26334 on testpc1 (ost-test1) over WebView2 CDP, 2026-12-08 00:00-00:40 UTC: Copilot, Planner, OneNote, OneDrive and a Viva Engage community register load+beforeUnload and stay hidden (cacheable-iframe kept); Shifts, Whiteboard, Clipchamp and Avatars do not and their frame is removed on leaving. Teams posts beforeUnload (no args), the app answers readyToUnload; reopening posts load [{entityId, contentUrl}] and the app answers appInitialization.success with no new initialize. Max 2 kept, least recently hidden goes first (Copilot>Planner>OneNote>OneDrive>Engage sequence).
- Teams client code (bundle 245775/927719): isAppRegisteredForCaching = load && beforeUnload; unload timeout appCachingUnloadTimeoutMilliseconds 15 s; main content expiry appCachingExpireMinutesMainContent 30 (Copilot licence 60, max size Copilot 2); requests while cached limited to appCachingRequestAllowedWhenCached, 10 requests/5 min, 2 violations. Live ECS (test2) only overrides appCachingMaxSizeCopilotNS=2 and memory flags.

- OST live on linuxlt (ost-test1/spatest, harness build of this branch, --app-caching-test): Planner, Copilot and OneNote opt in, are kept (cached) and come back on the same page with Teams' load event (success within 0.25 s, the harness's tick); Shifts, Clipchamp and Whiteboard are unloaded when hidden and reopen afresh (Shifts at its loading page), as in Teams. No hidden-call evictions in normal use (an early per-call count evicted Planner; changed to Teams' audit rounds).
- Teams on testpc1 kept the hidden OneDrive page for at least 58 minutes: its 30-minute expiry is checked only in its memory monitor's audit, which didn't run there. OST unloads at the configured 30 minutes (memory); documented in docs/spec/app-host.md.
- Not done: Teams' memory monitoring of kept frames (225 MB) and preloading.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hosted apps now keep their page across reopen only when they opt in to Teams' app caching, as Teams desktop does.

- Measured Teams desktop 26334 (testpc1, ost-test1): Copilot, Planner, OneNote, OneDrive and Viva Engage register load + beforeUnload and are kept; Shifts, Whiteboard, Clipchamp and Avatars are removed when hidden. Teams posts beforeUnload, waits for readyToUnload (15 s), and on reopen posts load [{entityId, contentUrl}]. Limits from Teams' code and ECS: 2 kept apps (LRU), 30 min (60 with a Copilot licence), only allowed calls while hidden, 10 calls per audit round / 2 violations.
- app_host.js: reports opt-in (caching event), suspend (beforeUnload/readyToUnload), resume (load), filters calls while hidden and audits them per round.
- WebApp.qml suspendHost/resumeHost with the unload timeout; Main.qml unloads a hidden app that did not opt in at once and keeps opted-in ones within the limits; api::app_caching reads Teams' ECS settings with Teams' defaults (backend.appCachingLimits).
- --app-caching-test harness; docs/spec/app-host.md "App caching".

Performance: opted-in apps (Planner, Copilot, OneNote, Engage) still come back on the same page at once (load answered within 0.25 s live); only apps Teams itself reloads start afresh.

Tests: node --test desktop/tests/app_host.test.mjs (3 new), api::app_caching unit tests. Live: OST on linuxlt beside Teams on testpc1.
Not done: Teams' memory monitoring of kept frames and preloading. Teams on testpc1 kept a page past its 30-minute expiry (its audit didn't run); OST unloads at 30 minutes.
<!-- SECTION:FINAL_SUMMARY:END -->
