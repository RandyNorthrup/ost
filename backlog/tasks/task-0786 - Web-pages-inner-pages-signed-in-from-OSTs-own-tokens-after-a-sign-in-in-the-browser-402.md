---
id: TASK-0786
title: >-
  Web pages: inner pages signed in from OST's own tokens after a sign-in in the
  browser (#402)
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-13T21:37:00Z'
updated_date: '2026-12-31T20:28:00Z'
labels:
  - sign-in
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After the browser (device-code) sign-in that a passkey kept in a password manager needs (TASK-0774), OST's web profile has no Microsoft web session, so inner pages that rely on it showed Microsoft's sign-in inside OST. Randy: no documented limits; a 1Password-passkey user must be able to use all of OST, inner pages included, like Teams, with no script injected into Microsoft's pages. Each page type is fed from OST's own tokens the way Teams feeds its embedded content: SharePoint and OneDrive through SharePoint's NativeClient/Authenticate (its SPOIDCRL cookie put into the profile natively by the web sign-in plugin of TASK-0773), token-fed pages (Immersive Reader, Loop, PowerPoint Live, TeamsJS getAuthToken/NAA apps) verified. Pages that sign themselves in with MSAL in the page (SharePoint start page, some web apps) need Microsoft's web session, which on unmanaged Linux only a PRT gives: TASK-0783 (opt-in device registration).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For a work account's device-code session, OST signs the tenant's SharePoint and OneDrive hosts in from its own token (NativeClient/Authenticate, SPOIDCRL as a session cookie set natively, no page script), refreshed while OST runs, and those pages (OneDrive, Lists, SharePoint pages, the Stream player) load signed in without Microsoft's page
- [ ] #2 The OneDrive Copilot pane signs its OneDrive host in natively the same way, with the old in-page path only where the plugin is missing
- [ ] #3 Every inner page type is measured live after a device-code sign-in (--inner-pages-test) and the PR carries a table of page type -> mechanism -> signed in today / waits on TASK-0783
- [x] #4 Unit tests for the cookie parsing, the host checks, the request to NativeClient/Authenticate and the redacted Debug; the packages install libost-websso.so beside the binary and a CI check fails without it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-13 21:15-21:33 UTC, testpc2, ost-test1 (lock held), integration build (TASK-0773 + this + TASK-0774), real device-code sign-in in a throwaway profile:
  - Before the plugin was beside the binary (ghbuild ships only ost-desktop), OST correctly never tried: SharePoint root, OneDrive and Lists all showed Microsoft's sign-in.
  - With libost-websso.so beside it: "SharePoint sign-in for the web pages host=scnetsolutions.sharepoint.com set=true" and the same for -my. OneDrive loaded signed in ("Home - OneDrive", For you and recent files); Lists loaded signed in ("Lists"); Planner loaded (title "Microsoft Planner", no main-frame sign-in; signed-in state to be pictured). SharePoint's root start page accepted the cookie (no Authenticate.aspx step) but then signs itself in with MSAL (oauth2/v2.0/authorize, "Enter password"): the in-page MSAL class, TASK-0783.
- Harness fixed (picture before the view goes; frames' silent sign-ins logged). Re-measure booked 2026-12-14 01:05-01:25 UTC on winpc (acct-ost-test1).
- 2026-12-14 00:35 UTC: rebased with TASK-0773 onto main (#447 merged); one keep-both hunk at the end of HarnessTimers.qml (main's WebAuthn dialog tests next to --inner-pages-test).
- 2026-12-14 01:05-01:13 UTC, winpc WSL, ost-test1 (lock held), integration build a6c75c53fb with libost-websso.so beside it, real device-code sign-in approved in testpc2's headless Chrome:
  - "SharePoint sign-in for the web pages host=… set=true" for both hosts, 1 s after the sign-in completed.
  - Signed in: OneDrive (Home - OneDrive), Lists, the tenant's SharePoint site (communication site home with the signed-in avatar and Edit; the first measurement's MSAL step didn't recur).
  - Not signed in: Stream (stream.aspx goes to Microsoft's sign-in), Planner web (its Sign In page), To Do web (landing page), Forms web (redirected to the product page), Loop web (landing page). These rely on Microsoft's web session: they need a PRT (TASK-0773 on managed devices, TASK-0783).
  - Pictures dev-inner-0..7.png (scratch shots/winpc-0114). The table is in the PR.

Collection 2026-12-25: this file was only on branch issue-402-inner-pages (its newest version is at d7de1d20e; the pushed origin/issue-402-inner-pages has the one before it) and comes to main as it was there. The code is on that branch, not merged, and no PR was opened. Owner: shell.

Built so far: branch origin/issue-402-inner-pages (2026-12-13, 12 commits). Its broker sign-in commits (455cff795, 5febb9eec and those under them) are superseded by TASK-0773's web_sso.rs, websso_plugin.cpp and src/auth/broker.rs on main; they are dropped at the rebase. What goes on: SharePoint signed in from OST's own token after a browser sign-in (desktop/src/sp_session.rs with sp_session_tests.rs, and the SharePoint cookie set in webengine.cpp, 06696766b), Qt6Network linked for QNetworkCookie (147804d3a), the harness's --inner-pages-test opening pages on the shared web profile and logging sign-ins (29a61567e), and the OneDrive Copilot pane's OneDrive host signed in natively with no page script (1480bbb92). Missing: a rebase onto today's main, the live measurement 0c2c6f31b began, and every criterion's check. (From the shell agent, 2026-12-25.)

State check 2026-12-26 (shell, against origin/main babc5d5f7): nothing of this on main; the code is on origin/issue-402-inner-pages (and its newer local copy, parked/issue-402-inner-pages), not merged, no PR. In Progress kept (the branch's line above), nothing ticked: the 2026-12-14 readings were of an integration build, not of main. Missing: the rebase, the measurement on the rebased build and every criterion's check.

2026-12-28 (shell): rebased onto main e9c73340d as three commits, the broker commits left out (TASK-0773's are on main). SharePoint's cookie is set by the web sign-in plugin, fetched again every 30 minutes, sooner when one of the two hosts gave none, and taken out at a sign-out, a refused sign-in and a change of account; an answer that comes after that isn't set. Nothing is fetched while nobody is signed in.
Evidence, cloud run on 1927fed8f (2026-12-28 07:30–08:58 UTC): check, both clippys and fmt passed; all tests as CI: 1765 passed and 1 failed in ost-desktop, 5207 passed in teams_cli, the other test programs passed. The failure was every_published_string_is_classified: the new signal share_point_signed_in (a host and yes or no) wasn't listed; its line is in b50804906, and that test runs with it for the first time in the PR's CI. The plugin's own run (--websso-redirect-test) passed with 60 requests. 12 drills, each red as predicted.
- #4 ticked: tests for the cookie parsing (other_cookies_and_unsafe_or_spent_values_are_not_taken, the_spoidcrl_cookie_is_taken_with_its_path_and_httponly), the host checks (only_sharepoint_online_hosts_are_signed_in), the request (native_client_authenticate_is_asked_with_the_bearer_token) and the redacted Debug (the_cookie_is_never_printed), all passed. The packages install libost-websso.so in lib/ost-desktop (build-appimage.sh, install-user.sh, ost-desktop.spec, debian/rules, the flatpak and the AUR's PKGBUILD too); test-installed-app.sh, which CI's package runs call on the installed packages, fails when it isn't there.
- #1, #2, #3 stay open: the code is there and tested, but no page has been opened with this version. The table of 2026-12-14 is from an earlier integration build; Stream didn't load signed in then. For #2: the pane's script in the page now runs whenever OST couldn't set the cookie itself, not only where the plugin is missing.
- Open point for the live look: how long SPOIDCRL from NativeClient/Authenticate is good for isn't known. The wait between two fetches (30 minutes) stands still while the computer sleeps. If the cookie lives less than a night, pages can ask for a sign-in for up to 30 minutes after waking up. The way out then: fetch again at logind's PrepareForSleep(false), which desktop/src/lock_watch.rs already hears.

2026-12-31 (shell): whose web pages get SharePoint's sign-in now goes by the window's own account (Config::of_window), not by whatever sign-in is stored. Main was red with #1284 and 389293a8a9 together: that commit's test lists every reader of the stored sign-in with its reason, and sp_session::wanted wasn't on the list. What changes: with another account's sign-in stored than the window's, for which OST restarts, no cookie is fetched for that account and the window's own are taken out. What stays: a fresh sign-in starts the fetch as before, both before anything was loaded (no account is recorded then, so none is refused) and once it was loaded for that account. Test: only_the_windows_own_account_wants_them.

Built so far (#1284): OneDrive, Lists and SharePoint pages inside OST are signed in after a sign-in in the browser, with a cookie OST fetches from its own token and sets natively (no script in the page). New since the note of 2026-12-28: a SharePoint page, the player and the files' pages opened while that cookie is still being fetched wait for it, 10 seconds at most, instead of racing it.
Evidence at 31ac3e2d2b (2026-12-31): check, clippy, fmt and all 1856 desktop tests; the 205 QML test files the change can touch on Qt 6.10.2 (2024 passed, 0 failed), 10 of them on Qt 6.11.3 too (202 passed on each); CI's own steps for the embedded pages (every test mode's file loads, the sign-in page, the plugin's run with 62 requests). With the wait taken out the plugin's run fails: the player's request then has no cookie. On GitHub at that head: CI, CodeQL and Coverage passed, Codex had no findings.
Missing for #1, #2 and #3: one live look with this version and a test account after a sign-in in the browser: every page type opened with --inner-pages-test, the OneDrive Copilot pane, and SharePoint's cookie the morning after a night's sleep (how long it is good for isn't known).

2026-12-31 (shell): not checked live. Main's version f2a9cc1558 is built with the test harness, and the script that opens every page type, the OneDrive Copilot pane and the embedded apps, and the script that judges them, are written and rehearsed without an account (on a made-up sign-in page, and OST signed out). Nothing has been opened signed in, so #1, #2 and #3 stay open. A session from OST's own sign-in page can't stand in: OST fetches SharePoint's cookie only after a sign-in with a code (sp_session.rs, wanted_by).
<!-- SECTION:NOTES:END -->
