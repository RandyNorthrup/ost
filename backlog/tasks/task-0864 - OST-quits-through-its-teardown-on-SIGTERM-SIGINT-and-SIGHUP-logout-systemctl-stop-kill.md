---
id: TASK-0864
title: >-
  OST quits through its teardown on SIGTERM, SIGINT and SIGHUP (logout,
  systemctl stop, kill)
status: To Do
assignee: []
created_date: '2026-12-17T06:36:00Z'
labels:
  - desktop
  - reliability
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST has no handler for SIGTERM, SIGINT or SIGHUP, so a session logging out, systemctl stopping its scope, kill <pid> or Ctrl+C ends it at once and skips the teardown after the event loop: web views and profiles closed while QML can take Chromium's replies (TASK-0510), a signed-out account's web storage wiped, an added account's profile removed, the single-instance socket released, and Qt WebEngine shutting down its zygote and renderers and writing its cookies and storage. Found while investigating TASK-0826 (not its cause: SIGTERM and SIGKILL there left nothing).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SIGTERM, SIGINT and SIGHUP end OST's event loop as Quit does, so the teardown runs; a second signal while quitting ends OST at once
- [ ] #2 The handler is async-signal-safe (a byte to a non-blocking, close-on-exec pipe; the GUI thread quits)
- [ ] #3 A CI check sends SIGTERM to a test-harness OST with a web page open and requires exit 0, the teardown's log line and no QtWebEngineProcess left
<!-- AC:END -->
