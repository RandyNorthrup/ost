---
id: TASK-0774
title: 'Sign-in: use a passkey from the browser or a password manager (issue #402)'
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-13T17:16:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - sign-in
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #402: a passkey kept in 1Password (or any browser or password-manager passkey) can't reach OST's embedded web view, and Linux has no passkey-provider API. Teams on Windows lists such providers in the Windows WebAuthn dialog; OST's equivalent is an option in its WebAuthn dialog that finishes the sign-in in the user's default browser with Teams desktop's device-code sign-in, then continues in OST.

Built so far: TASK-0723 (#447), OST's WebAuthn dialog for the embedded sign-in, with Qt 6.12's Discovery state. Research 2026-12-13 (ost-test3, live): a device-code refresh token can't be refreshed as Teams on the web's hub (AADSTS70000) or used with it as broker (AADSTS900054), but embedded apps' NAA tokens can be brokered through Teams desktop's own client (brk_client_id 1fec8e78, its native return address). Microsoft's web session (cookies) can't be given to the web profile from that sign-in without a PRT (TASK-0773).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's WebAuthn dialog on the sign-in offers Use a passkey from your browser or password manager; choosing it cancels the page's request and shows a code, Open browser, Copy code and Sign in here instead
- [x] #2 Completing Microsoft's device-code sign-in in the browser signs OST in and loads the app as the built-in sign-in does
- [x] #3 A declined, expired, blocked (Conditional Access) or failed attempt says why, with Try again where it can help and a way back to Microsoft's page
- [ ] #4 Embedded apps' NAA tokens work for that sign-in (brokered through Teams desktop's client)
- [ ] #5 Every embedded web page that can show Microsoft's sign-in shows OST's WebAuthn dialog for a passkey or security key request, and a password or security-key sign-in completes there
- [ ] #6 The limit for web-session pages (no passkey from a password manager there) is documented in docs/desktop.md and the PR
- [ ] #7 Tested: unit tests (failure kinds, NAA parameters), node tests (the card), harness pictures of each state, and a live device-code sign-in through OST as a test account
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Backend: device-code sign-in from the desktop (begin/cancel, state JSON, failure kinds), NAA brokered through Teams desktop's client for device-code sessions.
2. QML: the dialog's browser option; DeviceSignInCard over Microsoft's page; WebAuthDialog in every web view that can show Microsoft's sign-in.
3. Tests: Rust unit tests, node tests, --device-signin-test pictures.
4. Live: a device-code sign-in through OST as a test account under its lock; an embedded web page's in-page sign-in for that session.
5. Docs (docs/desktop.md) with the limit stated plainly; PR on main after #447 merges.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-13 18:28–18:33 UTC, live on testpc2 (build 0005433899, --device-signin-live, ost-test3 under its lock): the card showed the code, the code was entered and approved at Microsoft's page in a throwaway browser profile, OST logged "device sign-in complete" and the app loaded (chat list). The throwaway profiles were removed.
- --device-signin-test (same build): the card in each state over Microsoft's page (starting, waiting, declined, expired, blocked, failed); the card's z fix makes it show above the page.
- --webauthn-dialog-test now makes the dialog as the sign-in does (offerBrowser) and takes the browser's way at the end (cancel, then browserChosen).

- 2026-12-13 19:38–19:40 UTC, linuxlt (Randy's slot, input-guarded; ~/scratch-ost402 removed after): Qt 6.12.1's own qml runtime (the pinned archives #432 uses) with OST's WebAuthDialog over a localhost page that asks for a passkey as Microsoft's passkey step does, with no key present. The page asked at 844 ms; the request reached the dialog at 1001 ms in Discovery (state 7), so the dialog showed at once ("Use your security key ... Or cancel to choose another way to sign in"). Cancel called the request's cancel, and the page's navigator.credentials.get() rejected with NotAllowedError (1696 ms after it asked); the dialog closed (Cancelled). So with Qt 6.12, Cancel leads to Microsoft's other ways to sign in end to end.

- 2026-12-14 07:48 UTC, live evidence from a real affected account: the #402 reporter confirmed on #559 that the device-code sign-in worked for the same Entra work account that got stuck at Microsoft's passkey prompt. They tested an unmodified build of 96efb087c in a fresh, isolated Wayland profile with no fallback; OST logged `device sign-in complete`, and their 20 JS and 11 Rust checks passed.
- The branch was rebased onto main afterwards. Only main's changes come in; the one conflict was HarnessTimers.qml's imports, both kept.

- 2026-12-15 12:40-13:03 UTC, live with a real password manager (passkey agent): KeePassXC 2.7.10 with KeePassXC-Browser in Chrome 159 (testpc1 WSL, a throwaway database). ost-testpk added a passkey kept in KeePassXC at Security info (KeePassXC's register dialog for login.microsoft.com, then Microsoft's Passkey created). OST (the #559 build) with --device-signin-live showed a code; in that Chrome, signed out first, the code at microsoft.com/devicelogin, then Microsoft asked for a passkey and KeePassXC's Authenticate passkey credentials offered the account's; after Approve, OST logged DEVICESIGNIN-LIVE signed-in true and opened as OST Test Passkey. An ordinary sign-in at Security info with that passkey worked too. Afterwards the KeePassXC passkey was deleted from the account (its earlier methods stay: password, TOTP, the OST virtual security key) and the database shredded. Pictures kept by the passkey agent.
<!-- SECTION:NOTES:END -->
