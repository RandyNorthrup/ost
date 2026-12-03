---
id: TASK-0483
title: >-
  Auth windows and the shared web profile: review Q14 (H-07, M-03, debug env,
  renewal frames)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T11:24:00Z'
updated_date: '2026-12-03T14:01:00Z'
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
- [x] #1 AppAuthWindow matches the address and message origins label by label on the parsed hostname (no regex bypass), takes OSTAUTH only from its own host page, refuses the host's main-frame navigations after the host page loads and denies permission requests
- [x] #2 The shared web profile keeps session cookies for the session only (AllowPersistentCookies); sign-in persistence and web apps still work
- [x] #3 teams-cli logout leaves the wipe-web-storage marker so the desktop wipes the profile's web storage on its next start, as desktop sign-out does
- [x] #4 VideoFilterHost pins main-frame navigation to the app's origin, denies permissions and gives the frame socket only to the app's origin
- [x] #5 Recap and event players keep their main frame on the player's origin
- [x] #6 loop_host.js refuses an ODSP driver jsBaseUrl off the Fluid CDN; Loop's clipboard grant covers only Loop/Fluid hosts and teams.cloud.microsoft, without the view-wide clipboard settings
- [x] #7 Release builds ignore QTWEBENGINE_REMOTE_DEBUGGING and drop Chromium flags outside a small safe list; test-harness builds keep both
- [x] #8 The silent-renewal view only lets its main frame answer the sign-in
- [x] #9 JS tests for the hostname matching, Rust tests for the env gating and the logout marker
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Live checks on linuxlt (harness build, own XDG sandbox with OST_NO_KEYRING, ost-test3 then ost-test1):
- Sign-in persists with AllowPersistentCookies: ESTSAUTHPERSISTENT (Stay signed in) is a persistent cookie; after a restart the silent renewal logged "browser sign-in renewed" through the new renewView rule. (A SIGTERM within ~30 s of sign-in loses the cookie store before Chromium flushes it; same as before.)
- AppAuthWindow via ComposeBox.openAppAuth: https://3232235777#.contoso.com vs *.contoso.com -> InvalidAuthUrl (the host page's own message accepted, so sourceId matches); example.com vs *.contoso.com -> InvalidAuthUrl; example.com valid: opener.location set from the sign-in page left the host on https://teams.microsoft.com/v2/; a forged OSTAUTH console message -> "APPAUTH: ignored an answer"; window.close -> CancelledByUser.
- --video-filters-test: the Custom Filters app (res.cdn.office.net) initialized, frames changed (probe), host ready for Sweet and Crystal; no refused pages.
- Loop (--loop-compose-test --loop-compose-discard as ost-test1): ODSP driver loaded from the CDN, component rendered, typed, discarded. Clipboard: teams.cloud.microsoft asked and was granted (writeText/readText ok); an allowed www.microsoft.com frame was denied ("Read permission denied").
- Recap window (OST TEST 217 town hall 2): the SharePoint embed player loads and plays (video element); location.href to example.com from the player stays on SharePoint.
- --sign-out-test: "signed out: removed web storage" for the data and cache folders.

- Release build (no test-harness) with QTWEBENGINE_REMOTE_DEBUGGING=9638 and QTWEBENGINE_CHROMIUM_FLAGS="--remote-debugging-port=9639 --disable-gpu": nothing listened on either port; the log said "ignored QTWEBENGINE_REMOTE_DEBUGGING" and "ignored QTWEBENGINE_CHROMIUM_FLAGS --remote-debugging-port=9639"; sign-in renewed normally.
- teams-cli logout (same config folder): "Logged out.", wipe-web-storage written 0600; the next desktop start removed the data and cache web storage and the marker.
- Tests on linuxlt: teams-cli token_hosts + web_wipe_marker (8 passed); ost-desktop bin tests (139 passed) incl. the two webengine_env tests. node --test desktop/tests: 102 passed.
- Not run live: the EventsView highlights player (same pinned_nav rule as RecapWindow, which was checked).
- "filter app: never asked for frames" shows in runs without a camera (filter chosen in roaming settings, app loaded but no frames wanted); with the camera on (--video-filters-test) it registered and processed frames.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review batch Q14: the app sign-in window, the shared web profile and the views around it, and Qt WebEngine's debug variables.

Changes:
- AppAuthWindow (H-07): app_auth_domain.mjs matches addresses and message origins on the parsed URL, label by label (no regex bypass such as https://3232235777#.contoso.com); OSTAUTH only from the host page (sourceId); the host view refuses navigations once loaded; both views deny permissions.
- Web profile: AllowPersistentCookies (session cookies stay in memory; the Stay signed in cookie keeps sign-in and silent renewal across restarts).
- teams-cli logout writes the wipe-web-storage marker (teams_cli::config::request_web_storage_wipe, owner-only; the desktop uses the same helper).
- VideoFilterHost: main frame pinned to the app's origin, permissions denied, TeamsJS host and socket only for that origin. Recap and event players pinned to the player's origin (pinned_nav.mjs).
- loop_host.js refuses an ODSP driver off the Fluid CDN; Loop's clipboard only for teams.cloud.microsoft, loop.cloud.microsoft, loop.microsoft.com and res.cdn.office.net (token_hosts::loop_clipboard_allowed), without the view-wide clipboard settings.
- Release builds drop QTWEBENGINE_REMOTE_DEBUGGING and Chromium flags other than five GPU workarounds (webengine_env), logging what they ignored; test-harness builds keep both.
- renewView answers the sign-in from its main frame only (sign_in_nav.mjs).
- Docs: threat-model, hardening, data-flows.

Tests: app_auth_domain.test.mjs, pinned_nav.test.mjs; Rust webengine_env (release/harness), loop_clipboard_allowed, wipe marker. Live checks on linuxlt listed in the notes (sign-in persistence and renewal, AppAuthWindow attacks, video filters, Loop + clipboard, recap player, sign-out wipe, CLI logout wipe, release build ignoring the debugging port).

PR #191.
<!-- SECTION:FINAL_SUMMARY:END -->
