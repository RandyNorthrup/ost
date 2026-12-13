---
id: TASK-0774
title: 'Sign-in: use a passkey from the browser or a password manager (issue #402)'
status: To Do
assignee: []
created_date: '2026-12-13T17:16:00Z'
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
- [ ] #2 Completing Microsoft's device-code sign-in in the browser signs OST in and loads the app as the built-in sign-in does
- [ ] #3 A declined, expired, blocked (Conditional Access) or failed attempt says why, with Try again where it can help and a way back to Microsoft's page
- [ ] #4 Embedded apps' NAA tokens work for that sign-in (brokered through Teams desktop's client)
- [ ] #5 Every embedded web page that can show Microsoft's sign-in shows OST's WebAuthn dialog for a passkey or security key request, and a password or security-key sign-in completes there
- [ ] #6 The limit for web-session pages (no passkey from a password manager there) is documented in docs/desktop.md and the PR
- [ ] #7 Tested: unit tests (failure kinds, NAA parameters), node tests (the card), harness pictures of each state, and a live device-code sign-in through OST as a test account
<!-- AC:END -->
