---
id: TASK-0483
title: >-
  Auth windows and the shared web profile: review Q14 (H-07, M-03, debug env,
  renewal frames)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T11:24:00Z'
updated_date: '2026-12-03T11:25:00Z'
labels:
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review batch Q14 (security review H-07, M-03, the #166 threat model note and the silent-renewal half of L-03.3b), verified against 7b54ab60.

- AppAuthWindow (H-07): the okDomain regex lets addresses like https://3232235777#.contoso.com through; its hidden host page takes OSTAUTH console messages from any page and can be navigated by the sign-in page (opener.location).
- The shared web profile forces session cookies to disk (ForcePersistentCookies); teams-cli logout leaves the desktop web storage behind.
- VideoFilterHost, RecapWindow and EventsView players have no main-frame navigation pinning; VideoFilterHost hands its frame socket to any document; loop_host.js trusts the ODSP manifest jsBaseUrl; LoopPage grants the clipboard to every Microsoft host and turns it on view-wide.
- QTWEBENGINE_REMOTE_DEBUGGING and QTWEBENGINE_CHROMIUM_FLAGS are honoured by release builds (a local debugging port onto the signed-in web profile).
- The silent-renewal view in Main.qml lets a subframe answer the sign-in (the pattern #164 fixed in SignIn.qml).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 AppAuthWindow matches the address and message origins label by label on the parsed hostname (no regex bypass), takes OSTAUTH only from its own host page, refuses the host's main-frame navigations after the host page loads and denies permission requests
- [ ] #2 The shared web profile keeps session cookies for the session only (AllowPersistentCookies); sign-in persistence and web apps still work
- [ ] #3 teams-cli logout leaves the wipe-web-storage marker so the desktop wipes the profile's web storage on its next start, as desktop sign-out does
- [ ] #4 VideoFilterHost pins main-frame navigation to the app's origin, denies permissions and gives the frame socket only to the app's origin
- [ ] #5 Recap and event players keep their main frame on the player's origin
- [ ] #6 loop_host.js refuses an ODSP driver jsBaseUrl off the Fluid CDN; Loop's clipboard grant covers only Loop/Fluid hosts and teams.cloud.microsoft, without the view-wide clipboard settings
- [ ] #7 Release builds ignore QTWEBENGINE_REMOTE_DEBUGGING and drop Chromium flags outside a small safe list; test-harness builds keep both
- [ ] #8 The silent-renewal view only lets its main frame answer the sign-in
- [ ] #9 JS tests for the hostname matching, Rust tests for the env gating and the logout marker
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. AppAuthWindow: app_auth_domain.mjs (okDomain source as a string, URL + label matching), sourceId check, host nav pinning, deny permissions.
2. Main.qml: AllowPersistentCookies; renewView uses sign_in_nav.mjs.
3. teams_cli::config wipe marker helper; CLI logout writes it; desktop uses the same helper.
4. VideoFilterHost/RecapWindow/EventsView nav pinning; loop_host.js jsBaseUrl; Loop clipboard hosts in token_hosts.rs, drop view-wide settings.
5. main.rs: release builds drop QTWEBENGINE_REMOTE_DEBUGGING and unsafe Chromium flags.
6. Tests (node, cargo), live checks on linuxlt, PR.
<!-- SECTION:PLAN:END -->
