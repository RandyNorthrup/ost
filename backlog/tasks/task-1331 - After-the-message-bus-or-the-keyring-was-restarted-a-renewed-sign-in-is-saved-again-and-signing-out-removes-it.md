---
id: TASK-1331
title: >-
  After the message bus or the keyring was restarted, a renewed sign-in is saved
  again and signing out removes it
status: To Do
assignee: []
created_date: '2026-12-28T08:34:00Z'
labels:
  - security
  - reliability
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST keeps its sign-in in the desktop's keyring (the Secret Service), on one connection to the message bus that the vendored store (zbus-secret-service-keyring-store) opens once and keeps for the whole run. After the message bus was restarted, or the keyring itself (then the session it had opened there is gone), every request on it failed until OST was started again: you stayed signed in, but a renewed sign-in wasn't saved, so the next start could ask you to sign in, and signing out couldn't remove the saved entry. Only the log said so. The store now notices that its connection or its session has ended, opens a new one and asks again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A sign-in renewed after the message bus was restarted is in the keyring, without a restart of OST
- [ ] #2 Signing out after such a restart removes the saved sign-in from the keyring
- [ ] #3 The same after only the keyring was restarted, on the same message bus
- [ ] #4 A test on a private bus that is restarted under the running store, red without the fix
<!-- AC:END -->
