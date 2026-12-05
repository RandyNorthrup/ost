---
id: TASK-0551
title: Loop app (More apps ▸ Loop) stays blank
status: In Progress
assignee:
  - '@slim550'
created_date: '2026-12-05T07:48:00Z'
updated_date: '2026-12-05T10:08:00Z'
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
- [ ] #1 Loop opened from More apps shows Loop's home as in Teams desktop, checked live with a release build
<!-- AC:END -->
