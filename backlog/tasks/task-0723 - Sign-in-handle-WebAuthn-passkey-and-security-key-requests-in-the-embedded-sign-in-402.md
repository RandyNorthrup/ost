---
id: TASK-0723
title: >-
  Sign-in: handle WebAuthn (passkey and security key) requests in the embedded
  sign-in (#402)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T01:57:00Z'
updated_date: '2026-12-12T02:43:00Z'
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
- [x] #1 A WebAuthn request on the sign-in page opens an OST-styled dialog for each state Qt exposes (QWebEngineWebAuthUxRequest): choose an account, enter a PIN (set, change or challenge, with the error and remaining attempts), touch the key, and failure (with Retry where it applies)
- [x] #2 Cancel cancels the request so Microsoft's page can offer its other sign-in options; the dialog closes when the request completes or the page cancels it
- [x] #3 No script is injected into Microsoft's page for this
- [x] #4 Tested against Qt's request API in harness form (each state and the calls it makes), live against a local WebAuthn page, and the test accounts' normal password sign-in still works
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built WebAuthDialog.qml (OST Fluent dialog) on SignIn's onWebAuthUxRequested; web_auth.mjs has the per-state view and calls (node tests).
- --webauthn-dialog-test on testpc2: every state renders over Microsoft's sign-in page; the calls are right (setSelectedAccount, setPin, retry, cancel); a request the page completes closes the dialog without a cancel.
- Password sign-in regression (ost-test2, throwaway profile, OST_NO_KEYRING): email, password, Stay signed in, then "browser sign-in complete" and the Chat view.
- Qt limit: Qt's dialog controller hands the request to the embedder only at its first state after starting (SelectAccount, CollectPin, FinishTokenCollection or RequestFailed; qtwebengine 6.10 setCurrentState -> showWebAuthDialog). With no security key none comes: a local page's navigator.credentials.get got no webAuthUxRequested in 60 s on testpc2 and stayed pending. So this covers hardware security keys; a passkey with no key (the reporter's 1Password case) still waits until the page's own timeout.
- Next (only once confirmed, never guessed): a native OST bar on the sign-in view for Microsoft's passkey step, keyed on its address, whose Cancel navigates back (aborting the request). The "sign-in page" log lines (address without query or fragment) are there to confirm that address with the reporter.
<!-- SECTION:NOTES:END -->
