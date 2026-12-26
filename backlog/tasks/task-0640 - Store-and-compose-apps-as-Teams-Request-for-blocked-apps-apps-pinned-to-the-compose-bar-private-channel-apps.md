---
id: TASK-0640
title: >-
  Store and compose apps as Teams: Request for blocked apps, apps pinned to the
  compose bar, private-channel apps
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-25T22:28:00Z'
labels:
  - parity
  - desktop
  - apps
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Store (docs/parity/files-apps.md §20; docs/spec/store.md): a blocked app (Requires approval) offers Request, which sends Teams' app request to the admin; apps can be pinned to the compose bar from Actions and apps; private channels manage their own apps.
Gap items: docs/parity/gaps-shell-calendar-files.md §19 (2 items).
Built so far: Store tabs Home / Featured / Categories / Devices and the Ready to add / Requires approval filter (TASK-0076, TASK-0077, StoreView.qml:145, 534); Add installs (AppDetailsDialog.qml:68-73); Actions and apps in the compose box (TASK-0085, ComposeBox.qml:2163); the team Apps tab (ManageTeam.qml:41).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A blocked app's details show Teams' Request button and flow, and the request reaches the tenant's admin center as Teams' does
- [x] #2 Apps can be pinned to and unpinned from the compose bar as in Teams, and the pins persist where Teams keeps them
- [x] #3 Private channels show and manage their apps as Teams does
- [ ] #4 Checked side by side with Teams desktop on winpc
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's own code for Request (appAccessRequests), compose-bar pinning (messageextensions/pinned) and private channels' apps (channels/{id}/apps/entitlements + statuses); check each in Teams desktop on winpc and Teams web as ost-test3.
2. api: store_content::request_app / app_request / private_channel_apps; app host request_app / load_app_request.
3. Manage channel: Apps and Tags for private and shared channels, Teams' empty state.
4. Request dialog in AppDetailsDialog, captured from Teams during an approved, time-boxed admin change (one unused app restricted so only ost-test3 is blocked; restored within 30 min).
5. Net tests; live checks on testpc1 WSL; spec docs/spec/store.md §10.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304, 2026-12-09:
- Request: POST {mt}/beta/users/apps/{appId}/appAccessRequests (body {reasonForRequest} only with a reason); GET reads {id, status, createdBy, createdDateTime, fulfillmentState} (worker's userAppRequestService).
- AC #2: Teams 26304 has no pin UI. Its code still carries PIN_MESSAGE_EXTENSION (POST {mt}/beta/users/apps/messageextensions/pinned [{appId,isFavorited,order}]), but Actions and apps (the + flyout) shows no menu on any app (right-click and hover tried on each, winpc) and the compose bar shows no app glyphs. OST matches: no pin option.
- AC #3: Teams web's Manage channel for a private channel: Members, Analytics, Apps, Tags. Apps = GET channels/{id}/apps/entitlements filtered by apps/statuses; none: 'Apps are not available yet' / 'Go to app store to add apps to this channel' / Open app store. OST matches (live on testpc1 as ost-test3, channel 'OST TASK-0640 private').
- AC #1 live capture waits on the Chrome Control browser for the approved admin window (coordinator).

Tenant window 2026-12-10 (approved by the coordinator): Gainsight Sally (a65264c2-0747-4fd1-aea3-22dfd2ee2ad4; uninstalled, Installed for: No one, needs a paid Gainsight instance, so Brian has it neither installed nor pinned) restricted in the Teams admin center to Specific users ost-test1, ost-test2, Brian@briannorthrup.com and Randy at 00:38:14 UTC, restored to Everyone at 00:54:09 UTC (confirmed: Available to Everyone, Installed for No one).
- The availability change hadn't reached ost-test3 by the restore: Teams web and OST both still read the app as not blocked (isBlocked false) after 13 minutes, so Teams' own blocked details page wasn't seen live. OST's blocked page is built from Teams 26304's code and en-us strings (docs/spec/store.md §10).
- OST's Request (--app-details=<id> --app-request --app-request-send) as ost-test3 at 00:52:28 UTC: POST appAccessRequests with the reason, then GET read it back ({createdBy: test3's id, createdDateTime, reasonForRequest, requestId}). The admin center showed it under the app's User requests (OST Test 3, ost-test3@scnetsolutions.com, 'OST TASK-0640 request test'). It was denied there (Deny all, 1 request); the list then read 'No user requests'. No notification mail reached test3. Evidence screenshot kept in the agent's scratch (admin-user-requests.png).
<!-- SECTION:NOTES:END -->
