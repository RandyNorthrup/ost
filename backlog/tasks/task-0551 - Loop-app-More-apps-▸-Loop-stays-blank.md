---
id: TASK-0551
title: Loop app (More apps ▸ Loop) stays blank
status: Done
assignee:
  - '@slim550'
created_date: '2026-12-05T07:48:00Z'
updated_date: '2026-12-05T10:43:00Z'
labels:
  - loop
  - bug
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0550's AppImage smoke tests (2026-12-05), on linuxlt (OST Test 3) and testpc2 WSL (OST Test 2), both under Xvfb. Opening Loop from More apps leaves a white page for over a minute. The log stops at `APPHOST Loop framed` / `initialize`, then `APPHOST Loop unhandled webStorage.isWebStorageClearedOnUserLogOut` and one Chromium `ssl_client_socket_impl … handshake failed … net_error -200`.

The 0.4.2 release AppImage behaves identically, so this isn't from the AppImage slimming. Other hosted pages render in the same builds: Copilot, and a chat's Notes (Loop page container). Not yet checked against a desktop (non-Xvfb) session or a harness build of current main (TASK-0544 changed Loop page handling).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Loop opened from More apps shows Loop's home as Teams desktop does, checked live side by side (testpc1 Teams desktop, linuxlt OST)
- [x] #2 A test fails if the TeamsJS host leaves webStorage.isWebStorageClearedOnUserLogOut unanswered
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Root cause: OST's TeamsJS host (desktop/src/app_host.js) declares `supports.webStorage` in its runtime but never answered `webStorage.isWebStorageClearedOnUserLogOut`. Loop asks it right after initialize, and TeamsJS (sendAndUnwrap → waitForResponse) waits for the answer with no timeout, so Loop never drew anything. The log ended at `APPHOST Loop initialize` then `unhandled webStorage.isWebStorageClearedOnUserLogOut`, in 0.4.2 and on main.

What Teams desktop does: its hub SDK (Teams 26334 bundle 245775, desktop-assets on testpc1) registers `webStorageService = new si(webStorageServiceHandlers.isWebStorageCleared)`, where `isWebStorageCleared = sdkHostType === "Desktop"`, and answers `Promise.resolve(isWebStorageCleared)`. So it answers true on desktop and false on the web. OST answers [true]; it clears a profile's web storage at sign-out too.

Test: desktop/tests/app_host.test.mjs "webStorage.isWebStorageClearedOnUserLogOut is answered true, as Teams desktop does". Without the fix it fails (red check done); 18/18 pass with it.

Live, 2026-12-05 02:41-02:46 PST:
- linuxlt, harness build of this branch (ghbuild run 47509070552), Xvfb :63, throwaway profile, OST Test 3 signed in with ost-signin, camera pinned to a nonexistent /dev/video99.
- More apps ▸ search "Loop" ▸ Loop. The log went `APPHOST Loop personal tab auth https://hosted.loop.cloud.microsoft` → framed → initialize → success → appLoaded, with no "unhandled".
- The page rendered as on testpc1's Teams desktop (ost-test1, captured the same day): Loop logo and title, Loop's icon column, "Good Evening", the Workspaces / Recent components and pages tabs (Recent selected), All / Meeting notes chips, and the Name / Active now table with the account's pages. The rail shows Loop pinned temporarily with its outline icon in the brand colour, as Teams does.
- Still logged, unchanged and harmless here: one Chromium `ssl_client_socket_impl … net_error -200` before the frame loads. The page renders regardless.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Loop opened from More apps no longer stays blank: OST's TeamsJS host now answers `webStorage.isWebStorageClearedOnUserLogOut`.

Cause: OST's host told apps it supports webStorage but never answered this call. Loop asks it before drawing anything, and TeamsJS waits for the answer with no timeout, so the page stayed white. This was the same in 0.4.2 and on main.

Fix (desktop/src/app_host.js): answer [true], as Teams desktop's hub SDK does (sdkHostType "Desktop"; Teams on the web answers false). OST also clears a profile's web storage at sign-out.

Tests: a new app_host.test.mjs case checks the answer and fails without the fix; all desktop JS tests pass.

Live (linuxlt, OST Test 3, harness build of this branch): Loop's home renders with its greeting, Workspaces / Recent tabs and recent pages. That matches Teams desktop on testpc1 (ost-test1) side by side.
<!-- SECTION:FINAL_SUMMARY:END -->
