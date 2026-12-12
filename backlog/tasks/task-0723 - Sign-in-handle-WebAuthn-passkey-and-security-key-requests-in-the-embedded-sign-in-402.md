---
id: TASK-0723
title: >-
  Sign-in: handle WebAuthn (passkey and security key) requests in the embedded
  sign-in (#402)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T01:57:00Z'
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
