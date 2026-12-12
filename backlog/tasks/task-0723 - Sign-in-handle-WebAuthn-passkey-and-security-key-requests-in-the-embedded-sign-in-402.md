---
id: TASK-0723
title: >-
  Sign-in: handle WebAuthn (passkey and security key) requests in the embedded
  sign-in (#402)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T01:57:00Z'
updated_date: '2026-12-12T01:59:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #402: embedded Entra passkey sign-in stalls at the passkey prompt. SignIn.qml does not handle Qt WebEngine's WebAuthn requests (webAuthUxRequested) and Qt has no default dialog, so the request waits with nothing on screen. Handle the request in OST's own dialog (no script injected into Microsoft's page), so a security key works and Cancel lets the page fall back to its other sign-in options.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A WebAuthn request on the sign-in page opens an OST-styled dialog for each state Qt exposes (QWebEngineWebAuthUxRequest): choose an account, enter a PIN (set, change or challenge, with the error and remaining attempts), touch the key, and failure (with Retry where it applies)
- [ ] #2 Cancel cancels the request so Microsoft's page can offer its other sign-in options; the dialog closes when the request completes or the page cancels it
- [ ] #3 No script is injected into Microsoft's page for this
- [ ] #4 Tested against Qt's request API in harness form (each state and the calls it makes), live against a local WebAuthn page, and the test accounts' normal password sign-in still works
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. web_auth.mjs: the request's view per WebAuthUxState (key, account, PIN set/change/challenge with errors and attempts, failure with Retry) and the calls each action makes; node tests.
2. WebAuthDialog.qml in OST's Fluent dialog style (ConfirmDialog): title, text, account radios, PIN fields, error, Cancel plus the primary action; follows request.stateChanged and closes on Completed/Cancelled; Esc and Cancel call request.cancel().
3. SignIn.qml: onWebAuthUxRequested opens it. No script injected.
4. Harness --webauthn-dialog-test: a stand-in with Qt's request API steps through every state, logging what shows and the calls made, with screenshots.
5. Harness --webauthn-live-test: a real Qt request from a local page (http://localhost, navigator.credentials.get) shows the dialog; Cancel rejects the page's promise (NotAllowedError), so the page can fall back.
6. Live: the test accounts' password sign-in still works (under the account locks).
<!-- SECTION:PLAN:END -->
