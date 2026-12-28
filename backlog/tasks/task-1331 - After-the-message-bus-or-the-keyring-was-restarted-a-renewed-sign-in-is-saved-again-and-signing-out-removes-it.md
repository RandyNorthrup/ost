---
id: TASK-1331
title: >-
  After the message bus or the keyring was restarted, a renewed sign-in is saved
  again and signing out removes it
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T08:34:00Z'
updated_date: '2026-12-28T10:38:00Z'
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
- [x] #1 A sign-in renewed after the message bus was restarted is in the keyring, without a restart of OST
- [x] #2 Signing out after such a restart removes the saved sign-in from the keyring
- [x] #3 The same after only the keyring was restarted, on the same message bus
- [x] #4 A test on a private bus that is restarted under the running store, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The vendored store (vendor/zbus-secret-service-keyring-store) notices that its connection or its session has ended, opens a new one and asks again. The test restarts the bus and then only the keyring, a stand-in for the Secret Service, under the running store; without the change it is red at the first request after the restart.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
After a restart of the message bus, or of the keyring alone, a renewed sign-in is saved again and signing out removes it, without a restart of OST. It has a test on a private bus that is restarted.
<!-- SECTION:FINAL_SUMMARY:END -->
